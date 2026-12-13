---
id: "SYSREQ-015"
type: "system_requirement"
name: "Text input"
description: "Text input"
specification: "The system SHALL provide single-line text input for widgets that, while open, receives every key except Ctrl-C, confirms on Enter, cancels on Esc, supports Left, Right, Backspace, Ctrl-A, Ctrl-E and Ctrl-U, and rejects input that is empty or only whitespace."
derives_from:
  - "SCEN-008"
  - "SCEN-011"
  - "SCEN-020"
  - "SCEN-024"
depends_on:
  - "SYSREQ-012"
---

# Text input

The system SHALL provide single-line text input for widgets that, while open, receives every key except Ctrl-C, confirms on Enter, cancels on Esc, supports Left, Right, Backspace, Ctrl-A, Ctrl-E and Ctrl-U, and rejects input that is empty or only whitespace.
