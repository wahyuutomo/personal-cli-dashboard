---
id: "SYSARCH-008"
type: system_architecture
name: "Shared data store"
description: "Shared data store"
platform: "Rust binary (Linux, macOS)"
satisfies:
  - "SYSREQ-024"
  - "SYSREQ-044"
---

# Shared data store

An in-memory store that lets widgets read each other's data without depending on each other.

- Data is grouped by **kind**. V1 has one kind, *dated items*: `{ date, text, done, source }`.
- A widget **publishes** the full current list for a kind. The store saves it under the publishing widget's instance ID and replaces that widget's previous list. A widget can only publish under its own ID, so only the owner can change its data.
- A widget **reads** a kind and gets every publisher's items combined, as read-only data.
- Todos (SYSARCH-010) publishes its dated todos after every change and reload. Calendar (SYSARCH-011) reads them each time it draws. Timed todos are published on their date with their time in front of the text (`09:30 Call the dentist`). A future schedules widget can publish the same kind, and the calendar will show it without changes.
- The store lives in the application core and is passed to widgets through `ctx`. Everything runs on one thread, so no locking is needed.
- When widgets are rebuilt on reload, the store is cleared and refilled by the new widgets.
