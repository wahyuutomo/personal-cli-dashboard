//! Notes widget (SWDD-010, SYSARCH-012, ADR-007, ADR-008). Widget type `notes`.
//! The widget never writes note contents; only the user's editor does.

use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use chrono::{DateTime, Local, NaiveDateTime};
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Paragraph, Widget as _, Wrap};

use crate::event::{Key, KeyCode};
use crate::storage::{self, FileStamp};
use crate::ui::{Confirm, ConfirmResult, InputResult, TextInput};
use crate::widget::{Action, Ctx, ExternalCommand, ExternalResult, KeyHelp, KeyOutcome, MinSize, OptionsError, Widget};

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
    let mut options = Options {
        dir: None,
        stack_below: 60,
    };
    for (key, value) in table {
        match key.as_str() {
            "dir" => match value {
                toml::Value::String(s) => options.dir = Some(s.clone()),
                _ => return Err(OptionsError::new("dir", "must be a string")),
            },
            "stack_below" => match value {
                toml::Value::Integer(i) => {
                    options.stack_below = u16::try_from(*i)
                        .map_err(|_| OptionsError::new("stack_below", "must be a whole number from 0 to 65535"))?;
                }
                _ => return Err(OptionsError::new("stack_below", "must be a whole number")),
            },
            other => return Err(OptionsError::new(other, "unknown option")),
        }
    }
    Ok(options)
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
    let mut title = title.trim();
    if title.len() >= 3
        && title.is_char_boundary(title.len() - 3)
        && title[title.len() - 3..].eq_ignore_ascii_case(".md")
    {
        title = &title[..title.len() - 3];
    }
    if title.is_empty() {
        return Err(TitleError::Empty);
    }
    if let Some(c) = title.chars().find(|&c| c == '/' || c == '\0') {
        return Err(TitleError::InvalidChar(c));
    }
    if title.starts_with('.') {
        return Err(TitleError::LeadingDot);
    }
    let lower = title.to_lowercase();
    if existing.iter().any(|e| e.to_lowercase() == lower) {
        return Err(TitleError::Exists);
    }
    Ok(format!("{title}.md"))
}

/// `$VISUAL`, else `$EDITOR`, else `vi` (empty values count as unset), split into words with
/// shell rules, with `file` appended. `Err` if the value cannot be split (e.g. an open quote).
pub fn editor_command(visual: Option<&str>, editor: Option<&str>, file: &Path) -> Result<ExternalCommand, String> {
    let chosen = [visual, editor]
        .into_iter()
        .flatten()
        .find(|v| !v.is_empty())
        .unwrap_or("vi");
    let mut words = shell_words::split(chosen).map_err(|e| format!("Cannot parse editor command: {e}"))?;
    if words.is_empty() {
        words.push("vi".into());
    }
    let program = words.remove(0);
    words.push(file.to_string_lossy().into_owned());
    Ok(ExternalCommand { program, args: words })
}

/// Indexes of `titles` containing `query`, ignoring case. An empty query matches all.
pub fn filter(titles: &[String], query: &str) -> Vec<usize> {
    let q = query.to_lowercase();
    titles
        .iter()
        .enumerate()
        .filter(|(_, t)| t.to_lowercase().contains(&q))
        .map(|(i, _)| i)
        .collect()
}

