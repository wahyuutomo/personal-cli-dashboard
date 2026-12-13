---
id: "SYSREQ-012"
type: "system_requirement"
name: "Input routing"
description: "Input routing"
specification: "The system SHALL send each key press to the focused widget first and handle it as a global key binding only if the widget does not use it."
derives_from:
  - "SCEN-003"
depends_on:
  - "SYSREQ-011"
---

# Input routing

The system SHALL send each key press to the focused widget first and handle it as a global key binding only if the widget does not use it.
