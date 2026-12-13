---
id: "SYSREQ-018"
type: "system_requirement"
name: "Terminal restoration"
description: "Terminal restoration"
specification: "The system SHALL restore the terminal to its normal state (cursor visible, echo on, main screen) on every exit, including a normal quit, an error, a panic and a SIGTERM or SIGINT signal."
derives_from:
  - "SCEN-006"
---

# Terminal restoration

The system SHALL restore the terminal to its normal state (cursor visible, echo on, main screen) on every exit, including a normal quit, an error, a panic and a SIGTERM or SIGINT signal.