/// Name to use inside `.trash/` for a note being deleted: `name` if free, else
/// `<stem> <YYYY-MM-DD HHMMSS>.md` using `now`.
pub fn trash_name(name: &str, taken: impl Fn(&str) -> bool, now: NaiveDateTime) -> String {
    if !taken(name) {
        return name.to_string();
    }
    let stem = Path::new(name)
        .file_stem()
        .map_or_else(|| name.to_string(), |s| s.to_string_lossy().into_owned());
    format!("{stem} {}.md", now.format("%Y-%m-%d %H%M%S"))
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

#[derive(Debug, Clone)]
struct Entry {
    title: String,
    path: PathBuf,
    modified: SystemTime,
}

enum Mode {
    New(TextInput),
    Rename(TextInput),
    Filter(TextInput),
    Delete(Confirm),
}

#[derive(Default)]
struct Preview {
    path: Option<PathBuf>,
    lines: Vec<String>,
    error: Option<String>,
    stamp: Option<FileStamp>,
}

pub struct NotesWidget {
    options: Options,
    dir: PathBuf,
    entries: Vec<Entry>,
    listing: Vec<(String, FileStamp)>,
    selected: usize,
    filter: String,
    preview: Preview,
    preview_scroll: u16,
    /// Height of the preview as last drawn; scrolling moves by half of it.
    preview_height: u16,
    mode: Option<Mode>,
    pending_edit: Option<PathBuf>,
    message: Option<String>,
}

fn clean_line(line: &str) -> String {
    line.chars()
        .filter_map(|c| match c {
            '\t' => Some(' '),
            c if c.is_control() => None,
            c => Some(c),
        })
        .collect()
}

impl NotesWidget {
    pub fn new(options: Options) -> Self {
        Self {
            options,
            dir: PathBuf::new(),
            entries: Vec::new(),
            listing: Vec::new(),
            selected: 0,
            filter: String::new(),
            preview: Preview::default(),
            preview_scroll: 0,
            preview_height: 10,
            mode: None,
            pending_edit: None,
            message: None,
        }
    }

    /// Indexes into `entries` that pass the filter.
    fn visible(&self) -> Vec<usize> {
        let titles: Vec<String> = self.entries.iter().map(|e| e.title.clone()).collect();
        filter(&titles, &self.filter)
    }

    fn selected_entry(&self) -> Option<&Entry> {
        let v = self.visible();
        v.get(self.selected).map(|&i| &self.entries[i])
    }

    fn selected_path(&self) -> Option<PathBuf> {
        self.selected_entry().map(|e| e.path.clone())
    }

    fn select_path(&mut self, path: Option<&Path>) {
        let v = self.visible();
        if let Some(p) = path
            && let Some(pos) = v.iter().position(|&i| self.entries[i].path == p)
        {
            self.selected = pos;
            return;
        }
        self.selected = self.selected.min(v.len().saturating_sub(1));
    }

    /// Reads the folder. Returns the new entries and listing.
    fn read_folder(&self) -> (Vec<Entry>, Vec<(String, FileStamp)>) {
        let mut entries = Vec::new();
        let mut listing = Vec::new();
        let Ok(rd) = fs::read_dir(&self.dir) else {
            return (entries, listing);
        };
        for item in rd.flatten() {
            let name = item.file_name().to_string_lossy().into_owned();
            if name.starts_with('.') {
                continue;
            }
            let path = item.path();
            let is_md = path
                .extension()
                .is_some_and(|e| e.to_string_lossy().eq_ignore_ascii_case("md"));
            if !is_md {
                continue;
            }
            // `metadata` follows symlinks.
            let Ok(meta) = fs::metadata(&path) else { continue };
            if !meta.is_file() {
                continue;
            }
            let Ok(modified) = meta.modified() else { continue };
            let title = path
                .file_stem()
                .map_or_else(|| name.clone(), |s| s.to_string_lossy().into_owned());
            listing.push((
                name,
                FileStamp {
                    modified,
                    len: meta.len(),
                },
            ));
            entries.push(Entry { title, path, modified });
        }
        entries.sort_by(|a, b| b.modified.cmp(&a.modified).then_with(|| a.title.cmp(&b.title)));
        listing.sort_by(|a, b| a.0.cmp(&b.0));
        (entries, listing)
    }

    /// Rescans; returns whether the listing changed.
    fn scan(&mut self) -> bool {
        let keep = self.selected_path();
        let (entries, listing) = self.read_folder();
        if listing == self.listing {
            return false;
        }
        self.entries = entries;
        self.listing = listing;
        self.select_path(keep.as_deref());
        true
    }

    fn load_preview(&mut self, path: PathBuf) {
        let mut p = Preview {
            stamp: storage::stamp(&path).ok().flatten(),
            ..Preview::default()
        };
        let mut bytes = Vec::new();
        let read = fs::File::open(&path).and_then(|f| f.take(PREVIEW_LIMIT as u64).read_to_end(&mut bytes));
        match read {
            Err(e) => p.error = Some(format!("Cannot read note: {e}")),
            Ok(_) => {
                let text = match std::str::from_utf8(&bytes) {
                    Ok(t) => Some(t),
                    Err(e) if e.error_len().is_none() => std::str::from_utf8(&bytes[..e.valid_up_to()]).ok(),
                    Err(_) => None,
                };
                match text {
                    Some(t) => p.lines = t.lines().map(clean_line).collect(),
                    None => p.error = Some("Cannot preview: not a UTF-8 text file".into()),
                }
            }
        }
        p.path = Some(path);
        self.preview = p;
    }

    /// Makes the preview match the selected note; reloads if the file changed.
    fn sync_preview(&mut self, force: bool) {
        let Some(path) = self.selected_path() else {
            self.preview = Preview::default();
            self.preview_scroll = 0;
            return;
        };
        let same = self.preview.path.as_deref() == Some(path.as_path());
        if same && !force && self.preview.stamp == storage::stamp(&path).ok().flatten() {
            return;
        }
        if !same {
            self.preview_scroll = 0;
        }
        self.load_preview(path);
    }

    fn move_selection(&mut self, delta: isize) {
        let n = self.visible().len();
        if n == 0 {
            return;
        }
        self.selected = self.selected.saturating_add_signed(delta).min(n - 1);
        self.sync_preview(false);
    }

    fn scroll_preview(&mut self, down: bool) {
        let step = (self.preview_height / 2).max(1);
        let max = u16::try_from(self.preview.lines.len().saturating_sub(1)).unwrap_or(u16::MAX);
        self.preview_scroll = if down {
            self.preview_scroll.saturating_add(step).min(max)
        } else {
            self.preview_scroll.saturating_sub(step)
        };
    }

    fn start_edit(&mut self, path: PathBuf) -> KeyOutcome {
        let visual = std::env::var("VISUAL").ok();
        let editor = std::env::var("EDITOR").ok();
        match editor_command(visual.as_deref(), editor.as_deref(), &path) {
            Ok(cmd) => {
                self.pending_edit = Some(path);
                KeyOutcome::Action(Action::RunExternal(cmd))
            }
            Err(e) => {
                self.message = Some(e);
                KeyOutcome::Used
            }
        }
    }

    fn titles_except(&self, except: Option<&Path>) -> Vec<String> {
        self.entries
            .iter()
            .filter(|e| Some(e.path.as_path()) != except)
            .map(|e| e.title.clone())
            .collect()
    }

    fn title_error(e: &TitleError) -> &'static str {
        match e {
            TitleError::Empty => "Title is empty",
            TitleError::InvalidChar(_) => "Titles cannot contain '/'",
            TitleError::LeadingDot => "Titles cannot start with '.'",
            TitleError::Exists => "A note with this title exists",
        }
    }

    fn submit_new(&mut self, text: &str, mut input: TextInput) -> KeyOutcome {
        let name = match validate_title(text, &self.titles_except(None)) {
            Ok(n) => n,
            Err(e) => {
                input.set_error(Self::title_error(&e));
                self.mode = Some(Mode::New(input));
                return KeyOutcome::Used;
            }
        };
        let path = self.dir.join(name);
        let created = fs::OpenOptions::new().write(true).create_new(true).open(&path);
        if let Err(e) = created {
            let msg = if e.kind() == std::io::ErrorKind::AlreadyExists {
                Self::title_error(&TitleError::Exists).to_string()
            } else {
                format!("Could not create note: {e}")
            };
            input.set_error(msg);
            self.mode = Some(Mode::New(input));
            return KeyOutcome::Used;
        }
        self.scan();
        self.show_path(&path);
        self.sync_preview(true);
        self.start_edit(path)
    }

    /// Selects `path`, clearing the filter if it hides the note.
    fn show_path(&mut self, path: &Path) {
        let hidden = !self.visible().iter().any(|&i| self.entries[i].path == path);
        if hidden {
            self.filter.clear();
        }
        self.select_path(Some(path));
    }

    fn submit_rename(&mut self, text: &str, mut input: TextInput) {
        let Some(old) = self.selected_path() else { return };
        let name = match validate_title(text, &self.titles_except(Some(&old))) {
            Ok(n) => n,
            Err(e) => {
                input.set_error(Self::title_error(&e));
                self.mode = Some(Mode::Rename(input));
                return;
            }
        };
        let new = self.dir.join(name);
        if new != old && new.exists() {
            let same_file = matches!((fs::canonicalize(&new), fs::canonicalize(&old)), (Ok(a), Ok(b)) if a == b);
            if !same_file {
                input.set_error(Self::title_error(&TitleError::Exists));
                self.mode = Some(Mode::Rename(input));
                return;
            }
        }
        if let Err(e) = fs::rename(&old, &new) {
            self.message = Some(format!("Could not rename: {e}"));
        }
        self.scan();
        self.select_path(Some(&new));
        self.sync_preview(true);
    }

    fn delete_selected(&mut self, now: NaiveDateTime) {
        let Some(path) = self.selected_path() else { return };
        let trash = self.dir.join(TRASH_DIR);
        let result = fs::create_dir_all(&trash).and_then(|()| {
            let name = path
                .file_name()
                .map_or_else(String::new, |n| n.to_string_lossy().into_owned());
            let name = trash_name(&name, |n| trash.join(n).exists(), now);
            fs::rename(&path, trash.join(name))
        });
        if let Err(e) = result {
            self.message = Some(format!("Could not delete: {e}"));
        }
        self.scan();
        self.select_path(None);
        self.sync_preview(false);
    }

    fn handle_mode_key(&mut self, mode: Mode, key: Key, ctx: &mut Ctx) -> KeyOutcome {
        match mode {
            Mode::New(mut input) => match input.handle_key(key) {
                InputResult::Pending => self.mode = Some(Mode::New(input)),
                InputResult::Cancelled => {}
                InputResult::Submitted(text) => return self.submit_new(&text, input),
            },
            Mode::Rename(mut input) => match input.handle_key(key) {
                InputResult::Pending => self.mode = Some(Mode::Rename(input)),
                InputResult::Cancelled => {}
                InputResult::Submitted(text) => self.submit_rename(&text, input),
            },
            Mode::Filter(mut input) => {
                if key.code == KeyCode::Esc {
                    self.filter.clear();
                    self.select_path(None);
                } else if key.code == KeyCode::Enter {
                    // Enter on an empty input just closes it (the input itself would refuse).
                } else {
                    input.handle_key(key);
                    let keep = self.selected_path();
                    self.filter = input.value().to_string();
                    self.select_path(keep.as_deref());
                    self.mode = Some(Mode::Filter(input));
                }
                self.sync_preview(false);
            }
            Mode::Delete(confirm) => match confirm.handle_key(key) {
                ConfirmResult::Pending => self.mode = Some(Mode::Delete(confirm)),
                ConfirmResult::No => {}
                ConfirmResult::Yes => self.delete_selected(ctx.now()),
            },
        }
        KeyOutcome::Used
    }
}

