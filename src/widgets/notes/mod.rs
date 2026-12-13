//! Notes widget (SWDD-010, SYSARCH-012, ADR-007, ADR-008). Widget type `notes`.
//! The widget never writes note contents; only the user's editor does.

use std::path::Path;

use chrono::NaiveDateTime;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;

use crate::event::Key;
use crate::widget::{Ctx, ExternalCommand, ExternalResult, KeyHelp, KeyOutcome, MinSize, OptionsError, Widget};

pub const DEFAULT_DIR: &str = "notes";
pub const TRASH_DIR: &str = ".trash";
/// The preview reads at most this many bytes of a note.
pub const PREVIEW_LIMIT: usize = 256 * 1024;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Options {
    /// `dir`: notes folder; `None` = `<data dir>/notes`.
    pub dir: Option<String>,
    /// `stack_below`: widget width below which the preview goes under the list. Default 60.
    pub stack_below: u16,
}

/// Unknown keys and wrong value types are errors.
pub fn parse_options(table: &toml::Table) -> Result<Options, OptionsError> {
    todo!("SWDD-010")
}

pub fn construct(table: &toml::Table) -> Result<Box<dyn Widget>, OptionsError> {
    Ok(Box::new(NotesWidget::new(parse_options(table)?)))
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TitleError {
    Empty,
    InvalidChar(char),
    LeadingDot,
    /// A note with this title exists (compared case-insensitively, because macOS file
    /// systems usually are).
    Exists,
}

/// Checks a typed title and returns the file name. Trims surrounding whitespace; strips one
/// trailing `.md` (any case) before adding `.md`. `existing` are current titles (no `.md`).
/// Renaming a note to a different case of its own title is allowed by passing `existing`
/// without that note.
pub fn validate_title(title: &str, existing: &[String]) -> Result<String, TitleError> {
    todo!("SWDD-010")
}

/// `$VISUAL`, else `$EDITOR`, else `vi` (empty values count as unset), split into words with
/// shell rules, with `file` appended. `Err` if the value cannot be split (e.g. an open quote).
pub fn editor_command(visual: Option<&str>, editor: Option<&str>, file: &Path) -> Result<ExternalCommand, String> {
    todo!("SWDD-010")
}

/// Indexes of `titles` containing `query`, ignoring case. An empty query matches all.
pub fn filter(titles: &[String], query: &str) -> Vec<usize> {
    todo!("SWDD-010")
}

/// Name to use inside `.trash/` for a note being deleted: `name` if free, else
/// `<stem> <YYYY-MM-DD HHMMSS>.md` using `now`.
pub fn trash_name(name: &str, taken: impl Fn(&str) -> bool, now: NaiveDateTime) -> String {
    todo!("SWDD-010")
}

pub const KEY_HELP: &[KeyHelp] = &[
    KeyHelp {
        keys: "j/k ↓/↑",
        action: "Move selection",
    },
    KeyHelp {
        keys: "Ctrl-D/Ctrl-U",
        action: "Scroll preview",
    },
    KeyHelp {
        keys: "Enter/e",
        action: "Edit in $EDITOR",
    },
    KeyHelp {
        keys: "n",
        action: "New note",
    },
    KeyHelp {
        keys: "r",
        action: "Rename note",
    },
    KeyHelp {
        keys: "d",
        action: "Delete note (to .trash)",
    },
    KeyHelp {
        keys: "/",
        action: "Filter by title",
    },
];

pub struct NotesWidget {
    options: Options,
}

impl NotesWidget {
    pub fn new(options: Options) -> Self {
        Self { options }
    }
}

impl Widget for NotesWidget {
    fn title(&self) -> String {
        todo!("SWDD-010")
    }

    fn start(&mut self, ctx: &mut Ctx) {
        todo!("SWDD-010")
    }

    fn draw(&mut self, area: Rect, buf: &mut Buffer, focused: bool, ctx: &Ctx) {
        todo!("SWDD-010")
    }

    fn handle_key(&mut self, key: Key, ctx: &mut Ctx) -> KeyOutcome {
        todo!("SWDD-010")
    }

    fn capturing_input(&self) -> bool {
        todo!("SWDD-010")
    }

    fn tick(&mut self, ctx: &mut Ctx) {
        todo!("SWDD-010")
    }

    fn external_finished(&mut self, result: ExternalResult, ctx: &mut Ctx) {
        todo!("SWDD-010")
    }

    fn min_size(&self) -> MinSize {
        MinSize { width: 24, height: 4 }
    }

    fn key_help(&self) -> &'static [KeyHelp] {
        KEY_HELP
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDate;

    fn s(v: &[&str]) -> Vec<String> {
        v.iter().map(|x| x.to_string()).collect()
    }

    #[test]
    #[ignore = "SWDD-010: not implemented"]
    fn options() {
        let t: toml::Table = toml::from_str("").unwrap();
        assert_eq!(
            parse_options(&t),
            Ok(Options {
                dir: None,
                stack_below: 60
            })
        );
        let t: toml::Table = toml::from_str("dir = \"~/notes\"\nstack_below = 40").unwrap();
        assert_eq!(
            parse_options(&t),
            Ok(Options {
                dir: Some("~/notes".into()),
                stack_below: 40
            })
        );
        let t: toml::Table = toml::from_str("stack_below = -1").unwrap();
        assert_eq!(parse_options(&t).unwrap_err().key.as_deref(), Some("stack_below"));
    }

    #[test]
    #[ignore = "SWDD-010: not implemented"]
    fn titles() {
        let existing = s(&["Meeting notes"]);
        assert_eq!(validate_title("Plan", &existing), Ok("Plan.md".into()));
        assert_eq!(validate_title("  Plan  ", &existing), Ok("Plan.md".into()));
        assert_eq!(validate_title("Plan.MD", &existing), Ok("Plan.md".into()));
        assert_eq!(validate_title("", &existing), Err(TitleError::Empty));
        assert_eq!(validate_title("   ", &existing), Err(TitleError::Empty));
        assert_eq!(validate_title(".md", &existing), Err(TitleError::Empty));
        assert_eq!(validate_title("a/b", &existing), Err(TitleError::InvalidChar('/')));
        assert_eq!(validate_title("a\0b", &existing), Err(TitleError::InvalidChar('\0')));
        assert_eq!(validate_title(".hidden", &existing), Err(TitleError::LeadingDot));
        assert_eq!(validate_title("meeting NOTES", &existing), Err(TitleError::Exists));
    }

    #[test]
    #[ignore = "SWDD-010: not implemented"]
    fn editor_selection() {
        let f = Path::new("/n/a b.md");
        let cmd = |p: &str, a: &[&str]| ExternalCommand {
            program: p.into(),
            args: s(a),
        };
        assert_eq!(
            editor_command(Some("code --wait"), Some("vim"), f),
            Ok(cmd("code", &["--wait", "/n/a b.md"]))
        );
        assert_eq!(editor_command(None, Some("vim"), f), Ok(cmd("vim", &["/n/a b.md"])));
        assert_eq!(
            editor_command(Some(""), Some("nano"), f),
            Ok(cmd("nano", &["/n/a b.md"]))
        );
        assert_eq!(editor_command(None, None, f), Ok(cmd("vi", &["/n/a b.md"])));
        assert_eq!(
            editor_command(Some("'/opt/my editor/bin/ed'"), None, f),
            Ok(cmd("/opt/my editor/bin/ed", &["/n/a b.md"]))
        );
        assert!(editor_command(Some("'unterminated"), None, f).is_err());
    }

    #[test]
    #[ignore = "SWDD-010: not implemented"]
    fn filtering() {
        let t = s(&["Meeting notes", "Groceries", "meet-up"]);
        assert_eq!(filter(&t, "MEET"), vec![0, 2]);
        assert_eq!(filter(&t, ""), vec![0, 1, 2]);
        assert_eq!(filter(&t, "zzz"), Vec::<usize>::new());
    }

    #[test]
    #[ignore = "SWDD-010: not implemented"]
    fn trash_names() {
        let now = NaiveDate::from_ymd_opt(2026, 12, 13)
            .unwrap()
            .and_hms_opt(10, 15, 0)
            .unwrap();
        assert_eq!(trash_name("a.md", |_| false, now), "a.md");
        assert_eq!(trash_name("a.md", |n| n == "a.md", now), "a 2026-12-13 101500.md");
    }
}
