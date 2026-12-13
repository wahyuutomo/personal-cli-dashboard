//! Todos widget (SWDD-008, SYSARCH-010). Widget type `todos`.

pub mod model;
pub mod schedule;

use std::path::PathBuf;

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};
use unicode_width::UnicodeWidthChar;

use crate::data::DatedItem;
use crate::event::{Key, KeyCode};
use crate::storage::{self, FileStamp};
use crate::ui::{Confirm, ConfirmResult, InputResult, TextInput};
use crate::widget::{Ctx, KeyHelp, KeyOutcome, MinSize, OptionsError, Widget};
use model::{Line, Task, TodoFile};

pub const DEFAULT_FILE: &str = "todos.md";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Options {
    /// `file`: path to the todos file; `None` = `<data dir>/todos.md`.
    pub file: Option<String>,
    /// `show_completed`: initial state of the `h` toggle. Default `true`.
    pub show_completed: bool,
}

/// Unknown keys and wrong value types are errors.
pub fn parse_options(table: &toml::Table) -> Result<Options, OptionsError> {
    let mut options = Options {
        file: None,
        show_completed: true,
    };
    for (key, value) in table {
        match key.as_str() {
            "file" => match value.as_str() {
                Some(v) => options.file = Some(v.to_string()),
                None => return Err(OptionsError::new("file", "must be a string")),
            },
            "show_completed" => match value.as_bool() {
                Some(v) => options.show_completed = v,
                None => return Err(OptionsError::new("show_completed", "must be true or false")),
            },
            other => return Err(OptionsError::new(other, "unknown option")),
        }
    }
    Ok(options)
}

pub fn construct(table: &toml::Table) -> Result<Box<dyn Widget>, OptionsError> {
    Ok(Box::new(TodosWidget::new(parse_options(table)?)))
}

pub const KEY_HELP: &[KeyHelp] = &[
    KeyHelp {
        keys: "j/k ↓/↑",
        action: "Move selection",
    },
    KeyHelp {
        keys: "g/G",
        action: "First / last",
    },
    KeyHelp {
        keys: "a",
        action: "Add todo (due:YYYY-MM-DD, due:today, due:tomorrow)",
    },
    KeyHelp {
        keys: "e/Enter",
        action: "Edit todo",
    },
    KeyHelp {
        keys: "Space/x",
        action: "Toggle done",
    },
    KeyHelp {
        keys: "d",
        action: "Delete todo",
    },
    KeyHelp {
        keys: "J/K",
        action: "Move todo down / up",
    },
    KeyHelp {
        keys: "h",
        action: "Show / hide done todos",
    },
];

enum Mode {
    Add(TextInput),
    Edit { line: usize, input: TextInput },
    Delete { line: usize, confirm: Confirm },
}

pub struct TodosWidget {
    options: Options,
    path: PathBuf,
    file: Option<TodoFile>,
    error: Option<String>,
    last: Option<FileStamp>,
    show_completed: bool,
    selected: usize,
    scroll: usize,
    mode: Option<Mode>,
}

fn cut(s: &str, max: usize) -> String {
    let width: usize = s.chars().map(|c| c.width().unwrap_or(0)).sum();
    if width <= max {
        return s.to_string();
    }
    if max == 0 {
        return String::new();
    }
    let mut out = String::new();
    let mut w = 0;
    for c in s.chars() {
        let cw = c.width().unwrap_or(0);
        if w + cw > max - 1 {
            break;
        }
        w += cw;
        out.push(c);
    }
    out.push('…');
    out
}

/// The text without its `due:` tokens.
fn strip_due(text: &str) -> String {
    text.split_whitespace()
        .filter(|t| !t.starts_with("due:"))
        .collect::<Vec<_>>()
        .join(" ")
}

impl TodosWidget {
    pub fn new(options: Options) -> Self {
        Self {
            show_completed: options.show_completed,
            options,
            path: PathBuf::new(),
            file: None,
            error: None,
            last: None,
            selected: 0,
            scroll: 0,
            mode: None,
        }
    }