fn format_date(t: SystemTime) -> String {
    DateTime::<Local>::from(t).format("%Y-%m-%d").to_string()
}

fn truncate(s: &str, width: usize) -> String {
    use unicode_width::UnicodeWidthChar;
    let total: usize = s.chars().map(|c| c.width().unwrap_or(0)).sum();
    if total <= width {
        return s.to_string();
    }
    if width == 0 {
        return String::new();
    }
    let mut out = String::new();
    let mut used = 0;
    for c in s.chars() {
        let w = c.width().unwrap_or(0);
        if used + w > width - 1 {
            break;
        }
        used += w;
        out.push(c);
    }
    out.push('…');
    out
}

impl Widget for NotesWidget {
    fn title(&self) -> String {
        let total = self.entries.len();
        if self.filter.is_empty() {
            format!("Notes ({total})")
        } else {
            format!("Notes ({}/{total})", self.visible().len())
        }
    }

    fn start(&mut self, ctx: &mut Ctx) {
        self.dir = ctx.storage().resolve(self.options.dir.as_deref(), DEFAULT_DIR);
        if self.options.dir.is_none() {
            if let Err(e) = fs::create_dir_all(&self.dir) {
                self.message = Some(format!("Could not create {}: {e}", self.dir.display()));
            }
        } else if !self.dir.is_dir() {
            self.message = Some(format!("Folder not found: {}", self.dir.display()));
        }
        self.scan();
        self.sync_preview(true);
    }

