---
id: "SCEN-026"
type: "scenario"
name: "User adds a todo with a due time"
description: "User adds a todo with a due time"
refines:
  - "UC-005"
---

# User adds a todo with a due time

- Given the dashboard is running with a Todos widget showing the next 7 days
- When the user presses `a`, types `Call the dentist due:tomorrow@9:30` and presses Enter
- Then the todos file gets the line `- [ ] Call the dentist due:2026-12-14T09:30` (for tomorrow's date)
- And the todo is listed under the `Tomorrow` heading as `[ ] 09:30 Call the dentist`
