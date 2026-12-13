//! Calendar widget (SWDD-009, SYSARCH-011, ADR-006). Widget type `calendar`. Stores no data.

use std::collections::BTreeSet;

use chrono::{Datelike, Months, NaiveDate, TimeDelta, Weekday};
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};
use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

use crate::data::DatedItem;
use crate::event::{Key, KeyCode};
use crate::widget::{Ctx, KeyHelp, KeyOutcome, MinSize, OptionsError, Widget};

/// Width of the month grid: 7 columns of 2 characters with a gap after each but the last.
const GRID_WIDTH: u16 = 20;
/// Rows above the weeks: the month heading and the weekday labels.
const HEADER_ROWS: u16 = 2;
/// Rows that must be left under the grid before the agenda is shown: blank, heading, one item.
const AGENDA_MIN_ROWS: u16 = 3;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Options {
    /// `week_start`: `"monday"` (default) or `"sunday"`.
    pub week_start: Weekday,
    /// `show_agenda`: list the selected day's items under the grid. Default `true`.
    pub show_agenda: bool,
}

/// Unknown keys, wrong types and other weekday names are errors.
pub fn parse_options(table: &toml::Table) -> Result<Options, OptionsError> {
    let mut options = Options {
        week_start: Weekday::Mon,
        show_agenda: true,
    };
    for (key, value) in table {
        match key.as_str() {
            "week_start" => {
                options.week_start = match value.as_str() {
                    Some("monday") => Weekday::Mon,
                    Some("sunday") => Weekday::Sun,
                    _ => return Err(OptionsError::new(key, "expected \"monday\" or \"sunday\"")),
                };
            }
            "show_agenda" => {
                options.show_agenda = value
                    .as_bool()
                    .ok_or_else(|| OptionsError::new(key, "expected true or false"))?;
            }
            _ => return Err(OptionsError::new(key, "unknown option")),
        }
    }
    Ok(options)
}

pub fn construct(table: &toml::Table) -> Result<Box<dyn Widget>, OptionsError> {
    Ok(Box::new(CalendarWidget::new(parse_options(table)?)))
}

