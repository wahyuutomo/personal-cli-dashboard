//! Single-line text input (SWDD-005). Contract: widgets depend on this API.

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};
use unicode_width::UnicodeWidthChar;

use crate::event::{Key, KeyCode};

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
        let value = value.into();
        let cursor = value.chars().count();
        Self {
            value,
            cursor,
            error: None,
        }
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

    fn char_len(&self) -> usize {
        self.value.chars().count()
    }

    /// Byte offset of the char at `char_idx` (or the end of the string).
    fn byte_at(&self, char_idx: usize) -> usize {
        self.value
            .char_indices()
            .nth(char_idx)
            .map_or(self.value.len(), |(i, _)| i)
    }

    fn insert(&mut self, c: char) {
        let at = self.byte_at(self.cursor);
        self.value.insert(at, c);
        self.cursor += 1;
        self.error = None;
    }

    /// Removes the char at `char_idx` and clears the error.
    fn remove_at(&mut self, char_idx: usize) {
        let at = self.byte_at(char_idx);
        self.value.remove(at);
        self.error = None;
    }

    /// Enter submits (blank text sets an error and stays Pending), Esc cancels, printable chars
    /// insert at the cursor, Left/Right/Home/End/Ctrl-A/Ctrl-E move, Backspace/Delete delete,
    /// Ctrl-U clears. Any edit clears the error. Other keys are ignored.
    pub fn handle_key(&mut self, key: Key) -> InputResult {
        let ctrl = key.mods.ctrl;
        let alt = key.mods.alt;
        let len = self.char_len();
        match key.code {
            KeyCode::Enter => {
                if self.value.trim().is_empty() {
                    self.error = Some("Cannot be empty".into());
                    return InputResult::Pending;
                }
                return InputResult::Submitted(self.value.clone());
            }
            KeyCode::Esc => return InputResult::Cancelled,
            KeyCode::Char(c) if !ctrl && !alt => self.insert(c),
            KeyCode::Char('a') if ctrl => self.cursor = 0,
            KeyCode::Char('e') if ctrl => self.cursor = len,
            KeyCode::Char('u') if ctrl => {
                if !self.value.is_empty() {
                    self.value.clear();
                    self.cursor = 0;
                    self.error = None;
                }
            }
            KeyCode::Left => self.cursor = self.cursor.saturating_sub(1),
            KeyCode::Right => self.cursor = (self.cursor + 1).min(len),
            KeyCode::Home => self.cursor = 0,
            KeyCode::End => self.cursor = len,
            KeyCode::Backspace => {
                if self.cursor > 0 {
                    self.cursor -= 1;
                    self.remove_at(self.cursor);
                }
            }
            KeyCode::Delete if self.cursor < len => self.remove_at(self.cursor),
            _ => {}
        }
        InputResult::Pending
    }

    /// Line 1: `prompt` then the value, cursor shown in reverse video, scrolled so the cursor is
    /// visible. Line 2 (if `area.height >= 2` and there is an error): the error in red.
    pub fn render(&self, prompt: &str, area: Rect, buf: &mut Buffer) {
        if area.width == 0 || area.height == 0 {
            return;
        }
        let plain = Style::default();
        let cursor_style = Style::default().add_modifier(Modifier::REVERSED);
        let right = area.right();
        let y = area.y;
        let remaining = |x: u16| usize::from(right.saturating_sub(x));

        let (text_x, _) = buf.set_stringn(area.x, y, prompt, remaining(area.x), plain);

        let chars: Vec<char> = self.value.chars().collect();
        let cursor = self.cursor.min(chars.len());
        // Width of the cell the cursor sits on (a space at the end of the text).
        let cell_w = chars
            .get(cursor)
            .and_then(|c| UnicodeWidthChar::width(*c))
            .unwrap_or(1)
            .max(1);
        let avail = remaining(text_x);
        let before_budget = avail.saturating_sub(cell_w);

        // Scroll: the first char shown is the earliest one that still fits before the cursor.
        let mut start = cursor;
        let mut used = 0;
        while start > 0 {
            let w = UnicodeWidthChar::width(chars[start - 1]).unwrap_or(0);
            if used + w > before_budget {
                break;
            }
            used += w;
            start -= 1;
        }

        let before: String = chars[start..cursor].iter().collect();
        let under_cursor: String = chars.get(cursor).map_or_else(|| " ".to_string(), char::to_string);
        let after: String = chars.get(cursor + 1..).unwrap_or_default().iter().collect();

        let (x1, _) = buf.set_stringn(text_x, y, &before, avail, plain);
        let (x2, _) = buf.set_stringn(x1, y, &under_cursor, remaining(x1), cursor_style);
        buf.set_stringn(x2, y, &after, remaining(x2), plain);

        if let Some(err) = &self.error
            && area.height >= 2
        {
            buf.set_stringn(
                area.x,
                y + 1,
                err,
                usize::from(area.width),
                Style::default().fg(Color::Red),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn typ(t: &mut TextInput, s: &str) {
        for c in s.chars() {
            assert_eq!(t.handle_key(Key::char(c)), InputResult::Pending);
        }
    }

    fn line(buf: &Buffer, y: u16, width: u16) -> String {
        (0..width).map(|x| buf[(x, y)].symbol().to_string()).collect()
    }

    #[test]
    fn type_and_submit() {
        let mut t = TextInput::new();
        typ(&mut t, "abc");
        assert_eq!(
            t.handle_key(Key::new(KeyCode::Enter)),
            InputResult::Submitted("abc".into())
        );
    }

    #[test]
    fn blank_submit_is_rejected() {
        let mut t = TextInput::new();
        typ(&mut t, "   ");
        assert_eq!(t.handle_key(Key::new(KeyCode::Enter)), InputResult::Pending);
        assert!(t.error().is_some());
        typ(&mut t, "x");
        assert!(t.error().is_none(), "an edit clears the error");
    }

    #[test]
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
    fn insert_in_middle_and_delete_multibyte() {
        let mut t = TextInput::with_value("aé b");
        t.handle_key(Key::new(KeyCode::Home));
        t.handle_key(Key::new(KeyCode::Right));
        t.handle_key(Key::new(KeyCode::Right));
        typ(&mut t, "X");
        assert_eq!(t.value(), "aéX b");
        t.handle_key(Key::new(KeyCode::Delete));
        assert_eq!(t.value(), "aéXb");
    }

    #[test]
    fn ctrl_e_moves_to_end_and_cursor_is_clamped() {
        let mut t = TextInput::with_value("ab");
        t.handle_key(Key::new(KeyCode::Home));
        t.handle_key(Key::new(KeyCode::Left));
        assert_eq!(t.cursor(), 0);
        t.handle_key(Key::ctrl('e'));
        assert_eq!(t.cursor(), 2);
        t.handle_key(Key::new(KeyCode::Right));
        assert_eq!(t.cursor(), 2);
    }

    #[test]
    fn renders_prompt_and_value() {
        let t = TextInput::with_value("milk");
        let area = Rect::new(0, 0, 20, 2);
        let mut buf = Buffer::empty(area);
        t.render("Add: ", area, &mut buf);
        let line: String = (0..20).map(|x| buf[(x, 0)].symbol().to_string()).collect();
        assert!(line.starts_with("Add: milk"));
    }

    #[test]
    fn long_value_scrolls_to_keep_cursor_visible() {
        let t = TextInput::with_value("abcdefghijklmnopqrstuvwxyz");
        let area = Rect::new(0, 0, 10, 1);
        let mut buf = Buffer::empty(area);
        t.render("> ", area, &mut buf);
        // 8 columns after the prompt: 7 chars before the cursor, then the cursor cell (a space).
        assert_eq!(line(&buf, 0, 10), "> tuvwxyz ");
        assert!(buf[(9, 0)].modifier.contains(Modifier::REVERSED));
    }

    #[test]
    fn cursor_in_the_middle_is_visible_and_reversed() {
        let mut t = TextInput::with_value("abcdefghijklmnopqrstuvwxyz");
        t.handle_key(Key::new(KeyCode::Home));
        for _ in 0..12 {
            t.handle_key(Key::new(KeyCode::Right));
        }
        let area = Rect::new(0, 0, 10, 1);
        let mut buf = Buffer::empty(area);
        t.render("", area, &mut buf);
        let reversed: Vec<u16> = (0..10)
            .filter(|&x| buf[(x, 0)].modifier.contains(Modifier::REVERSED))
            .collect();
        assert_eq!(reversed.len(), 1);
        assert_eq!(buf[(reversed[0], 0)].symbol(), "m");
    }

    #[test]
    fn error_is_drawn_on_second_line() {
        let mut t = TextInput::new();
        t.set_error("Bad date");
        let area = Rect::new(0, 0, 20, 2);
        let mut buf = Buffer::empty(area);
        t.render("Due: ", area, &mut buf);
        assert_eq!(line(&buf, 1, 20).trim_end(), "Bad date");
        assert_eq!(buf[(0, 1)].fg, Color::Red);
    }
}
