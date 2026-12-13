---
id: "SCEN-013"
type: "scenario"
name: "User reorders todos"
description: "User reorders todos"
refines:
  - "UC-002"
---

# User reorders todos

- Given a todo is selected
- When the user presses J or K
- Then the todo moves down or up one place
- And the new order is saved to the todos file
