---
id: "SCEN-018"
type: "scenario"
name: "User browses other months"
description: "User browses other months"
refines:
  - "UC-003"
---

# User browses other months

- Given the Calendar widget has focus
- When the user moves by day, week, month or year
- Then the calendar shows the month containing the selected day
- And pressing t returns to today
