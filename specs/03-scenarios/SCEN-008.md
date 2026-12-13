---
id: "SCEN-008"
type: "scenario"
name: "User adds a todo"
description: "User adds a todo"
refines:
  - "UC-002"
---

# User adds a todo

- Given the Todos widget has focus
- When the user presses a, types the todo text and presses Enter
- Then the todo appears below the selected one, not done
- And it is saved to the todos file