    fn draw(&mut self, area: Rect, buf: &mut Buffer, focused: bool, _ctx: &Ctx) {
        if area.width == 0 || area.height == 0 {
            return;
        }
        // Bottom area: input, confirmation or message.
        let bottom_h: u16 = match &self.mode {
            Some(Mode::New(_) | Mode::Rename(_) | Mode::Filter(_)) => {
                if area.height >= 6 {
                    2
                } else {
                    1
                }
            }
            Some(Mode::Delete(_)) => 1,
            None => u16::from(self.message.is_some()),
        };
        let bottom_h = bottom_h.min(area.height.saturating_sub(1));
        let body = Rect::new(area.x, area.y, area.width, area.height - bottom_h);
        let bottom = Rect::new(area.x, area.y + body.height, area.width, bottom_h);
        match &self.mode {
            Some(Mode::New(i)) => i.render("New note: ", bottom, buf),
            Some(Mode::Rename(i)) => i.render("Rename: ", bottom, buf),
            Some(Mode::Filter(i)) => i.render("/", bottom, buf),
            Some(Mode::Delete(c)) => c.render(bottom, buf),
            None => {
                if let Some(m) = &self.message
                    && bottom_h > 0
                {
                    buf.set_stringn(
                        bottom.x,
                        bottom.y,
                        m,
                        usize::from(bottom.width),
                        Style::default().fg(Color::Yellow),
                    );
                }
            }
        }

        let sep_style = Style::default().fg(Color::DarkGray);
        let (list, preview) = if body.width < self.options.stack_below {
            let list_h = (body.height * 40 / 100).max(3).min(body.height);
            let sep_y = body.y + list_h;
            if sep_y < body.bottom() {
                for x in body.x..body.right() {
                    buf[(x, sep_y)].set_symbol("─").set_style(sep_style);
                }
            }
            let rest = body.height.saturating_sub(list_h + 1);
            (
                Rect::new(body.x, body.y, body.width, list_h),
                Rect::new(body.x, sep_y + 1, body.width, rest),
            )
        } else {
            let list_w = (body.width * 40 / 100).max(20).min(body.width);
            let sep_x = body.x + list_w;
            if sep_x < body.right() {
                for y in body.y..body.bottom() {
                    buf[(sep_x, y)].set_symbol("│").set_style(sep_style);
                }
            }
            let rest = body.width.saturating_sub(list_w + 1);
            (
                Rect::new(body.x, body.y, list_w, body.height),
                Rect::new(sep_x + 1, body.y, rest, body.height),
            )
        };

        self.draw_list(list, buf, focused);
        self.draw_preview(preview, buf);
    }

