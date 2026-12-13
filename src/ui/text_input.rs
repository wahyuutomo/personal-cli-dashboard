//! Single-line text input (SWDD-005). Contract: widgets depend on this API.

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;

use crate::event::Key;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InputResult {
    /// Still editing (including after a rejected submit).
    Pending,
    /// Enter on non-blank text. The text is returned as typed (not trimmed).
    Submitted(String),
    /// Esc.
    Cancelled,
}

#[derive(Debug, Clone, Default)]
pub struct TextInput {
    value: String,
    /// Cursor position in chars (not bytes), 0..=value.chars().count().
    cursor: usize,
    error: Option<String>,
}

impl TextInput {
    pub fn new() -> Self {
        Self::default()
    }

    /// Pre-filled, cursor at the end.
    pub fn with_value(value: impl Into<String>) -> Self {
        todo!("SWDD-005")
    }

    pub fn value(&self) -> &str {
        &self.value
    }

    pub fn cursor(&self) -> usize {
        self.cursor
    }

    pub fn error(&self) -> Option<&str> {
        self.error.as_deref()
    }

    /// Shows a message under the line until the next edit. Used by widgets to reject a submit
    /// (e.g. an invalid due date) while keeping the input open.
    pub fn set_error(&mut self, message: impl Into<String>) {
        self.error = Some(message.into());
    }

    /// Enter submits (blank text sets an error and stays Pending), Esc cancels, printable chars
    /// insert at the cursor, Left/Right/Home/End/Ctrl-A/Ctrl-E move, Backspace/Delete delete,
    /// Ctrl-U clears. Any edit clears the error. Other keys are ignored.
    pub fn handle_key(&mut self, key: Key) -> InputResult {
        todo!("SWDD-005")
    }

    /// Line 1: `prompt` then the value, cursor shown in reverse video, scrolled so the cursor is
    /// visible. Line 2 (if `area.height >= 2` and there is an error): the error in red.
    pub fn render(&self, prompt: &str, area: Rect, buf: &mut Buffer) {
        todo!("SWDD-005")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::event::KeyCode;

    fn typ(t: &mut TextInput, s: &str) {
        for c in s.chars() {
            assert_eq!(t.handle_key(Key::char(c)), InputResult::Pending);
        }
    }

    #[test]
    #[ignore = "SWDD-005: not implemented"]
    fn type_and_submit() {
        let mut t = TextInput::new();
        typ(&mut t, "abc");
        assert_eq!(
            t.handle_key(Key::new(KeyCode::Enter)),
            InputResult::Submitted("abc".into())
        );
    }

    #[test]
    #[ignore = "SWDD-005: not implemented"]
    fn blank_submit_is_rejected() {
        let mut t = TextInput::new();
        typ(&mut t, "   ");
        assert_eq!(t.handle_key(Key::new(KeyCode::Enter)), InputResult::Pending);
        assert!(t.error().is_some());
        typ(&mut t, "x");
        assert!(t.error().is_none(), "an edit clears the error");
    }

    #[test]
    #[ignore = "SWDD-005: not implemented"]
    fn editing_keys() {
        let mut t = TextInput::with_value("héllo");
        assert_eq!(t.cursor(), 5);
        t.handle_key(Key::ctrl('a'));
        typ(&mut t, ">");
        assert_eq!(t.value(), ">héllo");
        t.handle_key(Key::new(KeyCode::End));
        t.handle_key(Key::new(KeyCode::Backspace));
        assert_eq!(t.value(), ">héll");
        t.handle_key(Key::new(KeyCode::Left));
        t.handle_key(Key::new(KeyCode::Left));
        t.handle_key(Key::new(KeyCode::Delete));
        assert_eq!(t.value(), ">hél");
        t.handle_key(Key::new(KeyCode::Home));
        t.handle_key(Key::new(KeyCode::Backspace)); // no-op at start
        assert_eq!(t.value(), ">hél");
        t.handle_key(Key::ctrl('u'));
        assert_eq!((t.value(), t.cursor()), ("", 0));
        assert_eq!(t.handle_key(Key::new(KeyCode::Esc)), InputResult::Cancelled);
    }

    #[test]
    #[ignore = "SWDD-005: not implemented"]
    fn renders_prompt_and_value() {
        let t = TextInput::with_value("milk");
        let area = Rect::new(0, 0, 20, 2);
        let mut buf = Buffer::empty(area);
        t.render("Add: ", area, &mut buf);
        let line: String = (0..20).map(|x| buf[(x, 0)].symbol().to_string()).collect();
        assert!(line.starts_with("Add: milk"));
    }
}
