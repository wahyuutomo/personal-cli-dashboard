//! Todos widget (SWDD-008, SYSARCH-010). Widget type `todos`.

pub mod model;
pub mod schedule;

use std::path::PathBuf;

use chrono::{Duration, NaiveDateTime};
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};
use unicode_width::UnicodeWidthChar;

use crate::data::DatedItem;
use crate::event::{Key, KeyCode};
use crate::storage::{self, FileStamp};
use crate::ui::{Confirm, ConfirmResult, InputResult, TextInput};
use crate::widget::{Ctx, KeyHelp, KeyOutcome, MinSize, OptionsError, Widget};
use model::{Due, Line, Task, TodoFile, display_text, expand_due_shortcuts, replace_due};
use schedule::{
    Group, GroupKind, Period, Status, attention_count, build_view, format_when, heading, next_occurrence, status,
    truncate_to_minute,
};

pub const DEFAULT_FILE: &str = "todos.md";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Options {
    /// `file`: path to the todos file; `None` = `<data dir>/todos.md`.
    pub file: Option<String>,
    /// `show_completed`: initial state of the `h` toggle. Default `true`.
    pub show_completed: bool,
    /// `period`: initial period of the view. Default `7d`.
    pub period: Period,
    /// `snooze_minutes`: how far `z` pushes a due todo. Default 10.
    pub snooze_minutes: u32,
}

