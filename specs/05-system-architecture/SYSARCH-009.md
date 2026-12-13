---
id: "SYSARCH-009"
type: system_architecture
name: "Storage"
description: "Storage"
platform: "Local file system (Linux, macOS)"
satisfies:
  - "SYSREQ-022"
  - "SYSREQ-023"
  - "SYSREQ-040"
  - "SYSREQ-042"
  - "SYSREQ-064"
---

# Storage

File helpers shared by all widgets. User data stays in plain files the user can read and edit.

- **Data folder:** `$XDG_DATA_HOME/cli-dashboard/`, otherwise `~/.local/share/cli-dashboard/`, on both Linux and macOS. It is created when first needed. A widget's `file` or `dir` option overrides it, and a leading `~` is expanded.
- **Safe write:** write to a temporary file in the same folder, flush it to disk (`fsync`), then rename it over the target, using the tempfile crate (ADR-005). Rename is atomic within one file system, so readers and crashes only ever see the whole old file or the whole new one.
- **Change detection:** widgets record the modification time and size of the files they read, and compare them on each 1-second tick. This polling is cheap for one file or one folder, adds no file-watcher dependency, and behaves the same on Linux and macOS. A file the dashboard just wrote itself is recorded with its new time and size, so the dashboard does not reload its own writes.
- **Read errors** are returned to the widget, which shows them. Storage never creates or overwrites a file that already exists but could not be read.