    fn handle_key(&mut self, key: Key, ctx: &mut Ctx) -> KeyOutcome {
        self.message = None;
        if let Some(mode) = self.mode.take() {
            return self.handle_mode_key(mode, key, ctx);
        }
        if key.mods.ctrl {
            return match key.code {
                KeyCode::Char('d') => {
                    self.scroll_preview(true);
                    KeyOutcome::Used
                }
                KeyCode::Char('u') => {
                    self.scroll_preview(false);
                    KeyOutcome::Used
                }
                _ => KeyOutcome::NotUsed,
            };
        }
        if key.mods.alt {
            return KeyOutcome::NotUsed;
        }
        match key.code {
            KeyCode::Char('j') | KeyCode::Down => self.move_selection(1),
            KeyCode::Char('k') | KeyCode::Up => self.move_selection(-1),
            KeyCode::Enter | KeyCode::Char('e') => {
                return match self.selected_path() {
                    Some(p) => self.start_edit(p),
                    None => KeyOutcome::Used,
                };
            }
            KeyCode::Char('n') => self.mode = Some(Mode::New(TextInput::new())),
            KeyCode::Char('r') => {
                if let Some(e) = self.selected_entry() {
                    self.mode = Some(Mode::Rename(TextInput::with_value(e.title.clone())));
                }
            }
            KeyCode::Char('d') => {
                if let Some(e) = self.selected_entry() {
                    self.mode = Some(Mode::Delete(Confirm::new(format!("Delete \"{}\"?", e.title))));
                }
            }
            KeyCode::Char('/') => self.mode = Some(Mode::Filter(TextInput::with_value(self.filter.clone()))),
            KeyCode::Esc if !self.filter.is_empty() => {
                self.filter.clear();
                self.select_path(None);
                self.sync_preview(false);
            }
            _ => return KeyOutcome::NotUsed,
        }
        KeyOutcome::Used
    }

    fn capturing_input(&self) -> bool {
        self.mode.is_some()
    }

    fn tick(&mut self, _ctx: &mut Ctx) {
        self.scan();
        self.sync_preview(false);
    }

    fn external_finished(&mut self, result: ExternalResult, _ctx: &mut Ctx) {
        self.scan();
        if let Some(p) = self.pending_edit.take() {
            self.show_path(&p);
        }
        self.sync_preview(true);
        match result {
            ExternalResult::FailedToStart(e) => self.message = Some(format!("Could not start editor: {e}")),
            ExternalResult::Exited { success: false, code } => {
                self.message = Some(match code {
                    Some(c) => format!("Editor exited with code {c}"),
                    None => "Editor was terminated by a signal".into(),
                });
            }
            ExternalResult::Exited { .. } => {}
        }
    }

    fn min_size(&self) -> MinSize {
        MinSize { width: 24, height: 4 }
    }

    fn key_help(&self) -> &'static [KeyHelp] {
        KEY_HELP
    }
}

impl NotesWidget {
    fn draw_list(&self, area: Rect, buf: &mut Buffer, focused: bool) {
        if area.width == 0 || area.height == 0 {
            return;
        }
        let vis = self.visible();
        if vis.is_empty() {
            let msg = if self.entries.is_empty() {
                "No notes. Press 'n' to create one."
            } else {
                "No notes match the filter."
            };
            buf.set_stringn(area.x, area.y, msg, usize::from(area.width), Style::default());
            return;
        }
        let h = usize::from(area.height);
        let top = (self.selected + 1).saturating_sub(h);
        let width = usize::from(area.width);
        for (row, &idx) in vis.iter().enumerate().skip(top).take(h) {
            let e = &self.entries[idx];
            let y = area.y + u16::try_from(row - top).unwrap_or(0);
            let is_sel = row == self.selected;
            let style = if is_sel && focused {
                Style::default().add_modifier(Modifier::REVERSED)
            } else if is_sel {
                Style::default().add_modifier(Modifier::BOLD)
            } else {
                Style::default()
            };
            let date = format_date(e.modified);
            let date_w = date.chars().count();
            let show_date = width >= date_w + 1 + 8;
            let title_w = if show_date { width - date_w - 1 } else { width };
            let title = truncate(&e.title, title_w);
            // Fill the row so the reversed bar spans the width.
            buf.set_stringn(area.x, y, " ".repeat(width), width, style);
            buf.set_stringn(area.x, y, &title, width, style);
            if show_date {
                let x = area.x + u16::try_from(width - date_w).unwrap_or(0);
                buf.set_stringn(x, y, &date, date_w, style);
            }
        }
    }

