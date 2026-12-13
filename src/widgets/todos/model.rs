//! Todos file model (SWDD-008, SWDD-011, SWREQ-012). Pure: no I/O, no clock.
//!
//! Round-trip rule: `write(&parse(s)) == s` for any `s`. Unchanged task lines are written back
//! byte-for-byte; changed or new tasks are written in the canonical form `- [ ] text` /
//! `- [x] text`.

use std::fmt;

use chrono::{Days, NaiveDate, NaiveDateTime, NaiveTime, TimeDelta};

use super::schedule::truncate_to_minute;

/// A due date (a deadline) or a due date and time (a reminder). SWDD-011.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Due {
    pub date: NaiveDate,
    pub time: Option<NaiveTime>,
}

impl Due {
    pub fn date(date: NaiveDate) -> Self {
        Self { date, time: None }
    }

    /// Seconds and smaller are dropped.
    pub fn at(dt: NaiveDateTime) -> Self {
        let dt = truncate_to_minute(dt);
        Self {
            date: dt.date(),
            time: Some(dt.time()),
        }
    }

    pub fn datetime(&self) -> Option<NaiveDateTime> {
        self.time.map(|t| self.date.and_time(t))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Repeat {
    Day,
    Weekday,
    Week,
    Month,
    Year,
}

/// Why typed todo text was rejected. `Display` gives the message shown in the input.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EntryError {
    BadDue(String),
    UnknownRepeat(String),
    RepeatWithoutDue,
}

impl fmt::Display for EntryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BadDue(t) => write!(
                f,
                "Invalid {t}: use due:today, due:tomorrow@9:30, due:2026-12-24, due:18:00 or due:+15m"
            ),
            Self::UnknownRepeat(t) => write!(
                f,
                "Unknown {t}: use every:day, every:weekday, every:week, every:month or every:year"
            ),
            Self::RepeatWithoutDue => write!(f, "every: needs a due: date"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Task {
    pub done: bool,
    /// The text after the checkbox, including any `due:` token.
    pub text: String,
    /// The first valid `due:` token in `text` (SWDD-011).
    pub due: Option<Due>,
    /// The first valid `every:` token in `text`; only meaningful with `due`.
    pub repeat: Option<Repeat>,
    /// The original line, while the task is unchanged. Cleared by the setters.
    raw: Option<String>,
}

impl Task {
    /// A new open task; `due` is parsed from `text`.
    pub fn new(text: impl Into<String>) -> Self {
        let text = text.into();
        let due = parse_due(&text);
        let repeat = parse_repeat(&text);
        Self {
            done: false,
            text,
            due,
            repeat,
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
        self.repeat = parse_repeat(&self.text);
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
            let repeat = parse_repeat(&text);
            return Line::Task(Task {
                done,
                text,
                due,
                repeat,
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

/// Byte ranges of the whitespace-separated tokens of `text`.
fn token_spans(text: &str) -> Vec<(usize, usize)> {
    let mut spans = Vec::new();
    let mut start = None;
    for (i, c) in text.char_indices() {
        match (c.is_whitespace(), start) {
            (false, None) => start = Some(i),
            (true, Some(s)) => {
                spans.push((s, i));
                start = None;
            }
            _ => {}
        }
    }
    if let Some(s) = start {
        spans.push((s, text.len()));
    }
    spans
}

/// True when `s` has the length of `shape` and its ASCII punctuation, where `#` is a digit.
fn has_shape(s: &str, shape: &str) -> bool {
    s.len() == shape.len()
        && s.bytes()
            .zip(shape.bytes())
            .all(|(b, p)| if p == b'#' { b.is_ascii_digit() } else { b == p })
}

/// Strictly `YYYY-MM-DD`.
fn parse_date(s: &str) -> Option<NaiveDate> {
    if has_shape(s, "####-##-##") {
        NaiveDate::parse_from_str(s, "%Y-%m-%d").ok()
    } else {
        None
    }
}

/// A `due:` value: exactly `YYYY-MM-DD` or `YYYY-MM-DDTHH:MM`.
fn parse_due_value(value: &str) -> Option<Due> {
    if has_shape(value, "####-##-##T##:##") {
        let date = parse_date(value.get(..10)?)?;
        let time = NaiveTime::parse_from_str(value.get(11..)?, "%H:%M").ok()?;
        Some(Due { date, time: Some(time) })
    } else {
        parse_date(value).map(Due::date)
    }
}

fn parse_due_token(token: &str) -> Option<Due> {
    token.strip_prefix("due:").and_then(parse_due_value)
}

fn repeat_word(word: &str) -> Option<Repeat> {
    match word {
        "day" => Some(Repeat::Day),
        "weekday" => Some(Repeat::Weekday),
        "week" => Some(Repeat::Week),
        "month" => Some(Repeat::Month),
        "year" => Some(Repeat::Year),
        _ => None,
    }
}

fn parse_repeat_token(token: &str) -> Option<Repeat> {
    token.strip_prefix("every:").and_then(repeat_word)
}

/// The first `due:` token whose value is `YYYY-MM-DD` or `YYYY-MM-DDTHH:MM`. SWDD-011.
pub fn parse_due(text: &str) -> Option<Due> {
    token_spans(text)
        .into_iter()
        .find_map(|(s, e)| parse_due_token(&text[s..e]))
}

/// The first exact `every:day|weekday|week|month|year` token.
pub fn parse_repeat(text: &str) -> Option<Repeat> {
    token_spans(text)
        .into_iter()
        .find_map(|(s, e)| parse_repeat_token(&text[s..e]))
}

/// `due:2026-12-20` or `due:2026-12-20T09:30`.
pub fn format_due(due: Due) -> String {
    let date = due.date.format("%Y-%m-%d");
    match due.time {
        Some(time) => format!("due:{date}T{}", time.format("%H:%M")),
        None => format!("due:{date}"),
    }
}

/// Replaces the token `parse_due` picks (or appends one), keeping all other spacing.
pub fn replace_due(text: &str, due: Due) -> String {
    let new = format_due(due);
    match token_spans(text)
        .into_iter()
        .find(|&(s, e)| parse_due_token(&text[s..e]).is_some())
    {
        Some((s, e)) => format!("{}{new}{}", &text[..s], &text[e..]),
        None => format!("{text} {new}"),
    }
}

/// Tokens not starting with `due:` or `every:`, joined with single spaces.
pub fn display_text(text: &str) -> String {
    text.split_whitespace()
        .filter(|t| !t.starts_with("due:") && !t.starts_with("every:"))
        .collect::<Vec<_>>()
        .join(" ")
}

/// For text typed by the user: expands every `due:` shortcut to the full form and checks
/// `every:` tokens (SWDD-011, *Entry*).
pub fn expand_due_shortcuts(text: &str, now: NaiveDateTime) -> Result<String, EntryError> {
    let mut out = String::with_capacity(text.len());
    let mut last = 0;
    let mut has_due = false;
    let mut valid_repeat = false;
    let mut unknown_repeat: Option<String> = None;
    for (s, e) in token_spans(text) {
        let token = &text[s..e];
        out.push_str(&text[last..s]);
        last = e;
        if let Some(value) = token.strip_prefix("due:") {
            has_due = true;
            let due = expand_value(value, now).ok_or_else(|| EntryError::BadDue(token.to_string()))?;
            out.push_str(&format_due(due));
            continue;
        }
        if token.starts_with("every:") {
            if parse_repeat_token(token).is_some() {
                valid_repeat = true;
            } else if unknown_repeat.is_none() {
                unknown_repeat = Some(token.to_string());
            }
        }
        out.push_str(token);
    }
    out.push_str(&text[last..]);
    if let Some(token) = unknown_repeat {
        return Err(EntryError::UnknownRepeat(token));
    }
    if valid_repeat && !has_due {
        return Err(EntryError::RepeatWithoutDue);
    }
    Ok(out)
}

/// One `due:` value, expanded (SWDD-011, *Entry*). `None` when it is not a valid shortcut.
fn expand_value(value: &str, now: NaiveDateTime) -> Option<Due> {
    let today = now.date();
    if let Some(due) = parse_due_value(value) {
        return Some(due);
    }
    if let Some((day, time)) = value.split_once('@') {
        return Some(Due {
            date: day_word(day, today)?,
            time: Some(clock(time)?),
        });
    }
    if let Some(amount) = value.strip_prefix('+') {
        return relative(amount, now);
    }
    if let Some(date) = day_word(value, today) {
        return Some(Due::date(date));
    }
    let time = clock(value)?;
    let date = if today.and_time(time) > now {
        today
    } else {
        today.checked_add_days(Days::new(1))?
    };
    Some(Due { date, time: Some(time) })
}

/// `today`, `tomorrow` or `YYYY-MM-DD`.
fn day_word(word: &str, today: NaiveDate) -> Option<NaiveDate> {
    match word {
        "today" => Some(today),
        "tomorrow" => today.checked_add_days(Days::new(1)),
        _ => parse_date(word),
    }
}

/// `H:MM` or `HH:MM`: hour 0–23, minute 00–59.
fn clock(s: &str) -> Option<NaiveTime> {
    let (h, m) = s.split_once(':')?;
    let all_digits = |p: &str| p.bytes().all(|b| b.is_ascii_digit());
    if !(1..=2).contains(&h.len()) || !all_digits(h) || m.len() != 2 || !all_digits(m) {
        return None;
    }
    NaiveTime::from_hms_opt(h.parse().ok()?, m.parse().ok()?, 0)
}

/// `N` followed by `m`, `h` or `d` (the `+` is already removed). Minutes and hours are
/// counted from `now` truncated to the minute; days from today.
fn relative(amount: &str, now: NaiveDateTime) -> Option<Due> {
    let unit = amount.chars().last()?;
    let digits = amount.strip_suffix(unit)?;
    if !(1..=5).contains(&digits.len()) || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let n: i64 = digits.parse().ok()?;
    if n < 1 {
        return None;
    }
    let base = truncate_to_minute(now);
    match unit {
        'm' => Some(Due::at(base.checked_add_signed(TimeDelta::try_minutes(n)?)?)),
        'h' => Some(Due::at(base.checked_add_signed(TimeDelta::try_hours(n)?)?)),
        'd' => Some(Due::date(now.date().checked_add_days(Days::new(n.unsigned_abs()))?)),
        _ => None,
    }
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
            (false, "Write spec due:2026-12-15", Some(Due::date(d(2026, 12, 15))))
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
        assert_eq!(
            (t.done, t.due, t.is_unchanged()),
            (false, Some(Due::date(d(2026, 12, 1))), false)
        );
        let mut t = t;
        t.set_text("Pay rent");
        assert_eq!(t.due, None);
    }

    #[test]
    fn due_parsing() {
        assert_eq!(parse_due("a due:2026-02-29"), None); // 2026 is not a leap year
        assert_eq!(parse_due("a due:2028-02-29"), Some(Due::date(d(2028, 2, 29))));
        assert_eq!(
            parse_due("due:2026-12-01 due:2026-12-02"),
            Some(Due::date(d(2026, 12, 1)))
        );
        assert_eq!(parse_due("due:bad due:2026-12-02"), Some(Due::date(d(2026, 12, 2))));
        assert_eq!(parse_due("overdue:2026-12-01"), None);
        assert_eq!(parse_due("no date"), None);
    }

    #[test]
    fn due_shortcuts() {
        let today = d(2026, 12, 13).and_hms_opt(12, 0, 30).unwrap();
        assert_eq!(
            expand_due_shortcuts("Pay due:today", today),
            Ok("Pay due:2026-12-13".into())
        );
        assert_eq!(
            expand_due_shortcuts("due:tomorrow Pay", today),
            Ok("due:2026-12-14 Pay".into())
        );
        assert_eq!(
            expand_due_shortcuts("Party due:tomorrow", d(2026, 12, 31).and_hms_opt(8, 0, 0).unwrap()),
            Ok("Party due:2027-01-01".into())
        );
        assert_eq!(
            expand_due_shortcuts("x due:2026-12-20", today),
            Ok("x due:2026-12-20".into())
        );
        assert_eq!(expand_due_shortcuts("no date", today), Ok("no date".into()));
        assert_eq!(
            expand_due_shortcuts("x due:2026-13-01", today),
            Err(EntryError::BadDue("due:2026-13-01".into()))
        );
        assert_eq!(
            expand_due_shortcuts("x due:soon", today),
            Err(EntryError::BadDue("due:soon".into()))
        );
    }

    fn dt(y: i32, m: u32, day: u32, h: u32, min: u32, s: u32) -> NaiveDateTime {
        d(y, m, day).and_hms_opt(h, min, s).unwrap()
    }

    fn timed(y: i32, m: u32, day: u32, h: u32, min: u32) -> Due {
        Due::at(dt(y, m, day, h, min, 0))
    }

    #[test]
    fn parse_due_table() {
        assert_eq!(parse_due("a due:2026-02-29"), None);
        assert_eq!(parse_due("a due:2028-02-29"), Some(Due::date(d(2028, 2, 29))));
        assert_eq!(
            parse_due("due:2026-12-01 due:2026-12-02"),
            Some(Due::date(d(2026, 12, 1)))
        );
        assert_eq!(parse_due("due:bad due:2026-12-02"), Some(Due::date(d(2026, 12, 2))));
        assert_eq!(parse_due("x due:2026-12-14T09:30"), Some(timed(2026, 12, 14, 9, 30)));
        assert_eq!(parse_due("x due:2026-12-14T9:30"), None);
        assert_eq!(parse_due("x due:2026-12-14T24:00"), None);
        assert_eq!(parse_due("overdue:2026-12-01"), None);
        assert_eq!(parse_due("no date"), None);
    }

    #[test]
    fn parse_repeat_words() {
        assert_eq!(parse_repeat("x due:2026-12-01 every:day"), Some(Repeat::Day));
        assert_eq!(parse_repeat("every:weekday"), Some(Repeat::Weekday));
        assert_eq!(parse_repeat("every:week"), Some(Repeat::Week));
        assert_eq!(parse_repeat("every:month"), Some(Repeat::Month));
        assert_eq!(parse_repeat("every:year"), Some(Repeat::Year));
        assert_eq!(parse_repeat("every:fortnight"), None);
        assert_eq!(parse_repeat("every:"), None);
        assert_eq!(parse_repeat("xevery:week"), None);
    }

    #[test]
    fn format_due_forms() {
        assert_eq!(format_due(Due::date(d(2026, 12, 20))), "due:2026-12-20");
        assert_eq!(format_due(timed(2026, 12, 20, 9, 30)), "due:2026-12-20T09:30");
    }

    #[test]
    fn replace_due_table() {
        assert_eq!(
            replace_due("Pay  due:2026-12-01 every:month", Due::date(d(2027, 1, 1))),
            "Pay  due:2027-01-01 every:month"
        );
        assert_eq!(
            replace_due("Tea", timed(2026, 12, 13, 12, 10)),
            "Tea due:2026-12-13T12:10"
        );
        assert_eq!(
            replace_due("Tea due:2026-12-13T12:10 every:week", Due::date(d(2026, 12, 14))),
            "Tea due:2026-12-14 every:week"
        );
    }

    #[test]
    fn display_text_table() {
        assert_eq!(
            display_text("Call  the dentist due:2026-12-14T09:30 every:week"),
            "Call the dentist"
        );
        assert_eq!(display_text("due:2026-12-01"), "");
    }

    #[test]
    fn expand_due_shortcuts_table() {
        let now = dt(2026, 12, 13, 12, 0, 30);
        let ok = |text: &str| expand_due_shortcuts(text, now);
        let cases = [
            ("Pay due:today", "Pay due:2026-12-13"),
            ("due:tomorrow Pay", "due:2026-12-14 Pay"),
            ("x due:2026-12-20", "x due:2026-12-20"),
            ("Call due:tomorrow@9:30", "Call due:2026-12-14T09:30"),
            ("x due:2026-12-24@18:00", "x due:2026-12-24T18:00"),
            ("x due:2026-12-24T18:00", "x due:2026-12-24T18:00"),
            ("x due:9:30", "x due:2026-12-14T09:30"),
            ("x due:18:00", "x due:2026-12-13T18:00"),
            ("x due:12:00", "x due:2026-12-14T12:00"),
            ("Tea due:+15m", "Tea due:2026-12-13T12:15"),
            ("x due:+2h", "x due:2026-12-13T14:00"),
            ("x due:+3d", "x due:2026-12-16"),
            ("a  due:today   b", "a  due:2026-12-13   b"),
            ("x due:today every:week", "x due:2026-12-13 every:week"),
            ("no date", "no date"),
        ];
        for (input, expected) in cases {
            assert_eq!(ok(input), Ok(expected.to_string()), "input {input:?}");
        }
        assert_eq!(
            expand_due_shortcuts("Party due:tomorrow", dt(2026, 12, 31, 8, 0, 0)),
            Ok("Party due:2027-01-01".into())
        );
    }

    #[test]
    fn expand_due_shortcuts_errors() {
        let now = dt(2026, 12, 13, 12, 0, 30);
        for token in [
            "due:2026-13-01",
            "due:soon",
            "due:2026-02-30",
            "due:tomorrow@25:00",
            "due:+0m",
            "due:9:5",
        ] {
            let text = format!("x {token}");
            assert_eq!(
                expand_due_shortcuts(&text, now),
                Err(EntryError::BadDue(token.to_string())),
                "input {text:?}"
            );
        }
        assert_eq!(
            expand_due_shortcuts("x due:today every:fortnight", now),
            Err(EntryError::UnknownRepeat("every:fortnight".into()))
        );
        assert_eq!(
            expand_due_shortcuts("x every:week", now),
            Err(EntryError::RepeatWithoutDue)
        );
    }

    #[test]
    fn entry_error_messages() {
        assert_eq!(
            EntryError::BadDue("due:soon".into()).to_string(),
            "Invalid due:soon: use due:today, due:tomorrow@9:30, due:2026-12-24, due:18:00 or due:+15m"
        );
        assert_eq!(
            EntryError::UnknownRepeat("every:fortnight".into()).to_string(),
            "Unknown every:fortnight: use every:day, every:weekday, every:week, every:month or every:year"
        );
        assert_eq!(EntryError::RepeatWithoutDue.to_string(), "every: needs a due: date");
    }

    #[test]
    fn round_trips_timed_and_repeating_tasks() {
        let s = "- [ ] Stand-up due:2026-12-13T09:00 every:day\n\
                 - [x] Rent due:2026-12-01 every:month\n\
                 * [ ] Bins due:2026-12-15T18:30 every:week   \n\
                 Notes between\n\
                 - [ ] Plain\n";
        let mut f = parse(s);
        assert_eq!(write(&f), s);

        let Line::Task(stand_up) = &f.lines[0] else {
            panic!("expected task")
        };
        assert_eq!(stand_up.due, Some(timed(2026, 12, 13, 9, 0)));
        assert_eq!(stand_up.repeat, Some(Repeat::Day));

        // Changing a timed task writes it canonically; the others keep their lines.
        let Line::Task(rent) = &mut f.lines[1] else {
            panic!("expected task")
        };
        let text = replace_due(&rent.text, timed(2026, 12, 1, 10, 0));
        rent.set_text(text);
        assert_eq!(rent.due, Some(timed(2026, 12, 1, 10, 0)));
        assert_eq!(
            write(&f),
            "- [ ] Stand-up due:2026-12-13T09:00 every:day\n\
             - [x] Rent due:2026-12-01T10:00 every:month\n\
             * [ ] Bins due:2026-12-15T18:30 every:week   \n\
             Notes between\n\
             - [ ] Plain\n"
        );
    }
}
