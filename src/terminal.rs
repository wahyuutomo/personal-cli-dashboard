//! Terminal adapter (SWDD-006, SWREQ-003, SWREQ-011, SYSARCH-003, ADR-001, ADR-004).
//!
//! The only module that uses crossterm (through ratatui's re-export, so versions match).

use std::io;
use std::process::Command;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use signal_hook::consts::{SIGHUP, SIGINT, SIGTERM};

use ratatui::Frame;
use ratatui::Terminal;
use ratatui::backend::CrosstermBackend;
use ratatui::crossterm::cursor::{Hide, Show};
use ratatui::crossterm::event as ct;
use ratatui::crossterm::execute;
use ratatui::crossterm::terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode};

use crate::event::{AppEvent, Key};
use crate::widget::{ExternalCommand, ExternalResult};

/// Longest single wait in `next_event`, so signal flags are noticed quickly.
const MAX_POLL: Duration = Duration::from_millis(250);

pub type Backend = CrosstermBackend<io::Stdout>;

/// An active terminal session. Dropping it restores the terminal.
pub struct Tui {
    terminal: Terminal<Backend>,
    /// Set by the SIGTERM/SIGINT/SIGHUP handlers.
    terminate: Arc<AtomicBool>,
}

impl Tui {
    /// Installs the panic hook and signal handlers, then enables raw mode, enters the alternate
    /// screen and hides the cursor. On failure, undoes whatever it already did.
    pub fn enter() -> io::Result<Self> {
        let previous = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |info| {
            restore();
            previous(info);
        }));

        let terminate = Arc::new(AtomicBool::new(false));
        for signal in [SIGTERM, SIGINT, SIGHUP] {
            if let Err(e) = signal_hook::flag::register(signal, Arc::clone(&terminate)) {
                restore();
                return Err(e);
            }
        }

        let setup = || -> io::Result<Terminal<Backend>> {
            enable_raw_mode()?;
            execute!(io::stdout(), EnterAlternateScreen, Hide)?;
            Terminal::new(CrosstermBackend::new(io::stdout()))
        };
        match setup() {
            Ok(terminal) => Ok(Self { terminal, terminate }),
            Err(e) => {
                restore();
                Err(e)
            }
        }
    }

    pub fn draw(&mut self, render: impl FnOnce(&mut Frame)) -> io::Result<()> {
        self.terminal.draw(render).map(|_| ())
    }

    /// Current terminal size (width, height).
    pub fn size(&self) -> io::Result<(u16, u16)> {
        let size = self.terminal.size()?;
        Ok((size.width, size.height))
    }

    /// Waits up to `timeout` for input. `Ok(None)` on timeout or for ignored events.
    /// Returns `AppEvent::Terminate` as soon as a termination signal has been seen.
    pub fn next_event(&mut self, timeout: Duration) -> io::Result<Option<AppEvent>> {
        if self.terminate.load(Ordering::Relaxed) {
            return Ok(Some(AppEvent::Terminate));
        }
        if !ct::poll(timeout.min(MAX_POLL))? {
            return Ok(None);
        }
        Ok(match ct::read()? {
            ct::Event::Key(key) => convert_key(key).map(AppEvent::Key),
            ct::Event::Resize(width, height) => Some(AppEvent::Resize { width, height }),
            _ => None,
        })
    }

    /// Leaves the TUI, runs `cmd` with the real terminal, waits, re-enters, drops input that
    /// arrived meanwhile and forces a full redraw on the next `draw`.
    pub fn run_external(&mut self, cmd: &ExternalCommand) -> ExternalResult {
        restore();
        let status = Command::new(&cmd.program).args(&cmd.args).status();

        // Best effort: if re-entering fails there is nothing useful left to do here.
        let _ = enable_raw_mode();
        let _ = execute!(io::stdout(), EnterAlternateScreen, Hide);
        while matches!(ct::poll(Duration::ZERO), Ok(true)) {
            if ct::read().is_err() {
                break;
            }
        }
        let _ = self.terminal.clear();

        match status {
            Ok(status) => ExternalResult::Exited {
                success: status.success(),
                code: status.code(),
            },
            Err(e) => ExternalResult::FailedToStart(e.to_string()),
        }
    }
}