    fn draw_preview(&mut self, area: Rect, buf: &mut Buffer) {
        if area.width == 0 || area.height == 0 {
            return;
        }
        self.preview_height = area.height;
        if let Some(err) = &self.preview.error {
            buf.set_stringn(
                area.x,
                area.y,
                err,
                usize::from(area.width),
                Style::default().fg(Color::Red),
            );
            return;
        }
        let lines: Vec<Line> = self
            .preview
            .lines
            .iter()
            .map(|l| {
                if l.starts_with("# ") {
                    Line::from(Span::styled(l.clone(), Style::default().add_modifier(Modifier::BOLD)))
                } else {
                    Line::from(l.clone())
                }
            })
            .collect();
        Paragraph::new(lines)
            .wrap(Wrap { trim: false })
            .scroll((self.preview_scroll, 0))
            .render(area, buf);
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
    fn filtering() {
        let t = s(&["Meeting notes", "Groceries", "meet-up"]);
        assert_eq!(filter(&t, "MEET"), vec![0, 2]);
        assert_eq!(filter(&t, ""), vec![0, 1, 2]);
        assert_eq!(filter(&t, "zzz"), Vec::<usize>::new());
    }

    #[test]
    fn trash_names() {
        let now = NaiveDate::from_ymd_opt(2026, 12, 13)
            .unwrap()
            .and_hms_opt(10, 15, 0)
            .unwrap();
        assert_eq!(trash_name("a.md", |_| false, now), "a.md");
        assert_eq!(trash_name("a.md", |n| n == "a.md", now), "a 2026-12-13 101500.md");
    }

    // ---- widget tests with a temp folder ----

    use crate::data::SharedData;
    use crate::paths::Env;
    use crate::storage::Storage;
    use crate::widget::InstanceId;
    use std::time::Duration;

    struct Fixture {
        tmp: tempfile::TempDir,
        storage: Storage,
        data: SharedData,
        now: NaiveDateTime,
    }

    impl Fixture {
        fn new() -> Self {
            let tmp = tempfile::tempdir().unwrap();
            let env = Env {
                home: tmp.path().to_path_buf(),
                xdg_config_home: None,
                xdg_data_home: None,
            };
            let storage = Storage::new(tmp.path().to_path_buf(), env);
            let now = NaiveDate::from_ymd_opt(2026, 12, 13)
                .unwrap()
                .and_hms_opt(10, 15, 0)
                .unwrap();
            Self {
                tmp,
                storage,
                data: SharedData::new(),
                now,
            }
        }

        fn ctx(&mut self) -> Ctx<'_> {
            Ctx::new(InstanceId(0), self.now, &mut self.data, &self.storage)
        }

        fn dir(&self) -> PathBuf {
            self.tmp.path().join("notes")
        }

        fn write(&self, name: &str, body: &[u8], age_secs: u64) {
            let path = self.dir().join(name);
            fs::write(&path, body).unwrap();
            let f = fs::File::options().write(true).open(&path).unwrap();
            f.set_modified(SystemTime::now() - Duration::from_secs(age_secs))
                .unwrap();
        }

        fn widget(&mut self) -> NotesWidget {
            fs::create_dir_all(self.dir()).unwrap();
            NotesWidget::new(Options {
                dir: None,
                stack_below: 60,
            })
        }
    }

    fn note_titles(w: &NotesWidget) -> Vec<String> {
        w.entries.iter().map(|e| e.title.clone()).collect()
    }

    fn type_str(w: &mut NotesWidget, ctx: &mut Ctx, text: &str) {
        for c in text.chars() {
            w.handle_key(Key::char(c), ctx);
        }
    }

    fn screen(w: &mut NotesWidget, ctx: &Ctx, width: u16, height: u16) -> String {
        let area = Rect::new(0, 0, width, height);
        let mut buf = Buffer::empty(area);
        w.draw(area, &mut buf, true, ctx);
        (0..height)
            .map(|y| (0..width).map(|x| buf[(x, y)].symbol().to_string()).collect::<String>())
            .collect::<Vec<_>>()
            .join("\n")
    }

    #[test]
    fn scan_order_and_filtering_of_files() {
        let mut f = Fixture::new();
        let mut w = f.widget();
        f.write("old.md", b"x", 300);
        f.write("new.md", b"x", 10);
        f.write("Upper.MD", b"x", 100);
        f.write(".hidden.md", b"x", 1);
        f.write("plain.txt", b"x", 1);
        fs::create_dir(f.dir().join("sub.md")).unwrap();
        fs::create_dir(f.dir().join("sub")).unwrap();
        fs::write(f.dir().join("sub").join("in.md"), "x").unwrap();
        w.start(&mut f.ctx());
        assert_eq!(note_titles(&w), ["new", "Upper", "old"]);
        assert_eq!(w.title(), "Notes (3)");
    }

