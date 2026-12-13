---
id: "SWDD-009"
type: software_detailed_design
name: "Calendar widget design"
description: "Month grid, navigation, markers and agenda"
satisfies:
  - "SWREQ-013"
---

# Calendar widget design

Code (WP-F): `src/widgets/calendar/mod.rs`. Uses chrono (ADR-006).

## Pure functions

- **`month_grid(month, week_start)`:**
    1. `first` = day 1 of the month, and `last` = the month's last day.
    2. `start = first - first.weekday().days_since(week_start)`.
    3. Output weeks of 7 dates starting from `start`, while a week's first date is `<= last`.
- **`navigate`:**
    - `Days(n)` and `Weeks(n)` (= `7n` days) use `checked_add_signed(TimeDelta::days(..))`.
    - `Months(n)` uses `checked_add_months` / `checked_sub_months` with `Months::new(|n|)`; chrono already stops at the end of the target month.
    - `Years(n)` is `Months(12n)`.
    - If chrono returns `None`, keep the original date.

## State

- `today: NaiveDate`
- `selected: NaiveDate`

The month shown is always `selected`'s month.

## Behaviour

- **`start`:** set `today` and `selected` to `ctx.today()`.
- **`tick`:** if `ctx.today() != today`, move `selected` along too when it was on the old today, then update `today`.
- **Keys:**

| Key | Move |
|---|---|
| `h`/Left, `l`/Right | `Days(∓1)` |
| `k`/Up, `j`/Down | `Weeks(∓1)` |
| `[`, `]` | `Months(∓1)` |
| `{`, `}` | `Years(∓1)` |
| `t` | Go to `today` |

  Anything else returns `NotUsed`. The calendar never captures input.

## Drawing

The grid is 20 columns wide and is centred horizontally in the area.

1. **Row 0:** `December 2026`, centred and bold.
2. **Row 1:** weekday labels (`Mo Tu We Th Fr Sa Su`, or starting with `Su`), dim.
3. **Rows 2 and on:** each day as 2 right-aligned digits, with 1 space between days.
4. **Day styles:**
    - day outside the month: dim;
    - day with dated items: underlined, and red if any open item on it is before `today`;
    - `today`: reversed;
    - `selected`: black on yellow when focused, bold when not. When `selected` is `today`, use the selected style and add bold.
5. **Agenda:** shown when `show_agenda` is on and at least 3 rows are left under the grid.
    - A blank row, a heading such as `Sun 20 Dec`, then one row per item, `[ ] text` or `[x] text`, cut with `…` to fit.
    - If there are more items than rows, the last row says `+N more`. If there are none: `Nothing due`, dim.
6. **Items:** read with `ctx.data().dated_items()` each time the calendar is drawn. Group by date only the items that fall within the grid's date range.

**Title:** `Calendar`.

## Tests

The vectors in `mod.rs`, plus draw tests on a `Buffer`:
- today's cell is reversed;
- a day with a published item is underlined;
- an overdue open item turns its day red;
- the agenda lists the selected day's items;
- a Sunday week start puts `Su` first.