/// The weeks to show for the month containing `month`: every week (7 dates starting on
/// `week_start`) that contains at least one day of that month. 4 to 6 rows.
pub fn month_grid(month: NaiveDate, week_start: Weekday) -> Vec<[NaiveDate; 7]> {
    let Some(first) = month.with_day(1) else {
        return Vec::new();
    };
    let last = first
        .checked_add_months(Months::new(1))
        .and_then(|next| next.pred_opt());
    let (Some(last), Some(start)) = (
        last,
        first.checked_sub_signed(TimeDelta::days(i64::from(first.weekday().days_since(week_start)))),
    ) else {
        // Only possible at chrono's range limits; there is no sensible grid to show.
        return Vec::new();
    };

    let mut weeks = Vec::new();
    let mut week_first = start;
    while week_first <= last {
        let mut week = [week_first; 7];
        for (i, slot) in week.iter_mut().enumerate().skip(1) {
            match week_first.checked_add_signed(TimeDelta::days(i as i64)) {
                Some(day) => *slot = day,
                None => return weeks,
            }
        }
        weeks.push(week);
        match week_first.checked_add_signed(TimeDelta::days(7)) {
            Some(next) => week_first = next,
            None => break,
        }
    }
    weeks
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Nav {
    Days(i32),
    Weeks(i32),
    /// Clamps to the last day of the target month.
    Months(i32),
    /// Clamps (29 Feb → 28 Feb).
    Years(i32),
}

/// Moves the selected date. Results outside chrono's range leave the date unchanged.
pub fn navigate(date: NaiveDate, nav: Nav) -> NaiveDate {
    let moved = match nav {
        Nav::Days(n) => date.checked_add_signed(TimeDelta::days(i64::from(n))),
        Nav::Weeks(n) => date.checked_add_signed(TimeDelta::days(7 * i64::from(n))),
        Nav::Months(n) => shift_months(date, i64::from(n)),
        Nav::Years(n) => shift_months(date, 12 * i64::from(n)),
    };
    moved.unwrap_or(date)
}

/// Adds whole months (negative to go back); chrono clamps to the end of the target month.
fn shift_months(date: NaiveDate, months: i64) -> Option<NaiveDate> {
    let count = Months::new(u32::try_from(months.unsigned_abs()).ok()?);
    if months < 0 {
        date.checked_sub_months(count)
    } else {
        date.checked_add_months(count)
    }
}

pub const KEY_HELP: &[KeyHelp] = &[
    KeyHelp {
        keys: "h/l ←/→",
        action: "Previous / next day",
    },
    KeyHelp {
        keys: "k/j ↑/↓",
        action: "Previous / next week",
    },
    KeyHelp {
        keys: "[ / ]",
        action: "Previous / next month",
    },
    KeyHelp {
        keys: "{ / }",
        action: "Previous / next year",
    },
    KeyHelp {
        keys: "t",
        action: "Today",
    },
];

pub struct CalendarWidget {
    options: Options,
    /// The current day, as of the last `start` or `tick`.
    today: NaiveDate,
    /// The highlighted day. Its month is the month shown.
    selected: NaiveDate,
}

impl CalendarWidget {
    pub fn new(options: Options) -> Self {
        // The core always calls `start` before anything else, which sets both dates.
        Self {
            options,
            today: NaiveDate::MIN,
            selected: NaiveDate::MIN,
        }
    }

    /// The day's move for a key, if the key is one of the calendar's.
    fn nav_for(key: Key) -> Option<Nav> {
        if key.mods.ctrl || key.mods.alt {
            return None;
        }
        match key.code {
            KeyCode::Char('h') | KeyCode::Left => Some(Nav::Days(-1)),
            KeyCode::Char('l') | KeyCode::Right => Some(Nav::Days(1)),
            KeyCode::Char('k') | KeyCode::Up => Some(Nav::Weeks(-1)),
            KeyCode::Char('j') | KeyCode::Down => Some(Nav::Weeks(1)),
            KeyCode::Char('[') => Some(Nav::Months(-1)),
            KeyCode::Char(']') => Some(Nav::Months(1)),
            KeyCode::Char('{') => Some(Nav::Years(-1)),
            KeyCode::Char('}') => Some(Nav::Years(1)),
            _ => None,
        }
    }
}

impl Widget for CalendarWidget {
    fn title(&self) -> String {
        "Calendar".to_string()
    }

    fn start(&mut self, ctx: &mut Ctx) {
        self.today = ctx.today();
        self.selected = self.today;
    }

    fn draw(&mut self, area: Rect, buf: &mut Buffer, focused: bool, ctx: &Ctx) {
        let weeks = month_grid(self.selected, self.options.week_start);
        if weeks.is_empty() {
            return;
        }
        let grid_x = area.x + area.width.saturating_sub(GRID_WIDTH) / 2;
        let bottom = area.y + area.height;

        // Days with items, and the ones among them that are overdue, within the grid's range.
        let (Some(first), Some(last)) = (weeks.first().map(|w| w[0]), weeks.last().map(|w| w[6])) else {
            return;
        };
        let mut marked = BTreeSet::new();
        let mut overdue = BTreeSet::new();
        for item in ctx.data().dated_items() {
            if item.date < first || item.date > last {
                continue;
            }
            marked.insert(item.date);
            if !item.done && item.date < self.today {
                overdue.insert(item.date);
            }
        }

        // Row 0: month heading, centred over the grid.
        let heading = self.selected.format("%B %Y").to_string();
        let heading_x = grid_x + GRID_WIDTH.saturating_sub(text_width(&heading)) / 2;
        put(
            buf,
            area,
            heading_x,
            area.y,
            &heading,
            Style::default().add_modifier(Modifier::BOLD),
        );

        // Row 1: weekday labels, dim.
        let labels = match self.options.week_start {
            Weekday::Sun => ["Su", "Mo", "Tu", "We", "Th", "Fr", "Sa"],
            _ => ["Mo", "Tu", "We", "Th", "Fr", "Sa", "Su"],
        };
        for (col, label) in labels.iter().enumerate() {
            let x = grid_x + 3 * col as u16;
            put(
                buf,
                area,
                x,
                area.y + 1,
                label,
                Style::default().add_modifier(Modifier::DIM),
            );
        }

        // Rows 2 and on: the days.
        for (row, week) in weeks.iter().enumerate() {
            let y = area.y + HEADER_ROWS + row as u16;
            for (col, day) in week.iter().enumerate() {
                let style = self.day_style(*day, focused, &marked, &overdue);
                let x = grid_x + 3 * col as u16;
                put(buf, area, x, y, &format!("{:>2}", day.day()), style);
            }
        }

        // Agenda: the selected day's items, under the grid if there is room.
        let grid_rows = HEADER_ROWS + weeks.len() as u16;
        let rows_left = bottom.saturating_sub(area.y + grid_rows);
        if self.options.show_agenda && rows_left >= AGENDA_MIN_ROWS {
            self.draw_agenda(area, buf, grid_rows, rows_left, ctx);
        }
    }

    fn handle_key(&mut self, key: Key, _ctx: &mut Ctx) -> KeyOutcome {
        let Some(nav) = Self::nav_for(key) else {
            return match key.code {
                KeyCode::Char('t') if !key.mods.ctrl && !key.mods.alt => {
                    self.selected = self.today;
                    KeyOutcome::Used
                }
                _ => KeyOutcome::NotUsed,
            };
        };
        self.selected = navigate(self.selected, nav);
        KeyOutcome::Used
    }

    fn tick(&mut self, ctx: &mut Ctx) {
        let today = ctx.today();
        if today != self.today {
            if self.selected == self.today {
                self.selected = today;
            }
            self.today = today;
        }
    }

    /// 7 columns × 2 chars + 6 gaps = 20 wide; month heading + weekday row + 6 weeks = 8 high.
    fn min_size(&self) -> MinSize {
        MinSize { width: 20, height: 8 }
    }

    fn key_help(&self) -> &'static [KeyHelp] {
        KEY_HELP
    }
}