    #[test]
    fn missing_default_dir_is_created_but_given_dir_is_not() {
        let mut f = Fixture::new();
        let mut w = NotesWidget::new(Options {
            dir: None,
            stack_below: 60,
        });
        w.start(&mut f.ctx());
        assert!(f.dir().is_dir());

        let mut w = NotesWidget::new(Options {
            dir: Some("nope".into()),
            stack_below: 60,
        });
        w.start(&mut f.ctx());
        assert!(!f.tmp.path().join("nope").exists());
        assert!(w.message.as_deref().unwrap().starts_with("Folder not found: "));
    }

    #[test]
    fn new_note_creates_file_and_runs_editor() {
        let mut f = Fixture::new();
        let mut w = f.widget();
        w.start(&mut f.ctx());
        assert!(!w.capturing_input());
        assert_eq!(w.handle_key(Key::char('n'), &mut f.ctx()), KeyOutcome::Used);
        assert!(w.capturing_input());
        let mut ctx = f.ctx();
        type_str(&mut w, &mut ctx, "Plan");
        let out = w.handle_key(Key::new(KeyCode::Enter), &mut ctx);
        let path = f.dir().join("Plan.md");
        match out {
            KeyOutcome::Action(Action::RunExternal(cmd)) => {
                assert_eq!(cmd.args.last().unwrap(), &path.to_string_lossy());
            }
            other => panic!("unexpected {other:?}"),
        }
        assert!(path.is_file());
        assert!(!w.capturing_input());
        assert_eq!(w.pending_edit.as_deref(), Some(path.as_path()));
        w.external_finished(
            ExternalResult::Exited {
                success: true,
                code: Some(0),
            },
            &mut f.ctx(),
        );
        assert!(w.pending_edit.is_none());
        assert_eq!(note_titles(&w), ["Plan"]);
    }

    #[test]
    fn new_note_rejects_bad_titles() {
        let mut f = Fixture::new();
        let mut w = f.widget();
        f.write("Plan.md", b"x", 5);
        w.start(&mut f.ctx());
        let mut ctx = f.ctx();
        w.handle_key(Key::char('n'), &mut ctx);
        type_str(&mut w, &mut ctx, "plan");
        assert_eq!(w.handle_key(Key::new(KeyCode::Enter), &mut ctx), KeyOutcome::Used);
        assert!(w.capturing_input());
        match &w.mode {
            Some(Mode::New(i)) => assert_eq!(i.error(), Some("A note with this title exists")),
            _ => panic!("input should stay open"),
        }
    }

    #[test]
    fn rename_note() {
        let mut f = Fixture::new();
        let mut w = f.widget();
        f.write("a.md", b"x", 5);
        f.write("b.md", b"x", 50);
        w.start(&mut f.ctx());
        let mut ctx = f.ctx();
        w.handle_key(Key::char('r'), &mut ctx);
        for _ in 0..1 {
            w.handle_key(Key::new(KeyCode::Backspace), &mut ctx);
        }
        type_str(&mut w, &mut ctx, "b");
        // Clashes with b.md.
        w.handle_key(Key::new(KeyCode::Enter), &mut ctx);
        assert!(w.capturing_input());
        w.handle_key(Key::new(KeyCode::Backspace), &mut ctx);
        type_str(&mut w, &mut ctx, "A2");
        w.handle_key(Key::new(KeyCode::Enter), &mut ctx);
        assert!(!w.capturing_input());
        assert!(f.dir().join("A2.md").is_file());
        assert!(!f.dir().join("a.md").exists());
        assert_eq!(w.selected_entry().unwrap().title, "A2");
    }

    #[test]
    fn delete_moves_note_to_trash() {
        let mut f = Fixture::new();
        let mut w = f.widget();
        f.write("a.md", b"x", 5);
        w.start(&mut f.ctx());
        let mut ctx = f.ctx();
        w.handle_key(Key::char('d'), &mut ctx);
        assert!(w.capturing_input());
        w.handle_key(Key::char('y'), &mut ctx);
        assert!(!f.dir().join("a.md").exists());
        assert!(f.dir().join(TRASH_DIR).join("a.md").is_file());
        assert!(w.entries.is_empty());

        // A second note with the same name gets a timestamped trash name.
        f.write("a.md", b"y", 5);
        let mut ctx = f.ctx();
        w.tick(&mut ctx);
        w.handle_key(Key::char('d'), &mut ctx);
        w.handle_key(Key::char('y'), &mut ctx);
        assert!(f.dir().join(TRASH_DIR).join("a 2026-12-13 101500.md").is_file());
    }

    #[test]
    fn outside_file_appears_on_tick() {
        let mut f = Fixture::new();
        let mut w = f.widget();
        w.start(&mut f.ctx());
        assert!(w.entries.is_empty());
        assert!(screen(&mut w, &f.ctx(), 40, 6).contains("No notes. Press 'n' to create one."));
        f.write("fresh.md", b"hello", 1);
        w.tick(&mut f.ctx());
        assert_eq!(note_titles(&w), ["fresh"]);
    }

