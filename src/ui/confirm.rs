//! y/n confirmation (SWDD-005). Contract: widgets depend on this API.

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Color, Style};

use crate::event::{Key, KeyCode};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConfirmResult {
    Pending,
    Yes,
    No,
}

#[derive(Debug, Clone)]
pub struct Confirm {
    prompt: String,
}

impl Confirm {
    /// e.g. `Confirm::new("Delete \"Buy milk\"?")`; rendered as `<prompt> (y/n)`.
    pub fn new(prompt: impl Into<String>) -> Self {
        Self { prompt: prompt.into() }
    }

    pub fn prompt(&self) -> &str {
        &self.prompt
    }

    /// `y`/`Y` → Yes; `n`/`N`/Esc → No; anything else → Pending.
    pub fn handle_key(&self, key: Key) -> ConfirmResult {
        let plain = !key.mods.ctrl && !key.mods.alt;
        match key.code {
            KeyCode::Char('y' | 'Y') if plain => ConfirmResult::Yes,
            KeyCode::Char('n' | 'N') if plain => ConfirmResult::No,
            KeyCode::Esc => ConfirmResult::No,
            _ => ConfirmResult::Pending,
        }
    }

    /// One line: `<prompt> (y/n)`, in the warning colour.
    pub fn render(&self, area: Rect, buf: &mut Buffer) {
        if area.width == 0 || area.height == 0 {
            return;
        }
        let text = format!("{} (y/n)", self.prompt);
        buf.set_stringn(
            area.x,
            area.y,
            &text,
            usize::from(area.width),
            Style::default().fg(Color::Yellow),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn answers() {
        let c = Confirm::new("Delete?");
        assert_eq!(c.handle_key(Key::char('y')), ConfirmResult::Yes);
        assert_eq!(c.handle_key(Key::char('Y')), ConfirmResult::Yes);
        assert_eq!(c.handle_key(Key::char('n')), ConfirmResult::No);
        assert_eq!(c.handle_key(Key::new(KeyCode::Esc)), ConfirmResult::No);
        assert_eq!(c.handle_key(Key::char('x')), ConfirmResult::Pending);
        assert_eq!(c.handle_key(Key::new(KeyCode::Enter)), ConfirmResult::Pending);
    }

    #[test]
    fn ctrl_letters_do_not_answer() {
        let c = Confirm::new("Delete?");
        assert_eq!(c.handle_key(Key::ctrl('y')), ConfirmResult::Pending);
    }

    #[test]
    fn renders_prompt_with_choices_in_yellow() {
        let c = Confirm::new("Delete?");
        let area = Rect::new(0, 0, 30, 1);
        let mut buf = Buffer::empty(area);
        c.render(area, &mut buf);
        let line: String = (0..30).map(|x| buf[(x, 0)].symbol().to_string()).collect();
        assert!(line.starts_with("Delete? (y/n)"));
        assert_eq!(buf[(0, 0)].fg, Color::Yellow);
    }
}
