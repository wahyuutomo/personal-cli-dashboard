//! Calendar widget (SWDD-009, SYSARCH-011, ADR-006). Widget type `calendar`. Stores no data.

use chrono::{NaiveDate, Weekday};
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;

use crate::event::Key;
use crate::widget::{Ctx, KeyHelp, KeyOutcome, MinSize, OptionsError, Widget};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Options {
    /// `week_start`: `"monday"` (default) or `"sunday"`.
    pub week_start: Weekday,
    /// `show_agenda`: list the selected day's items under the grid. Default `true`.
    pub show_agenda: bool,
}

/// Unknown keys, wrong types and other weekday names are errors.
pub fn parse_options(table: &toml::Table) -> Result<Options, OptionsError> {
    todo!("SWDD-009")
}

pub fn construct(table: &toml::Table) -> Result<Box<dyn Widget>, OptionsError> {
    Ok(Box::new(CalendarWidget::new(parse_options(table)?)))
}

/// The weeks to show for the month containing `month`: every week (7 dates starting on
/// `week_start`) that contains at least one day of that month. 4 to 6 rows.
pub fn month_grid(month: NaiveDate, week_start: Weekday) -> Vec<[NaiveDate; 7]> {
    todo!("SWDD-009")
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
    todo!("SWDD-009")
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
}

impl CalendarWidget {
    pub fn new(options: Options) -> Self {
        Self { options }
    }
}

impl Widget for CalendarWidget {
    fn title(&self) -> String {
        todo!("SWDD-009")
    }

    fn start(&mut self, ctx: &mut Ctx) {
        todo!("SWDD-009")
    }

    fn draw(&mut self, area: Rect, buf: &mut Buffer, focused: bool, ctx: &Ctx) {
        todo!("SWDD-009")
    }

    fn handle_key(&mut self, key: Key, ctx: &mut Ctx) -> KeyOutcome {
        todo!("SWDD-009")
    }

    fn tick(&mut self, ctx: &mut Ctx) {
        todo!("SWDD-009")
    }

    /// 7 columns × 2 chars + 6 gaps = 20 wide; month heading + weekday row + 6 weeks = 8 high.
    fn min_size(&self) -> MinSize {
        MinSize { width: 20, height: 8 }
    }

    fn key_help(&self) -> &'static [KeyHelp] {
        KEY_HELP
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(y: i32, m: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, day).unwrap()
    }

    #[test]
    #[ignore = "SWDD-009: not implemented"]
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
    #[ignore = "SWDD-009: not implemented"]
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
    #[ignore = "SWDD-009: not implemented"]
    fn february_2026_fits_in_four_weeks_from_sunday() {
        // 1 Feb 2026 is a Sunday; February 2026 has 28 days.
        assert_eq!(month_grid(d(2026, 2, 10), Weekday::Sun).len(), 4);
        assert_eq!(month_grid(d(2026, 2, 10), Weekday::Mon).len(), 5);
    }

    #[test]
    #[ignore = "SWDD-009: not implemented"]
    fn six_week_month() {
        // 1 Aug 2026 is a Saturday; 31 Aug a Monday.
        let g = month_grid(d(2026, 8, 1), Weekday::Mon);
        assert_eq!(g.len(), 6);
        assert_eq!(g[5][0], d(2026, 8, 31));
    }

    #[test]
    #[ignore = "SWDD-009: not implemented"]
    fn navigation() {
        assert_eq!(navigate(d(2026, 12, 31), Nav::Days(1)), d(2027, 1, 1));
        assert_eq!(navigate(d(2026, 12, 13), Nav::Weeks(-1)), d(2026, 12, 6));
        assert_eq!(navigate(d(2026, 1, 31), Nav::Months(1)), d(2026, 2, 28));
        assert_eq!(navigate(d(2028, 1, 31), Nav::Months(1)), d(2028, 2, 29));
        assert_eq!(navigate(d(2026, 3, 31), Nav::Months(-1)), d(2026, 2, 28));
        assert_eq!(navigate(d(2028, 2, 29), Nav::Years(1)), d(2029, 2, 28));
        assert_eq!(navigate(d(2026, 12, 13), Nav::Months(12)), d(2027, 12, 13));
    }
}
