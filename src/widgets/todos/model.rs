//! Todos file model (SWDD-008, SWREQ-012). Pure: no I/O, no clock.
//!
//! Round-trip rule: `write(&parse(s)) == s` for any `s`. Unchanged task lines are written back
//! byte-for-byte; changed or new tasks are written in the canonical form `- [ ] text` /
//! `- [x] text`.

use chrono::NaiveDate;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Task {
    pub done: bool,
    /// The text after the checkbox, including any `due:` token.
    pub text: String,
    /// The first valid `due:YYYY-MM-DD` token in `text`.
    pub due: Option<NaiveDate>,
    /// The original line, while the task is unchanged. Cleared by the setters.
    raw: Option<String>,
}

impl Task {
    /// A new open task; `due` is parsed from `text`.
    pub fn new(text: impl Into<String>) -> Self {
        todo!("SWDD-008")
    }

    pub fn set_done(&mut self, done: bool) {
        todo!("SWDD-008")
    }

    /// Replaces the text and re-parses `due`.
    pub fn set_text(&mut self, text: impl Into<String>) {
        todo!("SWDD-008")
    }

    pub fn is_unchanged(&self) -> bool {
        self.raw.is_some()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Line {
    Task(Task),
    /// Any non-task line, kept exactly (without its line ending).
    Other(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Newline {
    Lf,
    CrLf,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TodoFile {
    pub lines: Vec<Line>,
    /// Taken from the first line ending in the file; `Lf` if there is none.
    pub newline: Newline,
    /// Whether the last line ends with a newline. `true` for an empty file.
    pub trailing_newline: bool,
}

/// Never fails: anything that is not a task line is `Line::Other`.
pub fn parse(text: &str) -> TodoFile {
    todo!("SWDD-008")
}

pub fn write(file: &TodoFile) -> String {
    todo!("SWDD-008")
}

/// The first `due:YYYY-MM-DD` token (whitespace-separated) that is a real date.
pub fn parse_due(text: &str) -> Option<NaiveDate> {
    todo!("SWDD-008")
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DueError {
    /// The offending token, e.g. `due:2026-13-01`.
    pub token: String,
}

/// For text typed by the user: replaces `due:today` / `due:tomorrow` with real dates and
/// rejects any other `due:` token that is not a real `YYYY-MM-DD` date.
pub fn expand_due_shortcuts(text: &str, today: NaiveDate) -> Result<String, DueError> {
    todo!("SWDD-008")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(y: i32, m: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, day).unwrap()
    }

    fn task(l: &Line) -> &Task {
        match l {
            Line::Task(t) => t,
            Line::Other(o) => panic!("expected task, got Other({o:?})"),
        }
    }

    const SAMPLE: &str = "# Work\n- [ ] Write spec due:2026-12-15\n- [x] Set up Rust project\n\n* [X] Caps\n  - [ ] indented\n- [ ]nospace\n-  [ ] two spaces\n";

    #[test]
    #[ignore = "SWDD-008: not implemented"]
    fn parse_sample() {
        let f = parse(SAMPLE);
        assert_eq!(f.lines.len(), 8);
        assert_eq!(f.lines[0], Line::Other("# Work".into()));
        let t = task(&f.lines[1]);
        assert_eq!(
            (t.done, t.text.as_str(), t.due),
            (false, "Write spec due:2026-12-15", Some(d(2026, 12, 15)))
        );
        assert!(task(&f.lines[2]).done);
        assert_eq!(f.lines[3], Line::Other("".into()));
        let caps = task(&f.lines[4]);
        assert_eq!((caps.done, caps.text.as_str()), (true, "Caps"));
        // Indented, missing space, or extra space: not tasks in V1.
        assert!(matches!(f.lines[5], Line::Other(_)));
        assert!(matches!(f.lines[6], Line::Other(_)));
        assert!(matches!(f.lines[7], Line::Other(_)));
    }

    #[test]
    #[ignore = "SWDD-008: not implemented"]
    fn round_trips_byte_for_byte() {
        for s in [
            SAMPLE,
            "",
            "\n",
            "- [ ] a",
            "- [ ] a\r\n- [x] b\r\n",
            "text\n\n\n",
            "- [ ] ünïcödé 🎉\n",
        ] {
            assert_eq!(write(&parse(s)), s, "round trip of {s:?}");
        }
    }

    #[test]
    #[ignore = "SWDD-008: not implemented"]
    fn changed_tasks_are_canonical() {
        let mut f = parse("* [X] Caps\r\n");
        if let Line::Task(t) = &mut f.lines[0] {
            t.set_done(false);
        }
        f.lines.push(Line::Task(Task::new("New due:2026-12-20")));
        assert_eq!(write(&f), "- [ ] Caps\r\n- [ ] New due:2026-12-20\r\n");
    }

    #[test]
    #[ignore = "SWDD-008: not implemented"]
    fn new_task_parses_due() {
        let t = Task::new("Pay rent due:2026-12-01");
        assert_eq!((t.done, t.due, t.is_unchanged()), (false, Some(d(2026, 12, 1)), false));
        let mut t = t;
        t.set_text("Pay rent");
        assert_eq!(t.due, None);
    }

    #[test]
    #[ignore = "SWDD-008: not implemented"]
    fn due_parsing() {
        assert_eq!(parse_due("a due:2026-02-29"), None); // 2026 is not a leap year
        assert_eq!(parse_due("a due:2028-02-29"), Some(d(2028, 2, 29)));
        assert_eq!(parse_due("due:2026-12-01 due:2026-12-02"), Some(d(2026, 12, 1)));
        assert_eq!(parse_due("due:bad due:2026-12-02"), Some(d(2026, 12, 2)));
        assert_eq!(parse_due("overdue:2026-12-01"), None);
        assert_eq!(parse_due("no date"), None);
    }

    #[test]
    #[ignore = "SWDD-008: not implemented"]
    fn due_shortcuts() {
        let today = d(2026, 12, 13);
        assert_eq!(
            expand_due_shortcuts("Pay due:today", today),
            Ok("Pay due:2026-12-13".into())
        );
        assert_eq!(
            expand_due_shortcuts("due:tomorrow Pay", today),
            Ok("due:2026-12-14 Pay".into())
        );
        assert_eq!(
            expand_due_shortcuts("Party due:tomorrow", d(2026, 12, 31)),
            Ok("Party due:2027-01-01".into())
        );
        assert_eq!(
            expand_due_shortcuts("x due:2026-12-20", today),
            Ok("x due:2026-12-20".into())
        );
        assert_eq!(expand_due_shortcuts("no date", today), Ok("no date".into()));
        assert_eq!(
            expand_due_shortcuts("x due:2026-13-01", today),
            Err(DueError {
                token: "due:2026-13-01".into()
            })
        );
        assert_eq!(
            expand_due_shortcuts("x due:soon", today),
            Err(DueError {
                token: "due:soon".into()
            })
        );
    }
}
