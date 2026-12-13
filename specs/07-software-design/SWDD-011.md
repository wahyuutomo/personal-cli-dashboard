---
id: "SWDD-011"
type: software_detailed_design
name: "Todo schedule and views"
description: "Due dates and times, entry shortcuts, repeats, status and the grouped view, all pure"
satisfies:
  - "SWREQ-012"
  - "SWREQ-016"
---

# Todo schedule and views

Code (WP-J): changes to `src/widgets/todos/model.rs` and a new `src/widgets/todos/schedule.rs`. Both are pure: no I/O, no clock. Uses chrono (ADR-009). The line model, round trip and canonical writing in SWDD-008 *Model* stay as they are.

The vectors below use **now = 2026-12-13 12:00:30** (a Sunday), so **today = 2026-12-13**, unless a row says otherwise.

## Kinds of todo

| Kind | Token in the text | Meaning |
|---|---|---|
| Unscheduled | no valid `due:` | a plain todo |
| Dated | `due:2026-12-20` | a deadline |
| Timed | `due:2026-12-20T09:30` | a reminder: it comes due at that time |

## `model.rs`

### Types

- `pub struct Due { pub date: NaiveDate, pub time: Option<NaiveTime> }`, with `Due::date(d)`, `Due::at(dt)` (seconds dropped) and `datetime() -> Option<NaiveDateTime>` (`None` when there is no time).
- `pub enum Repeat { Day, Weekday, Week, Month, Year }`.
- `Task` gets `pub due: Option<Due>` (it was `Option<NaiveDate>`) and `pub repeat: Option<Repeat>`. `Task::new` and `set_text` set both from the text.

### Reading tokens

- **`parse_due(text) -> Option<Due>`:** the first whitespace-separated token starting with `due:` whose value is either:
    - exactly `YYYY-MM-DD` (parsed as `%Y-%m-%d`), or
    - exactly 16 characters `YYYY-MM-DDTHH:MM`, with the time parsed as `%H:%M`.
- **`parse_repeat(text) -> Option<Repeat>`:** the first token that is exactly `every:day`, `every:weekday`, `every:week`, `every:month` or `every:year`. Repeat is used only when the task also has a `due`.
- **`format_due(due)`:** `due:2026-12-20` or `due:2026-12-20T09:30`.
- **`replace_due(text, due) -> String`:** replace the token that `parse_due` picked with `format_due(due)`, keeping all other text and spacing. If there is none, append a space and the token.
- **`display_text(text) -> String`:** the whitespace-separated tokens that do not start with `due:` or `every:`, joined with single spaces.

| `parse_due` input | Result |
|---|---|
| `a due:2026-02-29` | `None` (2026 is not a leap year) |
| `a due:2028-02-29` | dated 2028-02-29 |
| `due:2026-12-01 due:2026-12-02` | dated 2026-12-01 |
| `due:bad due:2026-12-02` | dated 2026-12-02 |
| `x due:2026-12-14T09:30` | timed 2026-12-14 09:30 |
| `x due:2026-12-14T9:30`, `x due:2026-12-14T24:00` | `None` |
| `overdue:2026-12-01`, `no date` | `None` |

`replace_due("Pay  due:2026-12-01 every:month", dated 2027-01-01)` gives `Pay  due:2027-01-01 every:month`. `replace_due("Tea", timed 2026-12-13 12:10)` gives `Tea due:2026-12-13T12:10`. `display_text("Call  the dentist due:2026-12-14T09:30 every:week")` gives `Call the dentist`.

### Entry: `expand_due_shortcuts(text, now) -> Result<String, EntryError>`

This replaces the old `(text, today) -> Result<String, DueError>`. Like before, it walks the whitespace-separated tokens, keeps the original spacing, and changes only the `due:` tokens. **Every** `due:` token is checked. In the value, `D` is `today`, `tomorrow` or a real `YYYY-MM-DD`, and `T` is `H:MM` or `HH:MM` (hour 0–23 with 1 or 2 digits, `:`, minutes 00–59 with exactly 2 digits).