    #[test]
    fn preview_shows_text_and_reloads_on_change() {
        let mut f = Fixture::new();
        let mut w = f.widget();
        f.write("a.md", b"# Head\nbody", 5);
        w.start(&mut f.ctx());
        let s = screen(&mut w, &f.ctx(), 80, 6);
        assert!(s.contains("# Head") && s.contains("body"), "{s}");
        fs::write(f.dir().join("a.md"), "changed text here").unwrap();
        w.tick(&mut f.ctx());
        assert_eq!(w.preview.lines, ["changed text here"]);
    }

    #[test]
    fn preview_of_invalid_utf8() {
        let mut f = Fixture::new();
        let mut w = f.widget();
        f.write("bin.md", &[0xff, 0xfe, b'a'], 5);
        w.start(&mut f.ctx());
        assert_eq!(
            w.preview.error.as_deref(),
            Some("Cannot preview: not a UTF-8 text file")
        );
    }

    #[test]
    fn preview_of_large_file_is_cut_inside_a_character() {
        let mut f = Fixture::new();
        let mut w = f.widget();
        // 'é' is two bytes; the limit is even, so a leading 'a' makes the cut fall inside one.
        let mut body = b"a".to_vec();
        body.extend("é".repeat(PREVIEW_LIMIT).as_bytes());
        f.write("big.md", &body, 5);
        w.start(&mut f.ctx());
        assert!(w.preview.error.is_none());
        let total: usize = w.preview.lines.iter().map(|l| l.len()).sum();
        assert_eq!(total, PREVIEW_LIMIT - 1);
    }

    #[test]
    fn filter_keys() {
        let mut f = Fixture::new();
        let mut w = f.widget();
        f.write("apple.md", b"x", 5);
        f.write("banana.md", b"x", 50);
        w.start(&mut f.ctx());
        let mut ctx = f.ctx();
        w.handle_key(Key::char('/'), &mut ctx);
        type_str(&mut w, &mut ctx, "ban");
        assert_eq!(w.title(), "Notes (1/2)");
        w.handle_key(Key::new(KeyCode::Enter), &mut ctx);
        assert!(!w.capturing_input());
        assert_eq!(w.title(), "Notes (1/2)");
        assert_eq!(w.handle_key(Key::new(KeyCode::Esc), &mut ctx), KeyOutcome::Used);
        assert_eq!(w.title(), "Notes (2)");
        assert_eq!(w.handle_key(Key::new(KeyCode::Esc), &mut ctx), KeyOutcome::NotUsed);
        // Esc inside the input clears the filter too.
        w.handle_key(Key::char('/'), &mut ctx);
        type_str(&mut w, &mut ctx, "app");
        w.handle_key(Key::new(KeyCode::Esc), &mut ctx);
        assert_eq!(w.title(), "Notes (2)");
        assert!(!w.capturing_input());
    }

    #[test]
    fn external_finished_messages() {
        let mut f = Fixture::new();
        let mut w = f.widget();
        w.start(&mut f.ctx());
        w.external_finished(ExternalResult::FailedToStart("no such file".into()), &mut f.ctx());
        assert_eq!(w.message.as_deref(), Some("Could not start editor: no such file"));
        w.handle_key(Key::char('x'), &mut f.ctx());
        assert!(w.message.is_none());
        w.external_finished(
            ExternalResult::Exited {
                success: false,
                code: Some(3),
            },
            &mut f.ctx(),
        );
        assert_eq!(w.message.as_deref(), Some("Editor exited with code 3"));
    }

    #[test]
    fn selection_and_unknown_keys() {
        let mut f = Fixture::new();
        let mut w = f.widget();
        f.write("a.md", b"x", 5);
        f.write("b.md", b"x", 50);
        w.start(&mut f.ctx());
        let mut ctx = f.ctx();
        w.handle_key(Key::char('j'), &mut ctx);
        assert_eq!(w.selected_entry().unwrap().title, "b");
        w.handle_key(Key::new(KeyCode::Down), &mut ctx);
        assert_eq!(w.selected_entry().unwrap().title, "b");
        w.handle_key(Key::char('k'), &mut ctx);
        assert_eq!(w.selected_entry().unwrap().title, "a");
        assert_eq!(w.handle_key(Key::char('q'), &mut ctx), KeyOutcome::NotUsed);
    }

    #[test]
    fn stacked_layout_below_threshold() {
        let mut f = Fixture::new();
        let mut w = f.widget();
        f.write("a.md", b"preview body", 5);
        w.start(&mut f.ctx());
        let s = screen(&mut w, &f.ctx(), 40, 10);
        assert!(s.contains('─') && !s.contains('│'), "{s}");
        let s = screen(&mut w, &f.ctx(), 80, 10);
        assert!(s.contains('│'), "{s}");
    }
}
