---
id: "SCEN-009"
type: "scenario"
name: "User adds a todo with a due date"
description: "User adds a todo with a due date"
refines:
  - "UC-002"
---

# User adds a todo with a due date

- Given the Todos widget has focus
- When the user adds a todo containing due:2026-12-20, due:today or due:tomorrow
- Then the todo is saved with that date
- And the date is shown next to the todo and marked on the calendar
