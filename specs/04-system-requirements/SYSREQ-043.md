---
id: "SYSREQ-043"
type: "system_requirement"
name: "Missing or unreadable todos file"
description: "Missing or unreadable todos file"
specification: "The system SHALL show an empty list when the todos file does not exist and create it on the first change, and SHALL show an error and never overwrite the file when it cannot be read."
derives_from:
  - "SCEN-008"
  - "SCEN-015"
depends_on:
  - "SYSREQ-039"
---

# Missing or unreadable todos file

The system SHALL show an empty list when the todos file does not exist and create it on the first change, and SHALL show an error and never overwrite the file when it cannot be read.
