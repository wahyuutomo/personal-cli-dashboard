//! App-level input events. Contract (SWDD-005, SWREQ-003).
//!
//! Only `terminal.rs` knows about crossterm; everything else uses these types.
//! Normalisation rule: for `KeyCode::Char`, Shift is folded into the character
//! (`J`, `?`, `{`) and `mods.shift` is always `false`.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum KeyCode {
    Char(char),
    Enter,
    Esc,
    Backspace,
    Delete,
    Tab,
    /// Shift-Tab.
    BackTab,
    Up,
    Down,
    Left,
    Right,
    Home,
    End,
    PageUp,
    PageDown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Mods {
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Key {
    pub code: KeyCode,
    pub mods: Mods,
}

impl Key {
    const NONE: Mods = Mods {
        ctrl: false,
        alt: false,
        shift: false,
    };

    /// A key with no modifiers.
    pub const fn new(code: KeyCode) -> Self {
        Self { code, mods: Self::NONE }
    }

    /// A character key with no modifiers, e.g. `Key::char('J')`.
    pub const fn char(c: char) -> Self {
        Self::new(KeyCode::Char(c))
    }

    /// Ctrl plus a lowercase character, e.g. `Key::ctrl('r')`.
    pub const fn ctrl(c: char) -> Self {
        Self {
            code: KeyCode::Char(c),
            mods: Mods {
                ctrl: true,
                alt: false,
                shift: false,
            },
        }
    }

    /// Alt plus any key, e.g. `Key::alt(KeyCode::Char('h'))`.
    pub const fn alt(code: KeyCode) -> Self {
        Self {
            code,
            mods: Mods {
                ctrl: false,
                alt: true,
                shift: false,
            },
        }
    }
}

/// Everything the event loop reacts to (SWDD-006).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AppEvent {
    Key(Key),
    Resize {
        width: u16,
        height: u16,
    },
    /// The 1-second tick.
    Tick,
    /// SIGTERM, SIGINT or SIGHUP was received; quit cleanly.
    Terminate,
}
