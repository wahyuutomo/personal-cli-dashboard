---
id: "SCEN-033"
type: "scenario"
name: "User views the next 7 days"
description: "User views the next 7 days"
refines:
  - "UC-005"
---

# User views the next 7 days

- Given todos are due on several of the next 7 days, some with times, and some todos are unscheduled
- When the Todos widget shows the next 7 days
- Then there is one heading per day that has todos, earliest day first
- And under each day, todos with only a date come first, then timed todos by time
- And todos due after the 7 days are not shown
- And the unscheduled todos are listed under an `Unscheduled` heading below the days