impl CalendarWidget {
    /// Style of one day cell. Outside the month: dim. Items: underlined, red when an open one
    /// is overdue. Today: reversed. Selected: black on yellow when focused, else bold.
    fn day_style(
        &self,
        day: NaiveDate,
        focused: bool,
        marked: &BTreeSet<NaiveDate>,
        overdue: &BTreeSet<NaiveDate>,
    ) -> Style {
        let mut style = Style::default();
        if (day.year(), day.month()) != (self.selected.year(), self.selected.month()) {
            style = style.add_modifier(Modifier::DIM);
        }
        if marked.contains(&day) {
            style = style.add_modifier(Modifier::UNDERLINED);
            if overdue.contains(&day) {
                style = style.fg(Color::Red);
            }
        }
        if day == self.selected {
            style = if focused {
                style.fg(Color::Black).bg(Color::Yellow)
            } else {
                style.add_modifier(Modifier::BOLD)
            };
            if day == self.today {
                style = style.add_modifier(Modifier::BOLD);
            }
        } else if day == self.today {
            style = style.add_modifier(Modifier::REVERSED);
        }
        style
    }

    /// Blank row, heading, then the selected day's items (or `Nothing due`). `grid_rows` is
    /// where the grid ends; `rows_left` is how many rows remain in `area`.
    fn draw_agenda(&self, area: Rect, buf: &mut Buffer, grid_rows: u16, rows_left: u16, ctx: &Ctx) {
        let heading_y = area.y + grid_rows + 1;
        let first_item_y = heading_y + 1;
        let item_rows = usize::from(rows_left.saturating_sub(2));
        let width = usize::from(area.width);

        let heading = self.selected.format("%a %-d %b").to_string();
        put(
            buf,
            area,
            area.x,
            heading_y,
            &heading,
            Style::default().add_modifier(Modifier::BOLD),
        );

        let items: Vec<&DatedItem> = ctx.data().dated_on(self.selected).collect();
        if items.is_empty() {
            put(
                buf,
                area,
                area.x,
                first_item_y,
                "Nothing due",
                Style::default().add_modifier(Modifier::DIM),
            );
            return;
        }
        // When the items do not fit, the last row says how many are left out.
        let shown = if items.len() > item_rows {
            item_rows.saturating_sub(1)
        } else {
            items.len()
        };
        for (i, item) in items.iter().take(shown).enumerate() {
            let check = if item.done { "x" } else { " " };
            let line = fit(&format!("[{check}] {}", item.text), width);
            put(buf, area, area.x, first_item_y + i as u16, &line, Style::default());
        }
        if shown < items.len() {
            let more = fit(&format!("+{} more", items.len() - shown), width);
            put(buf, area, area.x, first_item_y + shown as u16, &more, Style::default());
        }
    }
}

