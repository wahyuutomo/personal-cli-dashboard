//! Todo schedule and views (SWDD-011, SWREQ-016). Pure: no I/O, no clock.

use chrono::{Datelike, Days, Months, NaiveDate, NaiveDateTime, Timelike, Weekday};

use super::model::{Due, Line, Repeat, Task, TodoFile};

/// Upper bound on the steps `next_occurrence` takes (SWDD-011).
const MAX_STEPS: u32 = 100_000;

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
        match s {
            "today" => Some(Self::Today),
            "7d" => Some(Self::Week),
            "30d" => Some(Self::Month),
            "all" => Some(Self::All),
            _ => None,
        }
    }

    /// `today`, `7 days`, `30 days`, `all`.
    pub fn label(self) -> &'static str {
        match self {
            Self::Today => "today",
            Self::Week => "7 days",
            Self::Month => "30 days",
            Self::All => "all",
        }
    }

    /// Today → Week → Month → All → Today.
    pub fn next(self) -> Self {
        match self {
            Self::Today => Self::Week,
            Self::Week => Self::Month,
            Self::Month => Self::All,
            Self::All => Self::Today,
        }
    }

    /// Last date in the period; `None` for `All`.
    pub fn end(self, today: NaiveDate) -> Option<NaiveDate> {
        match self {
            Self::Today => Some(today),
            Self::Week => add_days(today, 6),
            Self::Month => add_days(today, 29),
            Self::All => None,
        }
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

/// `date` moved by `n` days (negative goes back); `None` if chrono cannot represent it.
fn add_days(date: NaiveDate, n: i64) -> Option<NaiveDate> {
    let days = Days::new(n.unsigned_abs());
    if n >= 0 {
        date.checked_add_days(days)
    } else {
        date.checked_sub_days(days)
    }
}

pub fn truncate_to_minute(dt: NaiveDateTime) -> NaiveDateTime {
    dt.with_second(0).and_then(|d| d.with_nanosecond(0)).unwrap_or(dt)
}

pub fn status(task: &Task, now: NaiveDateTime) -> Status {
    if task.done {
        return Status::Done;
    }
    let Some(due) = task.due else {
        return Status::Unscheduled;
    };
    if due.datetime().is_some_and(|dt| dt <= now) {
        return Status::DueNow;
    }
    let today = now.date();
    if due.date < today {
        Status::Overdue
    } else if due.date == today {
        Status::Today
    } else {
        Status::Upcoming
    }
}

/// Number of `DueNow` tasks.
pub fn attention_count(file: &TodoFile, now: NaiveDateTime) -> usize {
    file.lines
        .iter()
        .filter(|line| matches!(line, Line::Task(t) if status(t, now) == Status::DueNow))
        .count()
}

/// First repeat strictly after `now` (timed) or today (dated), at least one step.
pub fn next_occurrence(due: Due, repeat: Repeat, now: NaiveDateTime) -> Option<Due> {
    let today = now.date();
    // Timed occurrences are compared with `now`, dated ones with today.
    let later = |date: NaiveDate| {
        let occurrence = Due { date, time: due.time };
        match occurrence.datetime() {
            Some(dt) => dt > now,
            None => date > today,
        }
    };
    let found = |date: NaiveDate| Due { date, time: due.time };
    match repeat {
        Repeat::Day | Repeat::Week => {
            let step: i64 = if repeat == Repeat::Day { 1 } else { 7 };
            let gap = (today - due.date).num_days();
            let first = (gap / step).max(1);
            for k in (first..).take(MAX_STEPS as usize) {
                let date = add_days(due.date, k * step)?;
                if later(date) {
                    return Some(found(date));
                }
            }
            None
        }
        Repeat::Weekday => {
            let mut date = due.date;
            for _ in 0..MAX_STEPS {
                date = date.checked_add_days(Days::new(1))?;
                if matches!(date.weekday(), Weekday::Sat | Weekday::Sun) {
                    continue;
                }
                if later(date) {
                    return Some(found(date));
                }
            }
            None
        }
        Repeat::Month | Repeat::Year => {
            let months_per_step: u32 = if repeat == Repeat::Month { 1 } else { 12 };
            for k in 1..=MAX_STEPS {
                // Always counted from the original date, so the 31st does not drift.
                let date = due.date.checked_add_months(Months::new(k * months_per_step))?;
                if later(date) {
                    return Some(found(date));
                }
            }
            None
        }
    }
}

/// Non-empty groups in display order (SWDD-011).
pub fn build_view(file: &TodoFile, now: NaiveDateTime, period: Period, show_done: bool) -> Vec<Group> {
    let today = now.date();
    let end = period.end(today);
    let mut overdue: Vec<(Due, usize)> = Vec::new();
    let mut scheduled: Vec<(Due, usize)> = Vec::new();
    let mut unscheduled: Vec<usize> = Vec::new();
    let mut done: Vec<usize> = Vec::new();
    for (idx, line) in file.lines.iter().enumerate() {
        let Line::Task(task) = line else {
            continue;
        };
        match (task.done, task.due) {
            (false, None) => unscheduled.push(idx),
            (false, Some(due)) if due.date < today => overdue.push((due, idx)),
            (false, Some(due)) if end.is_none_or(|e| due.date <= e) => scheduled.push((due, idx)),
            (true, due) if show_done && due.is_none_or(|due| end.is_none_or(|e| due.date <= e)) => done.push(idx),
            _ => {}
        }
    }
    let sort_key = |(due, idx): &(Due, usize)| (due.date, due.time, *idx);
    overdue.sort_by_key(sort_key);
    scheduled.sort_by_key(sort_key);

    let mut groups = Vec::new();
    push_group(
        &mut groups,
        GroupKind::Overdue,
        overdue.iter().map(|&(_, i)| i).collect(),
    );
    match period {
        Period::Today | Period::Week => {
            for day in scheduled.chunk_by(|a, b| a.0.date == b.0.date) {
                let kind = GroupKind::Day(day[0].0.date);
                push_group(&mut groups, kind, day.iter().map(|&(_, i)| i).collect());
            }
        }
        Period::Month => {
            for i in 0..5 {
                let (Some(start), Some(last)) = (add_days(today, 7 * i), add_days(today, 7 * i + 6)) else {
                    continue;
                };
                let last = end.map_or(last, |e| last.min(e));
                let lines = scheduled
                    .iter()
                    .filter(|(due, _)| due.date >= start && due.date <= last)
                    .map(|&(_, i)| i)
                    .collect();
                push_group(&mut groups, GroupKind::Span(start, last), lines);
            }
        }
        Period::All => {
            push_group(
                &mut groups,
                GroupKind::Scheduled,
                scheduled.iter().map(|&(_, i)| i).collect(),
            );
        }
    }
    push_group(&mut groups, GroupKind::Unscheduled, unscheduled);
    push_group(&mut groups, GroupKind::Done, done);
    groups
}

fn push_group(groups: &mut Vec<Group>, kind: GroupKind, lines: Vec<usize>) {
    if !lines.is_empty() {
        groups.push(Group { kind, lines });
    }
}

pub fn heading(kind: GroupKind, today: NaiveDate) -> String {
    match kind {
        GroupKind::Overdue => "Overdue".to_string(),
        GroupKind::Scheduled => "Scheduled".to_string(),
        GroupKind::Unscheduled => "Unscheduled".to_string(),
        GroupKind::Done => "Done".to_string(),
        GroupKind::Day(day) => {
            if day == today {
                "Today".to_string()
            } else if add_days(today, 1) == Some(day) {
                "Tomorrow".to_string()
            } else {
                day.format("%a %-d %b").to_string()
            }
        }
        GroupKind::Span(first, last) => format!("{} – {}", first.format("%-d %b"), last.format("%-d %b")),
    }
}

pub fn format_when(due: Due, today: NaiveDate) -> String {
    let day = due.date;
    let date_part = if day == today {
        "today".to_string()
    } else if add_days(today, 1) == Some(day) {
        "tomorrow".to_string()
    } else if add_days(today, -1) == Some(day) {
        "yesterday".to_string()
    } else if day.year() == today.year() {
        day.format("%a %-d %b").to_string()
    } else {
        day.format("%Y-%m-%d").to_string()
    };
    match due.time {
        Some(time) => format!("{date_part} {}", time.format("%H:%M")),
        None => date_part,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::widgets::todos::model::parse;
    use chrono::NaiveTime;

    fn d(y: i32, m: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, day).unwrap()
    }

    fn at(y: i32, m: u32, day: u32, h: u32, min: u32, s: u32) -> NaiveDateTime {
        d(y, m, day).and_hms_opt(h, min, s).unwrap()
    }

    fn now() -> NaiveDateTime {
        at(2026, 12, 13, 12, 0, 0)
    }

    fn timed(date: NaiveDate, h: u32, min: u32) -> Due {
        Due {
            date,
            time: Some(NaiveTime::from_hms_opt(h, min, 0).unwrap()),
        }
    }

    /// SWDD-011 view vector.
    const VIEW: &str = "# Todos\n\
        - [ ] Fix bike\n\
        - [ ] Send invoice due:2026-12-12\n\
        - [ ] Call dentist due:2026-12-14T09:30\n\
        - [ ] Buy stamps due:2026-12-14\n\
        - [x] Pay rent due:2026-12-01\n\
        - [ ] Stand-up due:2026-12-13T09:00\n\
        - [ ] Dinner due:2026-12-24T18:00\n\
        - [ ] Water plants\n\
        - [ ] Renew passport due:2027-02-01\n\
        - [ ] Lunch due:2026-12-13T13:00\n\
        - [x] Old chore\n";

    fn view(period: Period, show_done: bool) -> Vec<(GroupKind, Vec<usize>)> {
        let file = parse(VIEW);
        build_view(&file, now(), period, show_done)
            .into_iter()
            .map(|g| (g.kind, g.lines))
            .collect()
    }

    fn task_at(file: &TodoFile, idx: usize) -> &Task {
        match &file.lines[idx] {
            Line::Task(t) => t,
            Line::Other(o) => panic!("expected task at {idx}, got {o:?}"),
        }
    }

    #[test]
    fn truncate_drops_seconds() {
        assert_eq!(
            truncate_to_minute(at(2026, 12, 13, 12, 0, 30)),
            at(2026, 12, 13, 12, 0, 0)
        );
    }

    #[test]
    fn period_parse_label_next_end() {
        assert_eq!(Period::parse("today"), Some(Period::Today));
        assert_eq!(Period::parse("7d"), Some(Period::Week));
        assert_eq!(Period::parse("30d"), Some(Period::Month));
        assert_eq!(Period::parse("all"), Some(Period::All));
        assert_eq!(Period::parse("week"), None);

        assert_eq!(Period::Today.label(), "today");
        assert_eq!(Period::Week.label(), "7 days");
        assert_eq!(Period::Month.label(), "30 days");
        assert_eq!(Period::All.label(), "all");

        assert_eq!(Period::Today.next(), Period::Week);
        assert_eq!(Period::Week.next(), Period::Month);
        assert_eq!(Period::Month.next(), Period::All);
        assert_eq!(Period::All.next(), Period::Today);

        let today = d(2026, 12, 13);
        assert_eq!(Period::Today.end(today), Some(d(2026, 12, 13)));
        assert_eq!(Period::Week.end(today), Some(d(2026, 12, 19)));
        assert_eq!(Period::Month.end(today), Some(d(2027, 1, 11)));
        assert_eq!(Period::All.end(today), None);
    }

    #[test]
    fn status_of_view_vector() {
        let file = parse(VIEW);
        let s = |i| status(task_at(&file, i), now());
        assert_eq!(s(2), Status::Overdue);
        assert_eq!(s(6), Status::DueNow);
        assert_eq!(s(10), Status::Today);
        assert_eq!(s(4), Status::Upcoming);
        assert_eq!(s(3), Status::Upcoming);
        assert_eq!(s(1), Status::Unscheduled);
        assert_eq!(s(5), Status::Done);
        assert_eq!(s(11), Status::Done);
    }

    #[test]
    fn status_of_timed_and_dated_on_earlier_days_and_at_now() {
        let open = |text: &str| Task::new(text);
        // A timed todo from an earlier day that is still open is due now; a dated one is overdue.
        assert_eq!(status(&open("x due:2026-12-12T09:00"), now()), Status::DueNow);
        assert_eq!(status(&open("x due:2026-12-12"), now()), Status::Overdue);
        // Exactly at `now` counts as due.
        assert_eq!(status(&open("x due:2026-12-13T12:00"), now()), Status::DueNow);
        assert_eq!(status(&open("x due:2026-12-13T12:01"), now()), Status::Today);
    }

    #[test]
    fn attention_count_of_view_vector() {
        assert_eq!(attention_count(&parse(VIEW), now()), 1);
        assert_eq!(attention_count(&parse("- [ ] none\n"), now()), 0);
    }

    #[test]
    fn next_occurrence_table() {
        let cases = [
            (
                timed(d(2026, 12, 10), 9, 0),
                Repeat::Day,
                at(2026, 12, 13, 12, 0, 0),
                timed(d(2026, 12, 14), 9, 0),
            ),
            (
                Due::date(d(2026, 12, 1)),
                Repeat::Month,
                at(2026, 12, 3, 10, 0, 0),
                Due::date(d(2027, 1, 1)),
            ),
            (
                Due::date(d(2026, 12, 20)),
                Repeat::Day,
                at(2026, 12, 13, 12, 0, 0),
                Due::date(d(2026, 12, 21)),
            ),
            (
                timed(d(2026, 12, 6), 9, 0),
                Repeat::Week,
                at(2026, 12, 13, 9, 0, 0),
                timed(d(2026, 12, 20), 9, 0),
            ),
            (
                timed(d(2026, 12, 11), 9, 0),
                Repeat::Weekday,
                at(2026, 12, 11, 9, 5, 0),
                timed(d(2026, 12, 14), 9, 0),
            ),
            (
                Due::date(d(2027, 1, 31)),
                Repeat::Month,
                at(2027, 3, 15, 12, 0, 0),
                Due::date(d(2027, 3, 31)),
            ),
            (
                timed(d(2028, 2, 29), 8, 0),
                Repeat::Year,
                at(2028, 3, 1, 0, 0, 0),
                timed(d(2029, 2, 28), 8, 0),
            ),
        ];
        for (due, repeat, now, expected) in cases {
            assert_eq!(
                next_occurrence(due, repeat, now),
                Some(expected),
                "{due:?} {repeat:?} {now}"
            );
        }
    }

    #[test]
    fn next_occurrence_takes_at_least_one_step() {
        // Due in the future: the first step after it, not the due date itself.
        assert_eq!(
            next_occurrence(Due::date(d(2026, 12, 20)), Repeat::Week, at(2026, 12, 13, 0, 0, 0)),
            Some(Due::date(d(2026, 12, 27)))
        );
        // A weekday due on a Saturday moves to Monday.
        assert_eq!(
            next_occurrence(Due::date(d(2026, 12, 12)), Repeat::Weekday, at(2026, 12, 13, 0, 0, 0)),
            Some(Due::date(d(2026, 12, 14)))
        );
    }

    #[test]
    fn next_occurrence_overflow_is_none() {
        assert_eq!(
            next_occurrence(Due::date(NaiveDate::MAX), Repeat::Day, at(2026, 12, 13, 0, 0, 0)),
            None
        );
    }

    #[test]
    fn build_view_today() {
        assert_eq!(
            view(Period::Today, false),
            vec![
                (GroupKind::Overdue, vec![2]),
                (GroupKind::Day(d(2026, 12, 13)), vec![6, 10]),
                (GroupKind::Unscheduled, vec![1, 8]),
            ]
        );
    }

    #[test]
    fn build_view_week() {
        assert_eq!(
            view(Period::Week, false),
            vec![
                (GroupKind::Overdue, vec![2]),
                (GroupKind::Day(d(2026, 12, 13)), vec![6, 10]),
                (GroupKind::Day(d(2026, 12, 14)), vec![4, 3]),
                (GroupKind::Unscheduled, vec![1, 8]),
            ]
        );
    }

    #[test]
    fn build_view_month() {
        assert_eq!(
            view(Period::Month, false),
            vec![
                (GroupKind::Overdue, vec![2]),
                (GroupKind::Span(d(2026, 12, 13), d(2026, 12, 19)), vec![6, 10, 4, 3]),
                (GroupKind::Span(d(2026, 12, 20), d(2026, 12, 26)), vec![7]),
                (GroupKind::Unscheduled, vec![1, 8]),
            ]
        );
    }

    #[test]
    fn build_view_all() {
        assert_eq!(
            view(Period::All, false),
            vec![
                (GroupKind::Overdue, vec![2]),
                (GroupKind::Scheduled, vec![6, 10, 4, 3, 7, 9]),
                (GroupKind::Unscheduled, vec![1, 8]),
            ]
        );
    }

    #[test]
    fn build_view_week_with_done() {
        assert_eq!(
            view(Period::Week, true),
            vec![
                (GroupKind::Overdue, vec![2]),
                (GroupKind::Day(d(2026, 12, 13)), vec![6, 10]),
                (GroupKind::Day(d(2026, 12, 14)), vec![4, 3]),
                (GroupKind::Unscheduled, vec![1, 8]),
                (GroupKind::Done, vec![5, 11]),
            ]
        );
    }

    #[test]
    fn build_view_leaves_out_empty_groups() {
        let file = parse("- [ ] only\n");
        let groups = build_view(&file, now(), Period::All, true);
        assert_eq!(groups.len(), 1);
        assert_eq!(groups[0].kind, GroupKind::Unscheduled);
    }

    #[test]
    fn heading_table() {
        let today = d(2026, 12, 13);
        assert_eq!(heading(GroupKind::Overdue, today), "Overdue");
        assert_eq!(heading(GroupKind::Scheduled, today), "Scheduled");
        assert_eq!(heading(GroupKind::Unscheduled, today), "Unscheduled");
        assert_eq!(heading(GroupKind::Done, today), "Done");
        assert_eq!(heading(GroupKind::Day(d(2026, 12, 13)), today), "Today");
        assert_eq!(heading(GroupKind::Day(d(2026, 12, 14)), today), "Tomorrow");
        assert_eq!(heading(GroupKind::Day(d(2026, 12, 15)), today), "Tue 15 Dec");
        assert_eq!(
            heading(GroupKind::Span(d(2026, 12, 13), d(2026, 12, 19)), today),
            "13 Dec – 19 Dec"
        );
    }

    #[test]
    fn format_when_table() {
        let today = d(2026, 12, 13);
        let cases = [
            (timed(d(2026, 12, 13), 9, 30), "today 09:30"),
            (Due::date(d(2026, 12, 14)), "tomorrow"),
            (timed(d(2026, 12, 12), 18, 0), "yesterday 18:00"),
            (timed(d(2026, 12, 24), 18, 0), "Thu 24 Dec 18:00"),
            (Due::date(d(2026, 3, 1)), "Sun 1 Mar"),
            (timed(d(2027, 1, 5), 7, 15), "2027-01-05 07:15"),
        ];
        for (due, expected) in cases {
            assert_eq!(format_when(due, today), expected);
        }
    }
}