    /// Line indices of the visible tasks, in file order.
    fn visible(&self) -> Vec<usize> {
        let Some(file) = &self.file else { return Vec::new() };
        file.lines
            .iter()
            .enumerate()
            .filter_map(|(i, l)| match l {
                Line::Task(t) if self.show_completed || !t.done => Some(i),
                _ => None,
            })
            .collect()
    }

    fn task(&self, line: usize) -> Option<&Task> {
        match self.file.as_ref()?.lines.get(line)? {
            Line::Task(t) => Some(t),
            Line::Other(_) => None,
        }
    }

    fn task_mut(&mut self, line: usize) -> Option<&mut Task> {
        match self.file.as_mut()?.lines.get_mut(line)? {
            Line::Task(t) => Some(t),
            Line::Other(_) => None,
        }
    }

    fn selected_line(&self) -> Option<usize> {
        self.visible().get(self.selected).copied()
    }

    fn clamp_selected(&mut self) {
        let n = self.visible().len();
        self.selected = self.selected.min(n.saturating_sub(1));
    }

    fn select_line(&mut self, line: usize) {
        if let Some(pos) = self.visible().iter().position(|&l| l == line) {
            self.selected = pos;
        }
        self.clamp_selected();
    }

    fn load(&mut self) {
        self.last = storage::stamp(&self.path).ok().flatten();
        self.error = None;
        match std::fs::read(&self.path) {
            Ok(bytes) => match String::from_utf8(bytes) {
                Ok(text) => self.file = Some(model::parse(&text)),
                Err(_) => {
                    self.file = None;
                    self.error = Some("File is not valid UTF-8".into());
                }
            },
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => self.file = Some(model::parse("")),
            Err(e) => {
                self.file = None;
                self.error = Some(format!("Cannot read file: {e}"));
            }
        }
    }

    fn publish(&self, ctx: &mut Ctx) {
        let mut items = Vec::new();
        if let Some(file) = &self.file {
            for line in &file.lines {
                if let Line::Task(t) = line
                    && let Some(date) = t.due.map(|d| d.date)
                {
                    items.push(DatedItem {
                        date,
                        text: strip_due(&t.text),
                        done: t.done,
                        source: ctx.instance(),
                    });
                }
            }
        }
        ctx.publish_dated(items);
    }

    /// Saves the file, then publishes. A failed save keeps the change in memory.
    fn changed(&mut self, ctx: &mut Ctx) {
        if let Some(file) = &self.file {
            match storage::safe_write(&self.path, model::write(file).as_bytes()) {
                Ok(stamp) => {
                    self.last = Some(stamp);
                    self.error = None;
                }
                Err(e) => self.error = Some(format!("Cannot save: {e}")),
            }
        }
        self.publish(ctx);
    }

    fn handle_mode_key(&mut self, key: Key, ctx: &mut Ctx) {
        let Some(mode) = self.mode.take() else { return };
        match mode {
            Mode::Add(mut input) => match input.handle_key(key) {
                InputResult::Pending => self.mode = Some(Mode::Add(input)),
                InputResult::Cancelled => {}
                InputResult::Submitted(text) => match model::expand_due_shortcuts(text.trim(), ctx.now()) {
                    Err(e) => {
                        input.set_error(e.to_string());
                        self.mode = Some(Mode::Add(input));
                    }
                    Ok(text) => {
                        let at = match self.selected_line() {
                            Some(l) => l + 1,
                            None => self.file.as_ref().map_or(0, |f| f.lines.len()),
                        };
                        if let Some(file) = &mut self.file {
                            file.lines.insert(at, Line::Task(Task::new(text)));
                        }
                        self.select_line(at);
                        self.changed(ctx);
                    }
                },
            },
            Mode::Edit { line, mut input } => match input.handle_key(key) {
                InputResult::Pending => self.mode = Some(Mode::Edit { line, input }),
                InputResult::Cancelled => {}
                InputResult::Submitted(text) => match model::expand_due_shortcuts(text.trim(), ctx.now()) {
                    Err(e) => {
                        input.set_error(e.to_string());
                        self.mode = Some(Mode::Edit { line, input });
                    }
                    Ok(text) => {
                        if let Some(t) = self.task_mut(line)
                            && t.text != text
                        {
                            t.set_text(text);
                            self.changed(ctx);
                        }
                    }
                },
            },
            Mode::Delete { line, confirm } => match confirm.handle_key(key) {
                ConfirmResult::Pending => self.mode = Some(Mode::Delete { line, confirm }),
                ConfirmResult::No => {}
                ConfirmResult::Yes => {
                    if self.task(line).is_some()
                        && let Some(file) = &mut self.file
                    {
                        file.lines.remove(line);
                        self.clamp_selected();
                        self.changed(ctx);
                    }
                }
            },
        }
    }

