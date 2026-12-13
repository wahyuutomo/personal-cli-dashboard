---
id: "SCEN-010"
type: "scenario"
name: "User marks a todo as done"
description: "User marks a todo as done"
refines:
  - "UC-002"
---

# User marks a todo as done

- Given a todo is selected
- When the user presses Space or x
- Then the todo is shown as done
- And the change is saved to the todos file
