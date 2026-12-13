//! y/n confirmation (SWDD-005). Contract: widgets depend on this API.

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;

use crate::event::Key;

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
        todo!("SWDD-005")
    }

    /// One line: `<prompt> (y/n)`, in the warning colour.
    pub fn render(&self, area: Rect, buf: &mut Buffer) {
        todo!("SWDD-005")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::event::KeyCode;

    #[test]
    #[ignore = "SWDD-005: not implemented"]
    fn answers() {
        let c = Confirm::new("Delete?");
        assert_eq!(c.handle_key(Key::char('y')), ConfirmResult::Yes);
        assert_eq!(c.handle_key(Key::char('Y')), ConfirmResult::Yes);
        assert_eq!(c.handle_key(Key::char('n')), ConfirmResult::No);
        assert_eq!(c.handle_key(Key::new(KeyCode::Esc)), ConfirmResult::No);
        assert_eq!(c.handle_key(Key::char('x')), ConfirmResult::Pending);
        assert_eq!(c.handle_key(Key::new(KeyCode::Enter)), ConfirmResult::Pending);
    }
}
