---
id: "SYSARCH-012"
type: system_architecture
name: "Notes widget"
description: "Notes widget"
platform: "Rust binary (Linux, macOS)"
satisfies:
  - "SYSREQ-052"
  - "SYSREQ-053"
  - "SYSREQ-054"
  - "SYSREQ-055"
  - "SYSREQ-056"
  - "SYSREQ-057"
  - "SYSREQ-058"
  - "SYSREQ-059"
  - "SYSREQ-060"
  - "SYSREQ-061"
  - "SYSREQ-062"
  - "SYSREQ-063"
  - "SYSREQ-064"
---

# Notes widget

Widget type `notes`. Options: `dir` and `stack_below`. The dashboard never writes note contents; only the user's editor does.

- **Index:** a list of `*.md` files directly inside the folder (no subfolders, no hidden files), each with its title and modification time, sorted newest first. It is rebuilt when the folder listing or a file's modification time changes, checked on `tick` (SYSARCH-009).
- **Preview:** reads the selected note when the selection changes or the file changes, up to the first 256 KB. Non-UTF-8 files get a cannot-preview message. A light line-based renderer makes headings bold and keeps list indentation; everything else shows as plain text.
- **Layout:** list and preview side by side, or stacked when the widget is narrower than `stack_below`.
- **Editing:** returns a *run external program* action to the core, using `$VISUAL`, then `$EDITOR`, then `vi`, split into words like a shell would. The terminal adapter (SYSARCH-003) runs it. When the program exits, the core tells the widget, which reloads the index and preview and selects the edited note. If the editor fails to start or exits with an error, the widget shows a message.
- **Create:** check the title, create an empty `<title>.md` (failing if it already exists), then edit it as above.
- **Rename:** check the title, then rename within the folder. Titles are checked by one function that rejects empty titles, `/`, NUL, a leading `.` and names already taken.
- **Delete:** move the file into `<dir>/.trash/`, adding a timestamp to the name if a file with that name is already there.
- **Filter:** a case-insensitive substring match on titles, updated as the user types in the text input (SYSARCH-007).