/// Writes `text` at `(x, y)`, clipped to `area`.
fn put(buf: &mut Buffer, area: Rect, x: u16, y: u16, text: &str, style: Style) {
    let right = area.x + area.width;
    if y < area.y || y >= area.y + area.height || x >= right {
        return;
    }
    buf.set_stringn(x, y, text, usize::from(right - x), style);
}

fn text_width(text: &str) -> u16 {
    u16::try_from(text.width()).unwrap_or(u16::MAX)
}

/// Cuts `text` to at most `width` columns, ending with `…` when it had to be cut.
fn fit(text: &str, width: usize) -> String {
    if text.width() <= width {
        return text.to_string();
    }
    if width == 0 {
        return String::new();
    }
    let mut out = String::new();
    let mut used = 0;
    for c in text.chars() {
        let w = c.width().unwrap_or(0);
        if used + w + 1 > width {
            break;
        }
        out.push(c);
        used += w;
    }
    out.push('…');
    out
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use chrono::NaiveDateTime;

    use super::*;
    use crate::data::{DatedItem, SharedData};
    use crate::paths::Env;
    use crate::storage::Storage;
    use crate::widget::InstanceId;

    fn d(y: i32, m: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, day).unwrap()
    }

    #[test]
    fn options() {
        let t: toml::Table = toml::from_str("").unwrap();
        assert_eq!(
            parse_options(&t),
            Ok(Options {
                week_start: Weekday::Mon,
                show_agenda: true
            })
        );
        let t: toml::Table = toml::from_str("week_start = \"sunday\"\nshow_agenda = false").unwrap();
        assert_eq!(
            parse_options(&t),
            Ok(Options {
                week_start: Weekday::Sun,
                show_agenda: false
            })
        );
        let t: toml::Table = toml::from_str("week_start = \"friday\"").unwrap();
        assert_eq!(parse_options(&t).unwrap_err().key.as_deref(), Some("week_start"));
    }

    #[test]
    fn december_2026() {
        // 1 Dec 2026 is a Tuesday, 31 Dec a Thursday.
        let g = month_grid(d(2026, 12, 13), Weekday::Mon);
        assert_eq!(g.len(), 5);
        assert_eq!(g[0][0], d(2026, 11, 30));
        assert_eq!(g[4][6], d(2027, 1, 3));
        let g = month_grid(d(2026, 12, 1), Weekday::Sun);
        assert_eq!(g.len(), 5);
        assert_eq!(g[0][0], d(2026, 11, 29));
        assert_eq!(g[4][6], d(2027, 1, 2));
    }

    #[test]
    fn february_2026_fits_in_four_weeks_from_sunday() {
        // 1 Feb 2026 is a Sunday; February 2026 has 28 days.
        assert_eq!(month_grid(d(2026, 2, 10), Weekday::Sun).len(), 4);
        assert_eq!(month_grid(d(2026, 2, 10), Weekday::Mon).len(), 5);
    }

    #[test]
    fn six_week_month() {
        // 1 Aug 2026 is a Saturday; 31 Aug a Monday.
        let g = month_grid(d(2026, 8, 1), Weekday::Mon);
        assert_eq!(g.len(), 6);
        assert_eq!(g[5][0], d(2026, 8, 31));
    }

    #[test]
    fn navigation() {
        assert_eq!(navigate(d(2026, 12, 31), Nav::Days(1)), d(2027, 1, 1));
        assert_eq!(navigate(d(2026, 12, 13), Nav::Weeks(-1)), d(2026, 12, 6));
        assert_eq!(navigate(d(2026, 1, 31), Nav::Months(1)), d(2026, 2, 28));
        assert_eq!(navigate(d(2028, 1, 31), Nav::Months(1)), d(2028, 2, 29));
        assert_eq!(navigate(d(2026, 3, 31), Nav::Months(-1)), d(2026, 2, 28));
        assert_eq!(navigate(d(2028, 2, 29), Nav::Years(1)), d(2029, 2, 28));
        assert_eq!(navigate(d(2026, 12, 13), Nav::Months(12)), d(2027, 12, 13));
    }

    #[test]
    fn navigation_out_of_range_keeps_the_date() {
        assert_eq!(navigate(NaiveDate::MAX, Nav::Days(1)), NaiveDate::MAX);
        assert_eq!(navigate(NaiveDate::MIN, Nav::Weeks(-1)), NaiveDate::MIN);
        assert_eq!(navigate(d(2026, 6, 15), Nav::Years(i32::MAX)), d(2026, 6, 15));
        assert_eq!(navigate(d(2026, 6, 15), Nav::Months(i32::MIN)), d(2026, 6, 15));
    }

    #[test]
    fn options_reject_unknown_keys_and_wrong_types() {
        let t: toml::Table = toml::from_str("colour = true").unwrap();
        assert_eq!(parse_options(&t).unwrap_err().key.as_deref(), Some("colour"));
        let t: toml::Table = toml::from_str("show_agenda = \"yes\"").unwrap();
        assert_eq!(parse_options(&t).unwrap_err().key.as_deref(), Some("show_agenda"));
        let t: toml::Table = toml::from_str("week_start = 1").unwrap();
        assert_eq!(parse_options(&t).unwrap_err().key.as_deref(), Some("week_start"));
    }

    #[test]
    fn fit_cuts_with_an_ellipsis() {
        assert_eq!(fit("short", 10), "short");
        assert_eq!(fit("[ ] very long text", 10), "[ ] very …");
        assert_eq!(fit("abc", 1), "…");
        assert_eq!(fit("abc", 0), "");
    }

    // ----- widget behaviour and drawing -----

    fn fixtures() -> (SharedData, Storage) {
        let env = Env {
            home: PathBuf::from("/unused"),
            xdg_config_home: None,
            xdg_data_home: None,
        };
        (SharedData::new(), Storage::new(PathBuf::from("/unused"), env))
    }

    fn at(day: NaiveDate) -> NaiveDateTime {
        day.and_hms_opt(9, 0, 0).unwrap()
    }

    fn week_options(week_start: Weekday) -> Options {
        Options {
            week_start,
            show_agenda: true,
        }
    }

    /// A calendar that has been started on `today`.
    fn started(week_start: Weekday, today: NaiveDate) -> CalendarWidget {
        let mut w = CalendarWidget::new(week_options(week_start));
        let (mut data, storage) = fixtures();
        let mut ctx = Ctx::new(InstanceId(0), at(today), &mut data, &storage);
        w.start(&mut ctx);
        w
    }

    fn press(w: &mut CalendarWidget, key: Key, today: NaiveDate) -> KeyOutcome {
        let (mut data, storage) = fixtures();
        let mut ctx = Ctx::new(InstanceId(0), at(today), &mut data, &storage);
        w.handle_key(key, &mut ctx)
    }

    fn item(date: NaiveDate, text: &str, done: bool) -> DatedItem {
        DatedItem {
            date,
            text: text.into(),
            done,
            source: InstanceId(0),
        }
    }

    fn publish(data: &mut SharedData, items: Vec<DatedItem>) {
        data.publish_dated(InstanceId(1), items);
    }

    /// Draws into a buffer of `area`'s size, with the widget already started.
    fn render(w: &mut CalendarWidget, area: Rect, focused: bool, data: &mut SharedData, today: NaiveDate) -> Buffer {
        let storage = fixtures().1;
        let mut buf = Buffer::empty(area);
        let ctx = Ctx::new(InstanceId(0), at(today), data, &storage);
        w.draw(area, &mut buf, focused, &ctx);
        buf
    }

    /// The two characters of a day cell whose first character is at `(x, y)`.
    fn day_text(buf: &Buffer, x: u16, y: u16) -> String {
        format!("{}{}", buf[(x, y)].symbol(), buf[(x + 1, y)].symbol())
    }

    fn row_text(buf: &Buffer, y: u16) -> String {
        (0..buf.area.width).map(|x| buf[(x, y)].symbol()).collect()
    }

    // In a 20-wide area the grid starts at x = 0. Cell (row, col) is at (3 * col, 2 + row).
    // December 2026 with Monday weeks: row 0 is 30 Nov to 6 Dec, row 1 is 7 to 13 Dec.
    const TODAY: (i32, u32, u32) = (2026, 12, 13);

    #[test]
    fn today_cell_is_reversed_when_not_selected() {
        let today = d(TODAY.0, TODAY.1, TODAY.2);
        let mut w = started(Weekday::Mon, today);
        press(&mut w, Key::char('h'), today); // selected moves to 12 Dec
        let mut data = SharedData::new();
        let buf = render(&mut w, Rect::new(0, 0, 20, 12), true, &mut data, today);
        let cell = &buf[(18, 3)];
        assert_eq!(day_text(&buf, 18, 3), "13");
        assert!(cell.modifier.contains(Modifier::REVERSED));
    }

    #[test]
    fn selected_today_is_black_on_yellow_and_bold() {
        let today = d(TODAY.0, TODAY.1, TODAY.2);
        let mut w = started(Weekday::Mon, today);
        let mut data = SharedData::new();
        let buf = render(&mut w, Rect::new(0, 0, 20, 12), true, &mut data, today);
        let cell = &buf[(18, 3)];
        assert_eq!(cell.fg, Color::Black);
        assert_eq!(cell.bg, Color::Yellow);
        assert!(cell.modifier.contains(Modifier::BOLD));
        assert!(!cell.modifier.contains(Modifier::REVERSED));
    }

    #[test]
    fn selected_day_is_bold_when_unfocused() {
        let today = d(TODAY.0, TODAY.1, TODAY.2);
        let mut w = started(Weekday::Mon, today);
        press(&mut w, Key::char('h'), today); // selected 12 Dec, not today
        let mut data = SharedData::new();
        let buf = render(&mut w, Rect::new(0, 0, 20, 12), false, &mut data, today);
        let cell = &buf[(15, 3)];
        assert_eq!(day_text(&buf, 15, 3), "12");
        assert!(cell.modifier.contains(Modifier::BOLD));
        assert_ne!(cell.bg, Color::Yellow);
    }

    #[test]
    fn published_item_day_is_underlined() {
        let today = d(TODAY.0, TODAY.1, TODAY.2);
        let mut w = started(Weekday::Mon, today);
        let mut data = SharedData::new();
        publish(&mut data, vec![item(d(2026, 12, 20), "future", false)]);
        let buf = render(&mut w, Rect::new(0, 0, 20, 12), false, &mut data, today);
        let cell = &buf[(18, 4)];
        assert_eq!(day_text(&buf, 18, 4), "20");
        assert!(cell.modifier.contains(Modifier::UNDERLINED));
        assert_ne!(cell.fg, Color::Red);
    }

    #[test]
    fn overdue_open_item_turns_its_day_red() {
        let today = d(TODAY.0, TODAY.1, TODAY.2);
        let mut w = started(Weekday::Mon, today);
        let mut data = SharedData::new();
        publish(&mut data, vec![item(d(2026, 12, 10), "late", false)]);
        let buf = render(&mut w, Rect::new(0, 0, 20, 12), false, &mut data, today);
        let cell = &buf[(9, 3)];
        assert_eq!(day_text(&buf, 9, 3), "10");
        assert_eq!(cell.fg, Color::Red);
        assert!(cell.modifier.contains(Modifier::UNDERLINED));
    }

    #[test]
    fn done_item_in_the_past_is_not_red() {
        let today = d(TODAY.0, TODAY.1, TODAY.2);
        let mut w = started(Weekday::Mon, today);
        let mut data = SharedData::new();
        publish(&mut data, vec![item(d(2026, 12, 10), "finished", true)]);
        let buf = render(&mut w, Rect::new(0, 0, 20, 12), false, &mut data, today);
        let cell = &buf[(9, 3)];
        assert_ne!(cell.fg, Color::Red);
        assert!(cell.modifier.contains(Modifier::UNDERLINED));
    }

    #[test]
    fn agenda_lists_the_selected_days_items() {
        let today = d(TODAY.0, TODAY.1, TODAY.2);
        let mut w = started(Weekday::Mon, today); // selected is today, Sun 13 Dec
        let mut data = SharedData::new();
        publish(
            &mut data,
            vec![
                item(today, "pay rent", false),
                item(today, "call", true),
                item(d(2026, 12, 14), "other", false),
            ],
        );
        let buf = render(&mut w, Rect::new(0, 0, 20, 12), true, &mut data, today);
        // Grid is 7 rows (heading, labels, 5 weeks); row 7 is blank, row 8 the heading.
        assert_eq!(row_text(&buf, 8).trim_end(), "Sun 13 Dec");
        assert_eq!(row_text(&buf, 9).trim_end(), "[ ] pay rent");
        assert_eq!(row_text(&buf, 10).trim_end(), "[x] call");
        assert!(!row_text(&buf, 11).contains("other"));
    }

    #[test]
    fn agenda_says_nothing_due_when_empty() {
        let today = d(TODAY.0, TODAY.1, TODAY.2);
        let mut w = started(Weekday::Mon, today);
        let mut data = SharedData::new();
        let buf = render(&mut w, Rect::new(0, 0, 20, 12), true, &mut data, today);
        assert_eq!(row_text(&buf, 9).trim_end(), "Nothing due");
    }

    #[test]
    fn agenda_with_too_many_items_ends_with_more() {
        let today = d(TODAY.0, TODAY.1, TODAY.2);
        let mut w = started(Weekday::Mon, today);
        let mut data = SharedData::new();
        publish(
            &mut data,
            vec![
                item(today, "a", false),
                item(today, "b", false),
                item(today, "c", false),
            ],
        );
        // Height 10: 7 grid rows, so 3 rows are left: blank, heading, one item row.
        let buf = render(&mut w, Rect::new(0, 0, 20, 10), true, &mut data, today);
        assert_eq!(row_text(&buf, 9).trim_end(), "+3 more");
    }

    #[test]
    fn agenda_is_hidden_without_room_or_when_off() {
        let today = d(TODAY.0, TODAY.1, TODAY.2);
        let mut w = started(Weekday::Mon, today);
        let mut data = SharedData::new();
        // Height 9: only 2 rows under the grid.
        let buf = render(&mut w, Rect::new(0, 0, 20, 9), true, &mut data, today);
        assert!(!row_text(&buf, 8).contains("Sun"));

        let mut off = CalendarWidget::new(Options {
            week_start: Weekday::Mon,
            show_agenda: false,
        });
        let (mut data, storage) = fixtures();
        off.start(&mut Ctx::new(InstanceId(0), at(today), &mut data, &storage));
        let buf = render(&mut off, Rect::new(0, 0, 20, 12), true, &mut data, today);
        assert!(!row_text(&buf, 8).contains("Sun"));
    }

    #[test]
    fn sunday_week_start_puts_su_first() {
        let today = d(TODAY.0, TODAY.1, TODAY.2);
        let mut w = started(Weekday::Sun, today);
        let mut data = SharedData::new();
        let buf = render(&mut w, Rect::new(0, 0, 20, 12), false, &mut data, today);
        assert_eq!(row_text(&buf, 1).trim_end(), "Su Mo Tu We Th Fr Sa");
        assert_eq!(row_text(&buf, 0).trim_end(), "   December 2026");
    }

    #[test]
    fn keys_move_the_selection_and_t_goes_to_today() {
        let today = d(TODAY.0, TODAY.1, TODAY.2);
        let mut w = started(Weekday::Mon, today);
        let sel = |w: &CalendarWidget| w.selected;
        assert_eq!(press(&mut w, Key::char('h'), today), KeyOutcome::Used);
        assert_eq!(sel(&w), d(2026, 12, 12));
        press(&mut w, Key::new(KeyCode::Right), today);
        press(&mut w, Key::char('k'), today);
        assert_eq!(sel(&w), d(2026, 12, 6));
        press(&mut w, Key::char(']'), today);
        assert_eq!(sel(&w), d(2027, 1, 6));
        press(&mut w, Key::char('{'), today);
        assert_eq!(sel(&w), d(2026, 1, 6));
        press(&mut w, Key::char('t'), today);
        assert_eq!(sel(&w), today);
    }

    #[test]
    fn other_keys_are_not_used() {
        let today = d(TODAY.0, TODAY.1, TODAY.2);
        let mut w = started(Weekday::Mon, today);
        assert_eq!(press(&mut w, Key::char('x'), today), KeyOutcome::NotUsed);
        assert_eq!(press(&mut w, Key::ctrl('h'), today), KeyOutcome::NotUsed);
        assert_eq!(press(&mut w, Key::alt(KeyCode::Char('l')), today), KeyOutcome::NotUsed);
        assert_eq!(w.selected, today);
    }

    #[test]
    fn tick_moves_selection_along_when_it_was_on_the_old_today() {
        let today = d(TODAY.0, TODAY.1, TODAY.2);
        let mut w = started(Weekday::Mon, today);
        let (mut data, storage) = fixtures();
        let tomorrow = d(2026, 12, 14);
        w.tick(&mut Ctx::new(InstanceId(0), at(tomorrow), &mut data, &storage));
        assert_eq!((w.today, w.selected), (tomorrow, tomorrow));

        // A selection elsewhere stays where it is.
        let mut w = started(Weekday::Mon, today);
        press(&mut w, Key::char('h'), today);
        w.tick(&mut Ctx::new(InstanceId(0), at(tomorrow), &mut data, &storage));
        assert_eq!((w.today, w.selected), (tomorrow, d(2026, 12, 12)));
    }

    #[test]
    fn title_and_min_size() {
        let w = started(Weekday::Mon, d(2026, 12, 13));
        assert_eq!(w.title(), "Calendar");
        assert_eq!(w.min_size(), MinSize { width: 20, height: 8 });
    }
}