/// Unknown keys and wrong value types are errors.
pub fn parse_options(table: &toml::Table) -> Result<Options, OptionsError> {
    let mut options = Options {
        file: None,
        show_completed: true,
        period: Period::Week,
        snooze_minutes: 10,
    };
    for (key, value) in table {
        match key.as_str() {
            "file" => match value.as_str() {
                Some(v) => options.file = Some(v.to_string()),
                None => return Err(OptionsError::new("file", "expected a string")),
            },
            "show_completed" => match value.as_bool() {
                Some(v) => options.show_completed = v,
                None => return Err(OptionsError::new("show_completed", "expected a boolean")),
            },
            "period" => match value.as_str().and_then(Period::parse) {
                Some(p) => options.period = p,
                None => {
                    return Err(OptionsError::new(
                        "period",
                        "expected one of \"today\", \"7d\", \"30d\", \"all\"",
                    ));
                }
            },
            "snooze_minutes" => match value.as_integer().filter(|n| (1..=1440).contains(n)) {
                Some(n) => options.snooze_minutes = n as u32,
                None => {
                    return Err(OptionsError::new(
                        "snooze_minutes",
                        "expected an integer from 1 to 1440",
                    ));
                }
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
        action: "Add todo (due:today, due:tomorrow@9:30, due:18:00, due:+15m, every:week)",
    },
    KeyHelp {
        keys: "e/Enter",
        action: "Edit todo",
    },
    KeyHelp {
        keys: "Space/x",
        action: "Toggle done (repeating todos move to the next date)",
    },
    KeyHelp {
        keys: "z",
        action: "Snooze a due todo",
    },
    KeyHelp {
        keys: "d",
        action: "Delete todo",
    },
    KeyHelp {
        keys: "J/K",
        action: "Move unscheduled todo down / up",
    },
    KeyHelp {
        keys: "h",
        action: "Show / hide done todos",
    },
    KeyHelp {
        keys: "p",
        action: "Next period (today, 7 days, 30 days, all)",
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
    notice: Option<String>,
    last: Option<FileStamp>,
    show_completed: bool,
    period: Period,
    snooze_minutes: u32,
    now: NaiveDateTime,
    selected: usize,
    scroll: usize,
    mode: Option<Mode>,
}

/// One row of the drawn list.
enum Row {
    Heading(String),
    Task { pos: usize, line: usize, day: bool },
}

fn text_width(s: &str) -> usize {
    s.chars().map(|c| c.width().unwrap_or(0)).sum()
}

fn cut(s: &str, max: usize) -> String {
    if text_width(s) <= max {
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

impl TodosWidget {
    pub fn new(options: Options) -> Self {
        Self {
            show_completed: options.show_completed,
            period: options.period,
            snooze_minutes: options.snooze_minutes,
            options,
            path: PathBuf::new(),
            file: None,
            error: None,
            notice: None,
            last: None,
            now: NaiveDateTime::default(),
            selected: 0,
            scroll: 0,
            mode: None,
        }
    }

    fn groups(&self) -> Vec<Group> {
        match &self.file {
            Some(file) => build_view(file, self.now, self.period, self.show_completed),
            None => Vec::new(),
        }
    }

    /// Line indices of the visible tasks, group after group.
    fn visible(&self) -> Vec<usize> {
        self.groups().into_iter().flat_map(|g| g.lines).collect()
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

    /// Selects `line` if it is visible; otherwise keeps the index, clamped.
    fn select_line(&mut self, line: usize) {
        if let Some(pos) = self.visible().iter().position(|&l| l == line) {
            self.selected = pos;
        }
        self.clamp_selected();
    }

    fn reselect(&mut self, line: Option<usize>) {
        match line {
            Some(l) => self.select_line(l),
            None => self.clamp_selected(),
        }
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
                    && let Some(due) = t.due
                {
                    let prefix = due
                        .time
                        .map(|tm| format!("{} ", tm.format("%H:%M")))
                        .unwrap_or_default();
                    items.push(DatedItem {
                        date: due.date,
                        text: format!("{prefix}{}", display_text(&t.text)),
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
                InputResult::Submitted(text) => match expand_due_shortcuts(text.trim(), self.now) {
                    Err(e) => {
                        input.set_error(e.to_string());
                        self.mode = Some(Mode::Add(input));
                    }
                    Ok(text) => {
                        let at = match self.selected_line() {
                            Some(l) => l + 1,
                            None => self.file.as_ref().map_or(0, |f| f.lines.len()),
                        };
                        let task = Task::new(text);
                        let due = task.due;
                        if let Some(file) = &mut self.file {
                            file.lines.insert(at, Line::Task(task));
                        }
                        self.select_line(at);
                        if !self.visible().contains(&at)
                            && let Some(due) = due
                        {
                            self.notice = Some(format!(
                                "Added for {}, outside this view",
                                format_when(due, self.now.date())
                            ));
                        }
                        self.changed(ctx);
                    }
                },
            },
            Mode::Edit { line, mut input } => match input.handle_key(key) {
                InputResult::Pending => self.mode = Some(Mode::Edit { line, input }),
                InputResult::Cancelled => {}
                InputResult::Submitted(text) => match expand_due_shortcuts(text.trim(), self.now) {
                    Err(e) => {
                        input.set_error(e.to_string());
                        self.mode = Some(Mode::Edit { line, input });
                    }
                    Ok(text) => {
                        if let Some(t) = self.task_mut(line)
                            && t.text != text
                        {
                            t.set_text(text);
                            self.select_line(line);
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

    /// `J`/`K`: swaps the selected task with its neighbour, only inside the Unscheduled group.
    fn move_unscheduled(&mut self, delta: isize, ctx: &mut Ctx) {
        let Some(line) = self.selected_line() else { return };
        let groups = self.groups();
        let Some(group) = groups
            .iter()
            .find(|g| g.kind == GroupKind::Unscheduled && g.lines.contains(&line))
        else {
            return;
        };
        let Some(pos) = group.lines.iter().position(|&l| l == line) else {
            return;
        };
        let Some(&other) = pos.checked_add_signed(delta).and_then(|p| group.lines.get(p)) else {
            return;
        };
        if let Some(file) = &mut self.file {
            file.lines.swap(line, other);
        }
        self.select_line(other);
        self.changed(ctx);
    }

    /// Space/`x`: advances a repeating task, otherwise toggles done.
    fn toggle(&mut self, ctx: &mut Ctx) {
        let Some(line) = self.selected_line() else { return };
        let now = self.now;
        let Some(t) = self.task_mut(line) else { return };
        match (t.done, t.due, t.repeat) {
            (false, Some(due), Some(repeat)) => match next_occurrence(due, repeat, now) {
                Some(next) => {
                    let text = replace_due(&t.text, next);
                    t.set_text(text);
                }
                None => return,
            },
            (done, _, _) => t.set_done(!done),
        }
        self.select_line(line);
        self.changed(ctx);
    }

    /// `z`: pushes a due timed todo `snooze_minutes` ahead.
    fn snooze(&mut self, ctx: &mut Ctx) {
        let Some(line) = self.selected_line() else { return };
        let now = self.now;
        let minutes = i64::from(self.snooze_minutes);
        let Some(t) = self.task_mut(line) else { return };
        if status(t, now) != Status::DueNow {
            return;
        }
        let Some(next) = truncate_to_minute(now).checked_add_signed(Duration::minutes(minutes)) else {
            return;
        };
        let text = replace_due(&t.text, Due::at(next));
        t.set_text(text);
        self.select_line(line);
        self.changed(ctx);
    }

    fn rows(&self) -> Vec<Row> {
        let today = self.now.date();
        let mut rows = Vec::new();
        let mut pos = 0;
        for g in self.groups() {
            rows.push(Row::Heading(heading(g.kind, today)));
            let day = matches!(g.kind, GroupKind::Day(_));
            for line in g.lines {
                rows.push(Row::Task { pos, line, day });
                pos += 1;
            }
        }
        rows
    }

    fn task_row(&self, line: usize, group_is_day: bool, width: usize) -> Option<(String, Style)> {
        let t = self.task(line)?;
        let today = self.now.date();
        let st = status(t, self.now);
        let mut prefix = String::from(if st == Status::DueNow { "! " } else { "  " });
        prefix.push_str(if t.done { "[x] " } else { "[ ] " });
        if let Some(due) = t.due {
            if group_is_day {
                if let Some(tm) = due.time {
                    prefix.push_str(&format!("{} ", tm.format("%H:%M")));
                }
            } else {
                prefix.push_str(&format!("{} ", format_when(due, today)));
            }
        }
        let suffix = if t.repeat.is_some() && t.due.is_some() {
            " ↻"
        } else {
            ""
        };
        let text = display_text(&t.text);
        let fixed = text_width(&prefix) + text_width(suffix);
        let line = if fixed < width {
            format!("{prefix}{}{suffix}", cut(&text, width - fixed))
        } else {
            cut(&format!("{prefix}{text}{suffix}"), width)
        };
        let style = match st {
            Status::DueNow => Style::default().fg(Color::Red).add_modifier(Modifier::BOLD),
            Status::Overdue => Style::default().fg(Color::Red),
            Status::Today => Style::default().fg(Color::Yellow),
            Status::Done => Style::default().add_modifier(Modifier::DIM | Modifier::CROSSED_OUT),
            Status::Unscheduled | Status::Upcoming => Style::default(),
        };
        Some((line, style))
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
        let label = self.period.label();
        match self.attention() {
            0 => format!("Todos: {label} ({open}/{total})"),
            n => format!("Todos: {label} ({open}/{total}, {n} due!)"),
        }
    }

    fn attention(&self) -> usize {
        self.file.as_ref().map_or(0, |f| attention_count(f, self.now))
    }

    fn start(&mut self, ctx: &mut Ctx) {
        self.now = ctx.now();
        self.path = ctx.storage().resolve(self.options.file.as_deref(), DEFAULT_FILE);
        self.load();
        self.publish(ctx);
    }

    fn draw(&mut self, area: Rect, buf: &mut Buffer, focused: bool, _ctx: &Ctx) {
        if area.width == 0 || area.height == 0 {
            return;
        }
        let width = usize::from(area.width);
        let mut top = area.y;
        if let Some(err) = &self.error {
            buf.set_stringn(area.x, top, cut(err, width), width, Style::default().fg(Color::Red));
            top += 1;
        } else if let Some(notice) = &self.notice {
            buf.set_stringn(
                area.x,
                top,
                cut(notice, width),
                width,
                Style::default().add_modifier(Modifier::DIM),
            );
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

        let list = self.rows();
        if list.is_empty() {
            let has_tasks = self
                .file
                .as_ref()
                .is_some_and(|f| f.lines.iter().any(|l| matches!(l, Line::Task(_))));
            let msg = if has_tasks {
                Some("Nothing here. Press 'p' for another period.")
            } else if self.file.is_some() {
                Some("No todos. Press 'a' to add one.")
            } else {
                None
            };
            if let Some(msg) = msg
                && rows > 0
            {
                buf.set_stringn(area.x, top, msg, width, Style::default().add_modifier(Modifier::DIM));
            }
        } else if rows > 0 {
            self.clamp_selected();
            let sel_row = list
                .iter()
                .position(|r| matches!(r, Row::Task { pos, .. } if *pos == self.selected))
                .unwrap_or(0);
            let head_row = list[..=sel_row]
                .iter()
                .rposition(|r| matches!(r, Row::Heading(_)))
                .unwrap_or(sel_row);
            if sel_row < self.scroll {
                self.scroll = sel_row;
            }
            if sel_row >= self.scroll + rows {
                self.scroll = sel_row + 1 - rows;
            }
            if self.scroll > head_row && sel_row - head_row < rows {
                self.scroll = head_row;
            }
            self.scroll = self.scroll.min(list.len().saturating_sub(rows));
            for (i, r) in list.iter().enumerate().skip(self.scroll).take(rows) {
                let y = top + (i - self.scroll) as u16;
                match r {
                    Row::Heading(h) => {
                        let mut text = format!("── {h} ");
                        let fill = width.saturating_sub(text_width(&text));
                        text.push_str(&"─".repeat(fill));
                        buf.set_stringn(
                            area.x,
                            y,
                            cut(&text, width),
                            width,
                            Style::default().add_modifier(Modifier::DIM | Modifier::BOLD),
                        );
                    }
                    Row::Task { pos, line, day } => {
                        let Some((text, mut style)) = self.task_row(*line, *day, width) else {
                            continue;
                        };
                        if *pos == self.selected {
                            style = style.add_modifier(if focused { Modifier::REVERSED } else { Modifier::BOLD });
                        }
                        buf.set_style(Rect::new(area.x, y, area.width, 1), style);
                        buf.set_stringn(area.x, y, text, width, style);
                    }
                }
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
        self.now = ctx.now();
        self.notice = None;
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
                self.reselect(line);
            }
            KeyCode::Char('p') => {
                let line = self.selected_line();
                self.period = self.period.next();
                self.reselect(line);
            }
            KeyCode::Char('a' | 'e' | 'd' | 'x' | ' ' | 'z' | 'J' | 'K') | KeyCode::Enter if read_only => {}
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
            KeyCode::Char(' ' | 'x') => self.toggle(ctx),
            KeyCode::Char('z') => self.snooze(ctx),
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
            KeyCode::Char('J') => self.move_unscheduled(1, ctx),
            KeyCode::Char('K') => self.move_unscheduled(-1, ctx),
            _ => return KeyOutcome::NotUsed,
        }
        KeyOutcome::Used
    }

    fn capturing_input(&self) -> bool {
        self.mode.is_some()
    }

    fn tick(&mut self, ctx: &mut Ctx) {
        let selected_line = self.selected_line();
        self.now = ctx.now();
        if storage::stamp(&self.path).ok().flatten() == self.last {
            self.reselect(selected_line);
            return;
        }
        let selected_text = selected_line.and_then(|l| self.task(l)).map(|t| t.text.clone());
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

    fn default_options() -> Options {
        Options {
            file: None,
            show_completed: true,
            period: Period::Week,
            snooze_minutes: 10,
        }
    }

    #[test]
    fn options() {
        let t: toml::Table = toml::from_str("").unwrap();
        assert_eq!(parse_options(&t), Ok(default_options()));
        let t: toml::Table =
            toml::from_str("file = \"~/t.md\"\nshow_completed = false\nperiod = \"30d\"\nsnooze_minutes = 5").unwrap();
        assert_eq!(
            parse_options(&t),
            Ok(Options {
                file: Some("~/t.md".into()),
                show_completed: false,
                period: Period::Month,
                snooze_minutes: 5,
            })
        );
        for (src, key) in [
            ("show_completed = \"no\"", "show_completed"),
            ("colour = \"red\"", "colour"),
            ("period = \"week\"", "period"),
            ("period = 7", "period"),
            ("snooze_minutes = 0", "snooze_minutes"),
            ("snooze_minutes = 1441", "snooze_minutes"),
            ("snooze_minutes = \"5\"", "snooze_minutes"),
        ] {
            let t: toml::Table = toml::from_str(src).unwrap();
            assert_eq!(parse_options(&t).unwrap_err().key.as_deref(), Some(key), "{src}");
        }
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
        now: NaiveDateTime,
        w: TodosWidget,
    }

    impl Fixture {
        fn new(initial: Option<&[u8]>) -> Self {
            Self::with(initial, default_options())
        }

        fn with(initial: Option<&[u8]>, options: Options) -> Self {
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
                now: now(),
                w: TodosWidget::new(options),
            };
            let mut ctx = Ctx::new(InstanceId(0), f.now, &mut f.data, &f.storage);
            f.w.start(&mut ctx);
            f
        }

        fn key(&mut self, k: Key) -> KeyOutcome {
            let mut ctx = Ctx::new(InstanceId(0), self.now, &mut self.data, &self.storage);
            self.w.handle_key(k, &mut ctx)
        }

        fn type_str(&mut self, s: &str) {
            for c in s.chars() {
                self.key(Key::char(c));
            }
        }

        fn tick(&mut self) {
            let mut ctx = Ctx::new(InstanceId(0), self.now, &mut self.data, &self.storage);
            self.w.tick(&mut ctx);
        }

        fn read(&self) -> String {
            std::fs::read_to_string(self.dir.path().join("todos.md")).unwrap()
        }

        fn draw(&mut self, w: u16, h: u16) -> Buffer {
            let area = Rect::new(0, 0, w, h);
            let mut buf = Buffer::empty(area);
            let ctx = Ctx::new(InstanceId(0), self.now, &mut self.data, &self.storage);
            self.w.draw(area, &mut buf, false, &ctx);
            buf
        }
    }

    fn now() -> NaiveDateTime {
        at(13, 9, 0, 0)
    }

    fn at(day: u32, h: u32, m: u32, s: u32) -> NaiveDateTime {
        NaiveDate::from_ymd_opt(2026, 12, day)
            .unwrap()
            .and_hms_opt(h, m, s)
            .unwrap()
    }

    #[test]
    fn add_writes_file() {
        let mut f = Fixture::new(None);
        assert!(!f.dir.path().join("todos.md").exists());
        f.key(Key::char('a'));
        assert!(f.w.capturing_input());
        f.type_str("Buy milk due:tomorrow");
        f.key(Key::new(KeyCode::Enter));
        assert!(!f.w.capturing_input());
        assert_eq!(f.read(), "- [ ] Buy milk due:2026-12-14\n");
        assert_eq!(f.w.title(), "Todos: 7 days (1/1)");
        let items: Vec<_> = f.data.dated_items().collect();
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].text, "Buy milk");
        assert_eq!(items[0].date, NaiveDate::from_ymd_opt(2026, 12, 14).unwrap());
    }

    #[test]
    fn invalid_date_keeps_input_open() {
        let mut f = Fixture::new(None);
        f.key(Key::char('a'));
        f.type_str("x due:soon");
        f.key(Key::new(KeyCode::Enter));
        assert!(f.w.capturing_input());
        assert!(!f.dir.path().join("todos.md").exists());
    }

    #[test]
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
    fn toggle_and_edit_preserve_other_lines() {
        let mut f = Fixture::new(Some(b"# H\n* [X] Caps\n- [ ] two\n"));
        f.key(Key::char(' '));
        assert_eq!(f.read(), "# H\n* [X] Caps\n- [x] two\n");
        f.key(Key::char('k'));
        f.key(Key::char('e'));
        f.type_str("!");
        f.key(Key::new(KeyCode::Enter));
        assert_eq!(f.read(), "# H\n- [x] Caps!\n- [x] two\n");
    }

    #[test]
    fn move_keeps_heading_in_place() {
        let mut f = Fixture::new(Some(b"- [ ] a\n# H\n- [ ] b\n"));
        f.key(Key::char('J'));
        assert_eq!(f.read(), "- [ ] b\n# H\n- [ ] a\n");
        f.key(Key::char('K'));
        assert_eq!(f.read(), "- [ ] a\n# H\n- [ ] b\n");
    }

    #[test]
    fn hide_completed_keeps_selection() {
        let mut f = Fixture::new(Some(b"- [x] a\n- [ ] b\n- [ ] c\n"));
        assert_eq!(f.w.visible(), vec![1, 2, 0]);
        f.key(Key::char('G'));
        f.key(Key::char('h'));
        assert_eq!(f.w.visible(), vec![1, 2]);
        assert_eq!(f.w.selected, 1);
        f.key(Key::char('h'));
        assert_eq!(f.w.visible(), vec![1, 2, 0]);
        assert_eq!(f.w.selected, 1);
    }

    #[test]
    fn outside_change_is_picked_up_on_tick() {
        let mut f = Fixture::new(Some(b"- [ ] a due:2026-12-20\n"));
        assert_eq!(f.data.dated_items().count(), 1);
        std::fs::write(
            f.dir.path().join("todos.md"),
            "- [ ] a due:2026-12-20\n- [ ] new\n- [ ] more x\n",
        )
        .unwrap();
        f.tick();
        assert_eq!(f.w.title(), "Todos: 7 days (3/3)");
    }

    #[test]
    fn unreadable_file_is_never_overwritten() {
        let bytes: &[u8] = b"- [ ] caf\xe9\n";
        let mut f = Fixture::new(Some(bytes));
        assert_eq!(f.w.title(), "Todos (!)");
        for k in ['a', 'x', 'd', 'J', 'z'] {
            assert_eq!(f.key(Key::char(k)), KeyOutcome::Used);
        }
        assert!(!f.w.capturing_input());
        assert_eq!(std::fs::read(f.dir.path().join("todos.md")).unwrap(), bytes);
    }

    #[test]
    fn unknown_keys_are_not_used() {
        let mut f = Fixture::new(None);
        assert_eq!(f.key(Key::char('q')), KeyOutcome::NotUsed);
    }

    #[test]
    fn draw_shows_rows_and_empty_notice() {
        let mut f = Fixture::new(Some(b"- [ ] hello\n"));
        let area = Rect::new(0, 0, 20, 4);
        let mut buf = Buffer::empty(area);
        let ctx = Ctx::new(InstanceId(0), now(), &mut f.data, &f.storage);
        f.w.draw(area, &mut buf, true, &ctx);
        assert_eq!(buf[(0, 0)].symbol(), "─");
        assert_eq!(buf[(2, 1)].symbol(), "[");
        let mut f = Fixture::new(None);
        let mut buf = Buffer::empty(area);
        let ctx = Ctx::new(InstanceId(0), now(), &mut f.data, &f.storage);
        f.w.draw(area, &mut buf, true, &ctx);
        assert_eq!(buf[(0, 0)].symbol(), "N");
    }

    #[test]
    fn cut_uses_ellipsis() {
        assert_eq!(cut("abcdef", 4), "abc…");
        assert_eq!(cut("abc", 3), "abc");
    }

    #[test]
    fn period_cycles_and_shows_in_title() {
        let mut f = Fixture::new(Some(b"- [ ] a\n"));
        assert_eq!(f.w.title(), "Todos: 7 days (1/1)");
        for label in ["30 days", "all", "today", "7 days"] {
            assert_eq!(f.key(Key::char('p')), KeyOutcome::Used);
            assert_eq!(f.w.title(), format!("Todos: {label} (1/1)"));
        }
    }

    const STANDUP: &[u8] = b"- [ ] Stand-up due:2026-12-13T09:30\n";

    #[test]
    fn due_timed_todo_raises_attention() {
        let mut f = Fixture::new(Some(STANDUP));
        assert_eq!(f.w.attention(), 0);
        f.now = at(13, 9, 30, 0);
        f.tick();
        assert_eq!(f.w.attention(), 1);
        assert!(f.w.title().ends_with(", 1 due!)"), "{}", f.w.title());
        let buf = f.draw(40, 4);
        assert_eq!(buf[(0, 1)].symbol(), "!");
        assert_eq!(buf[(0, 1)].fg, Color::Red);
    }

    #[test]
    fn snooze_moves_due_time() {
        let mut f = Fixture::new(Some(STANDUP));
        f.now = at(13, 9, 30, 20);
        f.tick();
        assert_eq!(f.w.attention(), 1);
        assert_eq!(f.key(Key::char('z')), KeyOutcome::Used);
        assert_eq!(f.read(), "- [ ] Stand-up due:2026-12-13T09:40\n");
        assert_eq!(f.w.attention(), 0);
    }

    #[test]
    fn snooze_does_nothing_unless_due_now() {
        let mut f = Fixture::new(Some(STANDUP));
        assert_eq!(f.key(Key::char('z')), KeyOutcome::Used);
        assert_eq!(f.read(), String::from_utf8(STANDUP.to_vec()).unwrap());
    }

    #[test]
    fn repeating_todo_moves_to_next_date() {
        let mut f = Fixture::new(Some(b"- [ ] Pay due:2026-12-01 every:month\n"));
        f.key(Key::char('x'));
        assert_eq!(f.read(), "- [ ] Pay due:2027-01-01 every:month\n");
    }

    #[test]
    fn add_outside_view_sets_notice() {
        let mut f = Fixture::with(
            None,
            Options {
                period: Period::Today,
                ..default_options()
            },
        );
        f.key(Key::char('a'));
        f.type_str("Renew due:2027-02-01");
        f.key(Key::new(KeyCode::Enter));
        assert_eq!(f.w.notice.as_deref(), Some("Added for 2027-02-01, outside this view"));
        f.key(Key::char('j'));
        assert_eq!(f.w.notice, None);
    }

    #[test]
    fn move_does_nothing_for_scheduled_task() {
        let text = "- [ ] a due:2026-12-14\n- [ ] b due:2026-12-15\n";
        let mut f = Fixture::new(Some(text.as_bytes()));
        assert_eq!(f.key(Key::char('J')), KeyOutcome::Used);
        assert_eq!(f.read(), text);
    }

    #[test]
    fn timed_task_publishes_with_time() {
        let f = Fixture::new(Some(b"- [ ] Stand-up due:2026-12-13T09:30 every:day\n"));
        let items: Vec<_> = f.data.dated_items().collect();
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].text, "09:30 Stand-up");
    }
}
