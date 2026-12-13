---
id: "SCEN-034"
type: "scenario"
name: "User views the next 30 days"
description: "User views the next 30 days"
refines:
  - "UC-005"
---

# User views the next 30 days

- Given todos are due on several of the next 30 days
- When the Todos widget shows the next 30 days
- Then the todos are grouped under one heading per 7-day span starting today, e.g. `13 Dec – 19 Dec`
- And the unscheduled todos are listed below them
