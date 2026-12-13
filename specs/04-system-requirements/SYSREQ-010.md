---
id: "SYSREQ-010"
type: "system_requirement"
name: "Invalid configuration handling"
description: "Invalid configuration handling"
specification: "The system SHALL, when the configuration cannot be used, keep running with the last valid layout (or the default layout if there is none) and show a dismissible error naming the file, line and problem."
derives_from:
  - "SCEN-004"
depends_on:
  - "SYSREQ-004"
  - "SYSREQ-005"
---

# Invalid configuration handling

The system SHALL, when the configuration cannot be used, keep running with the last valid layout (or the default layout if there is none) and show a dismissible error naming the file, line and problem.