    fn swap_selected(&mut self, delta: isize, ctx: &mut Ctx) {
        let vis = self.visible();
        let Some(other) = self.selected.checked_add_signed(delta) else {
            return;
        };
        let (Some(&a), Some(&b)) = (vis.get(self.selected), vis.get(other)) else {
            return;
        };
        if let Some(file) = &mut self.file {
            file.lines.swap(a, b);
        }
        self.selected = other;
        self.changed(ctx);
    }
}

impl Widget for TodosWidget {
    fn title(&self) -> String {
        if self.error.is_some() {
            return "Todos (!)".into();
        }
        let (mut open, mut total) = (0, 0);
        if let Some(file) = &self.file {
            for l in &file.lines {
                if let Line::Task(t) = l {
                    total += 1;
                    if !t.done {
                        open += 1;
                    }
                }
            }
        }
        format!("Todos ({open}/{total})")
    }

    fn start(&mut self, ctx: &mut Ctx) {
        self.path = ctx.storage().resolve(self.options.file.as_deref(), DEFAULT_FILE);
        self.load();
        self.publish(ctx);
    }

    fn draw(&mut self, area: Rect, buf: &mut Buffer, focused: bool, ctx: &Ctx) {
        if area.width == 0 || area.height == 0 {
            return;
        }
        let width = usize::from(area.width);
        let mut top = area.y;
        if let Some(err) = &self.error {
            buf.set_stringn(area.x, top, cut(err, width), width, Style::default().fg(Color::Red));
            top += 1;
        }
        let reserved = match &self.mode {
            Some(Mode::Add(_) | Mode::Edit { .. }) => 2,
            Some(Mode::Delete { .. }) => 1,
            None => 0,
        };
        let bottom = area.y + area.height;
        let list_end = bottom.saturating_sub(reserved).max(top);
        let rows = usize::from(list_end - top);

        let vis = self.visible();
        if vis.is_empty() {
            if rows > 0 && self.file.is_some() {
                buf.set_stringn(
                    area.x,
                    top,
                    "No todos. Press 'a' to add one.",
                    width,
                    Style::default().add_modifier(Modifier::DIM),
                );
            }
        } else if rows > 0 {
            self.clamp_selected();
            if self.selected < self.scroll {
                self.scroll = self.selected;
            }
            if self.selected >= self.scroll + rows {
                self.scroll = self.selected + 1 - rows;
            }
            self.scroll = self.scroll.min(vis.len().saturating_sub(rows));
            let today = ctx.today();
            for (row, pos) in (self.scroll..vis.len()).take(rows).enumerate() {
                let Some(t) = self.task(vis[pos]) else { continue };
                let mut style = Style::default();
                if t.done {
                    style = style.add_modifier(Modifier::DIM | Modifier::CROSSED_OUT);
                } else if let Some(due) = t.due.map(|d| d.date) {
                    if due < today {
                        style = style.fg(Color::Red);
                    } else if due == today {
                        style = style.fg(Color::Yellow);
                    }
                }
                if pos == self.selected {
                    style = style.add_modifier(if focused { Modifier::REVERSED } else { Modifier::BOLD });
                }
                let y = top + row as u16;
                let line = cut(&format!("[{}] {}", if t.done { 'x' } else { ' ' }, t.text), width);
                buf.set_style(Rect::new(area.x, y, area.width, 1), style);
                buf.set_stringn(area.x, y, line, width, style);
            }
        }

        match &self.mode {
            Some(Mode::Add(input)) => {
                input.render("Add: ", Rect::new(area.x, list_end, area.width, bottom - list_end), buf)
            }
            Some(Mode::Edit { input, .. }) => input.render(
                "Edit: ",
                Rect::new(area.x, list_end, area.width, bottom - list_end),
                buf,
            ),
            Some(Mode::Delete { confirm, .. }) => {
                confirm.render(Rect::new(area.x, list_end, area.width, bottom - list_end), buf)
            }
            None => {}
        }
    }