impl Drop for Tui {
    fn drop(&mut self) {
        restore();
    }
}

/// Leaves raw mode and the alternate screen and shows the cursor. Idempotent; ignores errors;
/// never panics. Safe to call from the panic hook.
pub fn restore() {
    let _ = disable_raw_mode();
    let _ = execute!(io::stdout(), LeaveAlternateScreen, Show);
}

/// Converts a crossterm key event. `None` for release/repeat events and keys the app does not
/// model. Applies the Shift-folding rule from `event.rs`.
pub fn convert_key(ev: ct::KeyEvent) -> Option<Key> {
    use crate::event::{KeyCode, Mods};

    if ev.kind != ct::KeyEventKind::Press {
        return None;
    }
    let ctrl = ev.modifiers.contains(ct::KeyModifiers::CONTROL);
    let alt = ev.modifiers.contains(ct::KeyModifiers::ALT);
    let code = match ev.code {
        // Shift-Tab carries no modifiers in the app's model.
        ct::KeyCode::BackTab => return Some(Key::new(KeyCode::BackTab)),
        // Shift is folded into the character by crossterm, so only Ctrl changes it.
        ct::KeyCode::Char(c) if ctrl => KeyCode::Char(c.to_lowercase().next().unwrap_or(c)),
        ct::KeyCode::Char(c) => KeyCode::Char(c),
        ct::KeyCode::Enter => KeyCode::Enter,
        ct::KeyCode::Esc => KeyCode::Esc,
        ct::KeyCode::Backspace => KeyCode::Backspace,
        ct::KeyCode::Delete => KeyCode::Delete,
        ct::KeyCode::Tab => KeyCode::Tab,
        ct::KeyCode::Up => KeyCode::Up,
        ct::KeyCode::Down => KeyCode::Down,
        ct::KeyCode::Left => KeyCode::Left,
        ct::KeyCode::Right => KeyCode::Right,
        ct::KeyCode::Home => KeyCode::Home,
        ct::KeyCode::End => KeyCode::End,
        ct::KeyCode::PageUp => KeyCode::PageUp,
        ct::KeyCode::PageDown => KeyCode::PageDown,
        _ => return None,
    };
    Some(Key {
        code,
        mods: Mods {
            ctrl,
            alt,
            shift: false,
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::event::KeyCode;
    use ct::{KeyCode as C, KeyEvent, KeyEventKind, KeyModifiers as M};

    #[test]
    fn key_conversion_lowercases_ctrl_chars() {
        assert_eq!(
            convert_key(KeyEvent::new(C::Char('R'), M::CONTROL | M::SHIFT)),
            Some(Key::ctrl('r'))
        );
        assert_eq!(
            convert_key(KeyEvent::new(C::Left, M::ALT)),
            Some(Key::alt(KeyCode::Left))
        );
    }

    #[test]
    fn key_conversion() {
        assert_eq!(convert_key(KeyEvent::new(C::Char('a'), M::NONE)), Some(Key::char('a')));
        assert_eq!(convert_key(KeyEvent::new(C::Char('J'), M::SHIFT)), Some(Key::char('J')));
        assert_eq!(convert_key(KeyEvent::new(C::Char('?'), M::SHIFT)), Some(Key::char('?')));
        assert_eq!(
            convert_key(KeyEvent::new(C::Char('c'), M::CONTROL)),
            Some(Key::ctrl('c'))
        );
        assert_eq!(
            convert_key(KeyEvent::new(C::Char('h'), M::ALT)),
            Some(Key::alt(KeyCode::Char('h')))
        );
        assert_eq!(
            convert_key(KeyEvent::new(C::BackTab, M::SHIFT)),
            Some(Key::new(KeyCode::BackTab))
        );
        assert_eq!(
            convert_key(KeyEvent::new(C::Enter, M::NONE)),
            Some(Key::new(KeyCode::Enter))
        );
        let mut release = KeyEvent::new(C::Char('a'), M::NONE);
        release.kind = KeyEventKind::Release;
        assert_eq!(convert_key(release), None);
        assert_eq!(convert_key(KeyEvent::new(C::F(5), M::NONE)), None);
    }
}
