---
id: "SYSARCH-010"
type: system_architecture
name: "Todos widget"
description: "Todos widget"
platform: "Rust binary (Linux, macOS)"
satisfies:
  - "SYSREQ-026"
  - "SYSREQ-027"
  - "SYSREQ-028"
  - "SYSREQ-029"
  - "SYSREQ-030"
  - "SYSREQ-031"
  - "SYSREQ-032"
  - "SYSREQ-033"
  - "SYSREQ-034"
  - "SYSREQ-035"
  - "SYSREQ-036"
  - "SYSREQ-037"
  - "SYSREQ-038"
  - "SYSREQ-039"
  - "SYSREQ-040"
  - "SYSREQ-041"
  - "SYSREQ-042"
  - "SYSREQ-043"
  - "SYSREQ-044"
  - "SYSREQ-065"
  - "SYSREQ-066"
  - "SYSREQ-067"
  - "SYSREQ-068"
  - "SYSREQ-069"
  - "SYSREQ-070"
  - "SYSREQ-071"
  - "SYSREQ-072"
  - "SYSREQ-073"
  - "SYSREQ-074"
  - "SYSREQ-075"
---

# Todos widget

Widget type `todos`. Options: `file`, `show_completed`, `period` and `snooze_minutes`. A todo with no `due:` token is *unscheduled*, one with `due:YYYY-MM-DD` is *dated* (a deadline) and one with `due:YYYY-MM-DDTHH:MM` is *timed* (a reminder).

- **Model:** the file is kept as a list of lines. Each line is either a *task* (done flag, text, optional due date) or *other* (any other text, stored exactly as read). Saving writes the lines back in order, so headings, blank lines and comments come through unchanged.
- **Parser:** a task line matches `- [ ] ` or `- [x] ` (`*` bullets and `[X]` are also accepted). The first valid `due:YYYY-MM-DD` or `due:YYYY-MM-DDTHH:MM` token is the due date or time and stays in the text; so does an `every:` token. Files written before due times existed read the same. Parsing and writing are pure functions so round trips can be unit-tested.
- **Due date entry:** shortcuts (`due:today`, `due:tomorrow@9:30`, `due:+15m`, …) are replaced with full dates or times before saving. An invalid date keeps the text input open with an error (SYSARCH-007).
- **Edits:** every change (add, edit, toggle, delete, reorder) changes the model, then saves through the safe write (SYSARCH-009), then publishes the dated todos (SYSARCH-008). If the save fails, the widget shows an error and keeps the change in memory so it can be retried.
- **Outside changes:** checked on `tick`. When the file has changed, it is parsed again and the same todo is selected again, matched by text, or by position if no text matches.
- **Views (pure):** a view function takes the file, `now`, the period and the done filter, and returns the groups in display order: Overdue, the period's scheduled groups (per day for 7 days, per 7-day span for 30 days), Unscheduled, Done. Sorting is display only; the file keeps its order. `J`/`K` reorder lines only among unscheduled todos.
- **Times** are local wall-clock times to the minute (ADR-009). A timed todo is *due* when it is open and its time is at or before `ctx.now()`, checked on `tick` and at startup, so missed ones show at launch.
- **Due cue:** the widget reports its number of due timed todos to the core through the widget interface (SYSARCH-006); the core draws the border red while it is above zero. The title shows the count and due rows get a `!`. No sound.
- **Snooze and repeat:** `z` moves a due timed todo to now plus `snooze_minutes`. Completing a todo with an `every:` token moves its due date or time to the next repeat after now instead of marking it done; monthly and yearly repeats stop at the end of shorter months. Both rewrite the `due:` token in the file.
- **Display:** shows the period and the open and total counts in the title, scrolls to keep the selection visible, cuts text to fit using display width (unicode-width), dims and strikes through done todos, and colours overdue todos red and todos due today yellow. *Today* comes from `ctx`.
- **Unreadable file:** the widget goes read-only and shows the error. Editing stays disabled until a later `tick` reads the file successfully.
