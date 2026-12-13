//! Todo schedule and views (SWDD-011, SWREQ-016). Pure: no I/O, no clock.

use chrono::{NaiveDate, NaiveDateTime};

use super::model::{Due, Repeat, Task, TodoFile};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Done,
    Unscheduled,
    DueNow,
    Overdue,
    Today,
    Upcoming,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Period {
    Today,
    /// The next 7 days, today included.
    Week,
    /// The next 30 days, today included.
    Month,
    All,
}

impl Period {
    /// `"today"`, `"7d"`, `"30d"`, `"all"`.
    pub fn parse(s: &str) -> Option<Self> {
        todo!("WP-J")
    }

    /// `today`, `7 days`, `30 days`, `all`.
    pub fn label(self) -> &'static str {
        todo!("WP-J")
    }

    /// Today → Week → Month → All → Today.
    pub fn next(self) -> Self {
        todo!("WP-J")
    }

    /// Last date in the period; `None` for `All`.
    pub fn end(self, today: NaiveDate) -> Option<NaiveDate> {
        todo!("WP-J")
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GroupKind {
    Overdue,
    Day(NaiveDate),
    Span(NaiveDate, NaiveDate),
    Scheduled,
    Unscheduled,
    Done,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Group {
    pub kind: GroupKind,
    /// Indices into `TodoFile::lines`, in display order.
    pub lines: Vec<usize>,
}

pub fn truncate_to_minute(dt: NaiveDateTime) -> NaiveDateTime {
    todo!("WP-J")
}

pub fn status(task: &Task, now: NaiveDateTime) -> Status {
    todo!("WP-J")
}

/// Number of `DueNow` tasks.
pub fn attention_count(file: &TodoFile, now: NaiveDateTime) -> usize {
    todo!("WP-J")
}

/// First repeat strictly after `now` (timed) or today (dated), at least one step.
pub fn next_occurrence(due: Due, repeat: Repeat, now: NaiveDateTime) -> Option<Due> {
    todo!("WP-J")
}

/// Non-empty groups in display order (SWDD-011).
pub fn build_view(file: &TodoFile, now: NaiveDateTime, period: Period, show_done: bool) -> Vec<Group> {
    todo!("WP-J")
}

pub fn heading(kind: GroupKind, today: NaiveDate) -> String {
    todo!("WP-J")
}

pub fn format_when(due: Due, today: NaiveDate) -> String {
    todo!("WP-J")
}