| Value after `due:` | Saved as |
|---|---|
| `D` | dated `D` |
| `D@T` | timed `D` at `T` |
| `YYYY-MM-DDTHH:MM` (already full) | unchanged |
| `T` | timed: today at `T` if that is after `now`, otherwise tomorrow |
| `+Nm`, `+Nh` (N is 1–5 digits, ≥ 1) | timed: `now` truncated to the minute plus N minutes or hours |
| `+Nd` | dated: today plus N days |
| anything else, or an overflow | `Err(BadDue(token))` |

After the `due:` tokens:
- any token starting with `every:` that is not one of the five repeats gives `Err(UnknownRepeat(token))`;
- a valid `every:` token in text with no `due:` token gives `Err(RepeatWithoutDue)`.

**Messages (`Display`, shown in the input):**
- `BadDue(t)`: `Invalid {t}: use due:today, due:tomorrow@9:30, due:2026-12-24, due:18:00 or due:+15m`
- `UnknownRepeat(t)`: `Unknown {t}: use every:day, every:weekday, every:week, every:month or every:year`
- `RepeatWithoutDue`: `every: needs a due: date`

| Input | Result |
|---|---|
| `Pay due:today` | `Pay due:2026-12-13` |
| `due:tomorrow Pay` | `due:2026-12-14 Pay` |
| `Party due:tomorrow` with now = 2026-12-31 08:00 | `Party due:2027-01-01` |
| `x due:2026-12-20` | `x due:2026-12-20` |
| `Call due:tomorrow@9:30` | `Call due:2026-12-14T09:30` |
| `x due:2026-12-24@18:00` | `x due:2026-12-24T18:00` |
| `x due:2026-12-24T18:00` | `x due:2026-12-24T18:00` |
| `x due:9:30` | `x due:2026-12-14T09:30` |
| `x due:18:00` | `x due:2026-12-13T18:00` |
| `x due:12:00` | `x due:2026-12-14T12:00` |
| `Tea due:+15m` | `Tea due:2026-12-13T12:15` |
| `x due:+2h` | `x due:2026-12-13T14:00` |
| `x due:+3d` | `x due:2026-12-16` |
| `a  due:today   b` | `a  due:2026-12-13   b` |
| `x due:today every:week` | `x due:2026-12-13 every:week` |
| `no date` | `no date` |
| `x due:2026-13-01`, `x due:soon`, `x due:2026-02-30`, `x due:tomorrow@25:00`, `x due:+0m`, `x due:9:5` | `BadDue` with that token |
| `x due:today every:fortnight` | `UnknownRepeat("every:fortnight")` |
| `x every:week` | `RepeatWithoutDue` |

## `schedule.rs`

- **`truncate_to_minute(dt)`:** sets seconds and nanoseconds to 0.
- **`status(task, now) -> Status`:**
    1. `Done` if done;
    2. otherwise `Unscheduled` with no due;
    3. `DueNow` if timed and `datetime <= now`;
    4. `Overdue` if `date < today`;
    5. `Today` if `date == today`;
    6. otherwise `Upcoming`.

    A timed todo from an earlier day that is still open is `DueNow`; a dated one is `Overdue`.
- **`attention_count(file, now)`:** the number of tasks whose status is `DueNow`.
- **`next_occurrence(due, repeat, now) -> Option<Due>`:** the first repeat of `due` that is strictly later, taking at least one step. Timed todos are compared with `now`, dated ones with today. The time is kept.
    - `Day`/`Week`: add `k` × 1 or 7 days, computing `k` from the difference (no day-by-day loop).
    - `Weekday`: step a day at a time, skipping Saturday and Sunday.
    - `Month`/`Year`: `checked_add_months(Months::new(k))` (`12k` for years), always counted from the original date, so the 31st stops at the end of shorter months without drifting.
    - `None` if chrono overflows or after 100 000 steps.

| `due` | repeat | now | result |
|---|---|---|---|
| 2026-12-10 09:00 | Day | 2026-12-13 12:00 | 2026-12-14 09:00 |
| 2026-12-01 (dated) | Month | 2026-12-03 10:00 | 2027-01-01 |
| 2026-12-20 (dated) | Day | 2026-12-13 12:00 | 2026-12-21 |
| 2026-12-06 09:00 | Week | 2026-12-13 09:00 | 2026-12-20 09:00 |
| 2026-12-11 09:00 (Fri) | Weekday | 2026-12-11 09:05 | 2026-12-14 09:00 |
| 2027-01-31 (dated) | Month | 2027-03-15 12:00 | 2027-03-31 |
| 2028-02-29 08:00 | Year | 2028-03-01 00:00 | 2029-02-28 08:00 |

