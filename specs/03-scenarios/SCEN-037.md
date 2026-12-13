---
id: "SCEN-037"
type: "scenario"
name: "Calendar shows timed todos"
description: "Calendar shows timed todos"
refines:
  - "UC-005"
---

# Calendar shows timed todos

- Given a todo is due on a day at 09:30
- When the user selects that day in the Calendar
- Then the day is marked and the agenda lists the todo as `09:30 <text>`
