---
id: "SYSREQ-041"
type: "system_requirement"
name: "Keep non-task lines"
description: "Keep non-task lines"
specification: "The system SHALL leave every line of the todos file that is not a task (headings, blank lines, other text) unchanged and in place when saving."
derives_from:
  - "SCEN-015"
depends_on:
  - "SYSREQ-038"
---

# Keep non-task lines

The system SHALL leave every line of the todos file that is not a task (headings, blank lines, other text) unchanged and in place when saving.
