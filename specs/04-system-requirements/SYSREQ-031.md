---
id: "SYSREQ-031"
type: "system_requirement"
name: "Due date and time entry"
description: "Due date and time entry"
specification: "The system SHALL read due:YYYY-MM-DD and due:YYYY-MM-DDTHH:MM in todo text as a due date or due time, accept due:today, due:tomorrow, a date or either of those followed by @H:MM, due:H:MM, due:+Nm, due:+Nh and due:+Nd when the user types them, save them in the full form, and keep the input open with an error listing the accepted forms when one is not valid."
derives_from:
  - "SCEN-026"
  - "SCEN-027"
  - "SCEN-009"
depends_on:
  - "SYSREQ-030"
  - "SYSREQ-033"
---

# Due date and time entry

The system SHALL read due:YYYY-MM-DD and due:YYYY-MM-DDTHH:MM in todo text as a due date or due time, accept due:today, due:tomorrow, a date or either of those followed by @H:MM, due:H:MM, due:+Nm, due:+Nh and due:+Nd when the user types them, save them in the full form, and keep the input open with an error listing the accepted forms when one is not valid.
