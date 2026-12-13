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
---

# Todos widget

Widget type `todos`. Options: `file` and `show_completed`.

- **Model:** the file is kept as a list of lines. Each line is either a *task* (done flag, text, optional due date) or *other* (any other text, stored exactly as read). Saving writes the lines back in order, so headings, blank lines and comments come through unchanged.
- **Parser:** a task line matches `- [ ] ` or `- [x] ` (`*` bullets and `[X]` are also accepted). The first `due:YYYY-MM-DD` token is the due date and stays in the text. Parsing and writing are pure functions so round trips can be unit-tested.
- **Due date entry:** `due:today` and `due:tomorrow` are replaced with real dates before saving. An invalid date keeps the text input open with an error (SYSARCH-007).
- **Edits:** every change (add, edit, toggle, delete, reorder) changes the model, then saves through the safe write (SYSARCH-009), then publishes the dated todos (SYSARCH-008). If the save fails, the widget shows an error and keeps the change in memory so it can be retried.
- **Outside changes:** checked on `tick`. When the file has changed, it is parsed again and the same todo is selected again, matched by text, or by position if no text matches.
- **Display:** shows the open and total counts in the title, scrolls to keep the selection visible, cuts text to fit using display width (unicode-width), dims and strikes through done todos, and colours overdue todos red and todos due today yellow. *Today* comes from `ctx`.
- **Unreadable file:** the widget goes read-only and shows the error. Editing stays disabled until a later `tick` reads the file successfully.