    fn handle_key(&mut self, key: Key, ctx: &mut Ctx) -> KeyOutcome {
        if self.mode.is_some() {
            self.handle_mode_key(key, ctx);
            return KeyOutcome::Used;
        }
        if key.mods.ctrl || key.mods.alt {
            return KeyOutcome::NotUsed;
        }
        let read_only = self.file.is_none();
        let n = self.visible().len();
        match key.code {
            KeyCode::Char('j') | KeyCode::Down => self.selected = (self.selected + 1).min(n.saturating_sub(1)),
            KeyCode::Char('k') | KeyCode::Up => self.selected = self.selected.saturating_sub(1),
            KeyCode::Char('g') => self.selected = 0,
            KeyCode::Char('G') => self.selected = n.saturating_sub(1),
            KeyCode::Char('h') => {
                let line = self.selected_line();
                self.show_completed = !self.show_completed;
                match line {
                    Some(l) => self.select_line(l),
                    None => self.clamp_selected(),
                }
            }
            KeyCode::Char('a' | 'e' | 'd' | 'x' | ' ' | 'J' | 'K') | KeyCode::Enter if read_only => {}
            KeyCode::Char('a') => self.mode = Some(Mode::Add(TextInput::new())),
            KeyCode::Char('e') | KeyCode::Enter => {
                if let Some(line) = self.selected_line()
                    && let Some(t) = self.task(line)
                {
                    self.mode = Some(Mode::Edit {
                        line,
                        input: TextInput::with_value(t.text.clone()),
                    });
                }
            }
            KeyCode::Char(' ' | 'x') => {
                if let Some(line) = self.selected_line()
                    && let Some(t) = self.task_mut(line)
                {
                    let done = !t.done;
                    t.set_done(done);
                    self.clamp_selected();
                    self.changed(ctx);
                }
            }
            KeyCode::Char('d') => {
                if let Some(line) = self.selected_line()
                    && let Some(t) = self.task(line)
                {
                    let shown: String = t.text.chars().take(30).collect();
                    self.mode = Some(Mode::Delete {
                        line,
                        confirm: Confirm::new(format!("Delete \"{shown}\"?")),
                    });
                }
            }
            KeyCode::Char('J') => self.swap_selected(1, ctx),
            KeyCode::Char('K') => self.swap_selected(-1, ctx),
            _ => return KeyOutcome::NotUsed,
        }
        KeyOutcome::Used
    }

    fn capturing_input(&self) -> bool {
        self.mode.is_some()
    }

    fn tick(&mut self, ctx: &mut Ctx) {
        if storage::stamp(&self.path).ok().flatten() == self.last {
            return;
        }
        let selected_text = self.selected_line().and_then(|l| self.task(l)).map(|t| t.text.clone());
        self.load();
        let vis = self.visible();
        let found =
            selected_text.and_then(|text| vis.iter().position(|&l| self.task(l).is_some_and(|t| t.text == text)));
        if let Some(pos) = found {
            self.selected = pos;
        }
        self.clamp_selected();
        let cancel = match &self.mode {
            Some(Mode::Edit { line, .. } | Mode::Delete { line, .. }) => self.task(*line).is_none(),
            _ => false,
        };
        if cancel {
            self.mode = None;
        }
        self.publish(ctx);
    }

    fn min_size(&self) -> MinSize {
        MinSize { width: 20, height: 3 }
    }