- **`Period`:** `Today`, `Week` (the next 7 days), `Month` (the next 30 days) and `All`.
    - `parse`: `"today"`, `"7d"`, `"30d"`, `"all"`.
    - `label`: `today`, `7 days`, `30 days`, `all`.
    - `next`: Today → Week → Month → All → Today.
    - `end(today)`: today, today + 6, today + 29, or `None`.
- **`build_view(file, now, period, show_done) -> Vec<Group>`**, where `Group { kind: GroupKind, lines: Vec<usize> }` holds line indices. Empty groups are left out. Groups in order:
    1. `Overdue`: open tasks with `date < today`.
    2. Open tasks with `today <= date <= end`, grouped by period:
        - Today: `Day(today)`;
        - Week: one `Day(d)` per date;
        - Month: `Span(today + 7i, min(today + 7i + 6, end))` for i = 0..=4;
        - All: one `Scheduled` group.
    3. `Unscheduled`: open tasks with no due, in file order.
    4. `Done`, only if `show_done`: done tasks with no due or with `date <= end` (any date for All), in file order.

    Scheduled and overdue tasks are sorted by (date, has a time, time, line index). On the same day, dated tasks come before timed ones.
- **`heading(kind, today)`:**
    - `Overdue`, `Scheduled`, `Unscheduled` and `Done` use their own names.
    - `Day(d)`: `Today`, `Tomorrow`, or `%a %-d %b` (`Tue 15 Dec`).
    - `Span(a, b)`: `%-d %b – %-d %b` with an en dash (`13 Dec – 19 Dec`).
- **`format_when(due, today)`:** the date part is `today`, `tomorrow`, `yesterday`, `%a %-d %b` in the same year, or `%Y-%m-%d`. A space and `%H:%M` follow when timed. Examples: `today 09:30`, `tomorrow`, `yesterday 18:00`, `Thu 24 Dec 18:00`, `Sun 1 Mar`, `2027-01-05 07:15`.

### View vector

now = 2026-12-13 12:00:00. File lines:

| # | Line |
|---|---|
| 0 | `# Todos` |
| 1 | `- [ ] Fix bike` |
| 2 | `- [ ] Send invoice due:2026-12-12` |
| 3 | `- [ ] Call dentist due:2026-12-14T09:30` |
| 4 | `- [ ] Buy stamps due:2026-12-14` |
| 5 | `- [x] Pay rent due:2026-12-01` |
| 6 | `- [ ] Stand-up due:2026-12-13T09:00` |
| 7 | `- [ ] Dinner due:2026-12-24T18:00` |
| 8 | `- [ ] Water plants` |
| 9 | `- [ ] Renew passport due:2027-02-01` |
| 10 | `- [ ] Lunch due:2026-12-13T13:00` |
| 11 | `- [x] Old chore` |

| Period, done shown? | Groups |
|---|---|
| Today, no | Overdue [2]; Day(12-13) [6, 10]; Unscheduled [1, 8] |
| Week, no | Overdue [2]; Day(12-13) [6, 10]; Day(12-14) [4, 3]; Unscheduled [1, 8] |
| Month, no | Overdue [2]; Span(12-13, 12-19) [6, 10, 4, 3]; Span(12-20, 12-26) [7]; Unscheduled [1, 8] |
| All, no | Overdue [2]; Scheduled [6, 10, 4, 3, 7, 9]; Unscheduled [1, 8] |
| Week, yes | as Week, then Done [5, 11] |

- Statuses: 2 `Overdue`, 6 `DueNow`, 10 `Today`, 4 `Upcoming`, 1 `Unscheduled`, 5 `Done`.
- `attention_count` = 1.
- Headings: Day(12-14) → `Tomorrow`; Day(12-15) → `Tue 15 Dec`; Span(12-13, 12-19) → `13 Dec – 19 Dec`.

## Tests

Every table above goes into `model.rs` or `schedule.rs`. The existing model vectors stay, with `due` now holding a `Due`, and with the `due_shortcuts` vectors moved to the table above. Also test a round trip of a file containing timed and repeating tasks.
