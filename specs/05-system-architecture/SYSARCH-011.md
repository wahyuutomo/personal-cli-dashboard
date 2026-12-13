---
id: "SYSARCH-011"
type: system_architecture
name: "Calendar widget"
description: "Calendar widget"
platform: "Rust binary (Linux, macOS)"
satisfies:
  - "SYSREQ-045"
  - "SYSREQ-046"
  - "SYSREQ-047"
  - "SYSREQ-048"
  - "SYSREQ-049"
  - "SYSREQ-050"
  - "SYSREQ-051"
---

# Calendar widget

Widget type `calendar`. Options: `week_start` and `show_agenda`. The calendar stores no data.

- **State:** only the selected date. The month shown is always the one containing the selected date.
- **Dates:** local dates come from the system time zone through chrono (ADR-006), which handles month lengths and leap years. Moving the selection uses calendar arithmetic, so stepping a month from 31 January lands on the last day of February.
- **Grid:** a 7-column grid with 2-character day cells and one space between them, plus a heading row and a weekday row. Its minimum size (about 22 × 9) is reported through `min_size`. Weeks start on the configured day.
- **Markers:** on each draw the calendar reads the *dated items* (SYSARCH-008) and groups them by date. A day gets a marker if it has any items, and the overdue colour if any of its open items are past due.
- **Agenda:** the items for the selected date are listed under the grid if there is space and `show_agenda` is on.
- **Today:** taken from `ctx` on each `tick`. When the date changes and the selection was on the old today, the selection moves to the new today.
