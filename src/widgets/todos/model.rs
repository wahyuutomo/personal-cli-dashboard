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
        let text = text.into();
        let due = parse_due(&text);
        Self {
            done: false,
            text,
            due,
            raw: None,
        }
    }

    pub fn set_done(&mut self, done: bool) {
        self.done = done;
        self.raw = None;
    }

    /// Replaces the text and re-parses `due`.
    pub fn set_text(&mut self, text: impl Into<String>) {
        self.text = text.into();
        self.due = parse_due(&self.text);
        self.raw = None;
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
    let trailing_newline = text.is_empty() || text.ends_with('\n');
    let newline = match text.find('\n') {
        Some(i) if text[..i].ends_with('\r') => Newline::CrLf,
        _ => Newline::Lf,
    };
    let mut pieces: Vec<&str> = text.split('\n').collect();
    // `split` yields an empty last piece after a final `\n` (and for the empty text).
    let last_terminated = pieces.len() > 1 || text.is_empty();
    if last_terminated {
        pieces.pop();
    }
    let count = pieces.len();
    let lines = pieces
        .into_iter()
        .enumerate()
        .map(|(i, piece)| {
            // Only a `\r` before a real `\n` is part of the line ending.
            let terminated = i + 1 < count || trailing_newline;
            let line = if terminated {
                piece.strip_suffix('\r').unwrap_or(piece)
            } else {
                piece
            };
            parse_line(line)
        })
        .collect();
    TodoFile {
        lines,
        newline,
        trailing_newline,
    }
}

fn parse_line(line: &str) -> Line {
    let rest = line.strip_prefix("- ").or_else(|| line.strip_prefix("* "));
    if let Some(rest) = rest {
        let done = if rest.starts_with("[ ] ") {
            Some(false)
        } else if rest.starts_with("[x] ") || rest.starts_with("[X] ") {
            Some(true)
        } else {
            None
        };
        if let Some(done) = done {
            let text = rest[4..].to_string();
            let due = parse_due(&text);
            return Line::Task(Task {
                done,
                text,
                due,
                raw: Some(line.to_string()),
            });
        }
    }
    Line::Other(line.to_string())
}

pub fn write(file: &TodoFile) -> String {
    let nl = match file.newline {
        Newline::Lf => "\n",
        Newline::CrLf => "\r\n",
    };
    let rendered: Vec<String> = file
        .lines
        .iter()
        .map(|line| match line {
            Line::Other(s) => s.clone(),
            Line::Task(t) => match &t.raw {
                Some(raw) => raw.clone(),
                None => format!("- [{}] {}", if t.done { 'x' } else { ' ' }, t.text),
            },
        })
        .collect();
    let mut out = rendered.join(nl);
    if file.trailing_newline && !file.lines.is_empty() {
        out.push_str(nl);
    }
    out
}

/// The first `due:YYYY-MM-DD` token (whitespace-separated) that is a real date.
pub fn parse_due(text: &str) -> Option<NaiveDate> {
    text.split_whitespace()
        .filter_map(|tok| tok.strip_prefix("due:"))
        .find_map(|rest| NaiveDate::parse_from_str(rest, "%Y-%m-%d").ok())
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DueError {
    /// The offending token, e.g. `due:2026-13-01`.
    pub token: String,
}

/// For text typed by the user: replaces `due:today` / `due:tomorrow` with real dates and
/// rejects any other `due:` token that is not a real `YYYY-MM-DD` date.
pub fn expand_due_shortcuts(text: &str, today: NaiveDate) -> Result<String, DueError> {
    let mut out = String::with_capacity(text.len() + 8);
    let mut rest = text;
    while !rest.is_empty() {
        let is_space = rest.starts_with(char::is_whitespace);
        let end = rest.find(|c: char| c.is_whitespace() != is_space).unwrap_or(rest.len());
        let (run, tail) = rest.split_at(end);
        rest = tail;
        match run.strip_prefix("due:") {
            Some(value) if !is_space => {
                let date = match value {
                    "today" => Some(today),
                    "tomorrow" => today.succ_opt(),
                    other => NaiveDate::parse_from_str(other, "%Y-%m-%d").ok(),
                };
                match date {
                    Some(d) if value == "today" || value == "tomorrow" => {
                        out.push_str(&format!("due:{}", d.format("%Y-%m-%d")));
                    }
                    Some(_) => out.push_str(run),
                    None => {
                        return Err(DueError { token: run.to_string() });
                    }
                }
            }
            _ => out.push_str(run),
        }
    }
    Ok(out)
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
    fn changed_tasks_are_canonical() {
        let mut f = parse("* [X] Caps\r\n");
        if let Line::Task(t) = &mut f.lines[0] {
            t.set_done(false);
        }
        f.lines.push(Line::Task(Task::new("New due:2026-12-20")));
        assert_eq!(write(&f), "- [ ] Caps\r\n- [ ] New due:2026-12-20\r\n");
    }

    #[test]
    fn new_task_parses_due() {
        let t = Task::new("Pay rent due:2026-12-01");
        assert_eq!((t.done, t.due, t.is_unchanged()), (false, Some(d(2026, 12, 1)), false));
        let mut t = t;
        t.set_text("Pay rent");
        assert_eq!(t.due, None);
    }

    #[test]
    fn due_parsing() {
        assert_eq!(parse_due("a due:2026-02-29"), None); // 2026 is not a leap year
        assert_eq!(parse_due("a due:2028-02-29"), Some(d(2028, 2, 29)));
        assert_eq!(parse_due("due:2026-12-01 due:2026-12-02"), Some(d(2026, 12, 1)));
        assert_eq!(parse_due("due:bad due:2026-12-02"), Some(d(2026, 12, 2)));
        assert_eq!(parse_due("overdue:2026-12-01"), None);
        assert_eq!(parse_due("no date"), None);
    }

    #[test]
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
