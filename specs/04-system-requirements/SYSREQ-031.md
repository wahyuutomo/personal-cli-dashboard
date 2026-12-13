---
id: "SYSREQ-031"
type: "system_requirement"
name: "Due date entry"
description: "Due date entry"
specification: "The system SHALL read due:YYYY-MM-DD, due:today and due:tomorrow in todo text as a due date, save today and tomorrow as actual dates, and keep the input open with an error when the date is not valid."
derives_from:
  - "SCEN-009"
depends_on:
  - "SYSREQ-030"
  - "SYSREQ-033"
---

# Due date entry

The system SHALL read due:YYYY-MM-DD, due:today and due:tomorrow in todo text as a due date, save today and tomorrow as actual dates, and keep the input open with an error when the date is not valid.