    fn key_help(&self) -> &'static [KeyHelp] {
        KEY_HELP
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "WP-L: update to SWDD-008 v0.2"]
    fn options() {
        let t: toml::Table = toml::from_str("").unwrap();
        assert_eq!(
            parse_options(&t),
            Ok(Options {
                file: None,
                show_completed: true
            })
        );
        let t: toml::Table = toml::from_str("file = \"~/t.md\"\nshow_completed = false").unwrap();
        assert_eq!(
            parse_options(&t),
            Ok(Options {
                file: Some("~/t.md".into()),
                show_completed: false
            })
        );
        let t: toml::Table = toml::from_str("show_completed = \"no\"").unwrap();
        assert_eq!(parse_options(&t).unwrap_err().key.as_deref(), Some("show_completed"));
        let t: toml::Table = toml::from_str("colour = \"red\"").unwrap();
        assert_eq!(parse_options(&t).unwrap_err().key.as_deref(), Some("colour"));
    }

    use crate::data::SharedData;
    use crate::paths::Env;
    use crate::storage::Storage;
    use crate::widget::InstanceId;
    use chrono::NaiveDate;

    struct Fixture {
        dir: tempfile::TempDir,
        storage: Storage,
        data: SharedData,
        w: TodosWidget,
    }

    impl Fixture {
        fn new(initial: Option<&[u8]>) -> Self {
            let dir = tempfile::tempdir().unwrap();
            let env = Env {
                home: dir.path().into(),
                xdg_config_home: None,
                xdg_data_home: None,
            };
            let storage = Storage::new(dir.path().to_path_buf(), env);
            if let Some(b) = initial {
                std::fs::write(dir.path().join("todos.md"), b).unwrap();
            }
            let mut f = Fixture {
                dir,
                storage,
                data: SharedData::new(),
                w: TodosWidget::new(Options {
                    file: None,
                    show_completed: true,
                }),
            };
            let mut ctx = Ctx::new(InstanceId(0), now(), &mut f.data, &f.storage);
            f.w.start(&mut ctx);
            f
        }

        fn key(&mut self, k: Key) -> KeyOutcome {
            let mut ctx = Ctx::new(InstanceId(0), now(), &mut self.data, &self.storage);
            self.w.handle_key(k, &mut ctx)
        }

        fn type_str(&mut self, s: &str) {
            for c in s.chars() {
                self.key(Key::char(c));
            }
        }

        fn tick(&mut self) {
            let mut ctx = Ctx::new(InstanceId(0), now(), &mut self.data, &self.storage);
            self.w.tick(&mut ctx);
        }

        fn read(&self) -> String {
            std::fs::read_to_string(self.dir.path().join("todos.md")).unwrap()
        }
    }

    fn now() -> chrono::NaiveDateTime {
        NaiveDate::from_ymd_opt(2026, 12, 13)
            .unwrap()
            .and_hms_opt(9, 0, 0)
            .unwrap()
    }

    #[test]
    #[ignore = "WP-L: update to SWDD-008 v0.2"]
    fn add_writes_file() {
        let mut f = Fixture::new(None);
        assert!(!f.dir.path().join("todos.md").exists());
        f.key(Key::char('a'));
        assert!(f.w.capturing_input());
        f.type_str("Buy milk due:tomorrow");
        f.key(Key::new(KeyCode::Enter));
        assert!(!f.w.capturing_input());
        assert_eq!(f.read(), "- [ ] Buy milk due:2026-12-14\n");
        assert_eq!(f.w.title(), "Todos (1/1)");
        let items: Vec<_> = f.data.dated_items().collect();
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].text, "Buy milk");
        assert_eq!(items[0].date, NaiveDate::from_ymd_opt(2026, 12, 14).unwrap());
    }

    #[test]
    #[ignore = "WP-L: update to SWDD-008 v0.2"]
    fn invalid_date_keeps_input_open() {
        let mut f = Fixture::new(None);
        f.key(Key::char('a'));
        f.type_str("x due:soon");
        f.key(Key::new(KeyCode::Enter));
        assert!(f.w.capturing_input());
        assert!(!f.dir.path().join("todos.md").exists());
    }

    #[test]
    #[ignore = "WP-L: update to SWDD-008 v0.2"]
    fn delete_with_confirmation() {
        let mut f = Fixture::new(Some(b"- [ ] one\n- [ ] two\n"));
        f.key(Key::char('d'));
        assert!(f.w.capturing_input());
        f.key(Key::char('y'));
        assert_eq!(f.read(), "- [ ] two\n");
        f.key(Key::char('d'));
        f.key(Key::char('n'));
        assert_eq!(f.read(), "- [ ] two\n");
    }

    #[test]
    #[ignore = "WP-L: update to SWDD-008 v0.2"]
    fn toggle_and_edit_preserve_other_lines() {
        let mut f = Fixture::new(Some(b"# H\n* [X] Caps\n- [ ] two\n"));
        f.key(Key::char(' '));
        assert_eq!(f.read(), "# H\n- [ ] Caps\n- [ ] two\n");
        f.key(Key::char('j'));
        f.key(Key::char('e'));
        f.type_str("!");
        f.key(Key::new(KeyCode::Enter));
        assert_eq!(f.read(), "# H\n- [ ] Caps\n- [ ] two!\n");
    }

    #[test]
    #[ignore = "WP-L: update to SWDD-008 v0.2"]
    fn move_keeps_heading_in_place() {
        let mut f = Fixture::new(Some(b"- [ ] a\n# H\n- [ ] b\n"));
        f.key(Key::char('J'));
        assert_eq!(f.read(), "- [ ] b\n# H\n- [ ] a\n");
        f.key(Key::char('K'));
        assert_eq!(f.read(), "- [ ] a\n# H\n- [ ] b\n");
    }

    #[test]
    #[ignore = "WP-L: update to SWDD-008 v0.2"]
    fn hide_completed_keeps_selection() {
        let mut f = Fixture::new(Some(b"- [x] a\n- [ ] b\n- [ ] c\n"));
        f.key(Key::char('G'));
        f.key(Key::char('h'));
        assert_eq!(f.w.visible(), vec![1, 2]);
        assert_eq!(f.w.selected, 1);
        f.key(Key::char('h'));
        assert_eq!(f.w.selected, 2);
    }

    #[test]
    #[ignore = "WP-L: update to SWDD-008 v0.2"]
    fn outside_change_is_picked_up_on_tick() {
        let mut f = Fixture::new(Some(b"- [ ] a due:2026-12-20\n"));
        assert_eq!(f.data.dated_items().count(), 1);
        std::fs::write(
            f.dir.path().join("todos.md"),
            "- [ ] a due:2026-12-20\n- [ ] new\n- [ ] more x\n",
        )
        .unwrap();
        f.tick();
        assert_eq!(f.w.title(), "Todos (3/3)");
    }

    #[test]
    #[ignore = "WP-L: update to SWDD-008 v0.2"]
    fn unreadable_file_is_never_overwritten() {
        let bytes: &[u8] = b"- [ ] caf\xe9\n";
        let mut f = Fixture::new(Some(bytes));
        assert_eq!(f.w.title(), "Todos (!)");
        for k in ['a', 'x', 'd', 'J'] {
            assert_eq!(f.key(Key::char(k)), KeyOutcome::Used);
        }
        assert!(!f.w.capturing_input());
        assert_eq!(std::fs::read(f.dir.path().join("todos.md")).unwrap(), bytes);
    }

    #[test]
    #[ignore = "WP-L: update to SWDD-008 v0.2"]
    fn unknown_keys_are_not_used() {
        let mut f = Fixture::new(None);
        assert_eq!(f.key(Key::char('q')), KeyOutcome::NotUsed);
    }

    #[test]
    #[ignore = "WP-L: update to SWDD-008 v0.2"]
    fn draw_shows_rows_and_empty_notice() {
        let mut f = Fixture::new(Some(b"- [ ] hello\n"));
        let area = Rect::new(0, 0, 20, 4);
        let mut buf = Buffer::empty(area);
        let ctx = Ctx::new(InstanceId(0), now(), &mut f.data, &f.storage);
        f.w.draw(area, &mut buf, true, &ctx);
        assert_eq!(buf[(0, 0)].symbol(), "[");
        let mut f = Fixture::new(None);
        let mut buf = Buffer::empty(area);
        let ctx = Ctx::new(InstanceId(0), now(), &mut f.data, &f.storage);
        f.w.draw(area, &mut buf, true, &ctx);
        assert_eq!(buf[(0, 0)].symbol(), "N");
    }

    #[test]
    #[ignore = "WP-L: update to SWDD-008 v0.2"]
    fn cut_uses_ellipsis() {
        assert_eq!(cut("abcdef", 4), "abc…");
        assert_eq!(cut("abc", 3), "abc");
    }
}
