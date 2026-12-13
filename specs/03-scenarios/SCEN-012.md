---
id: "SCEN-012"
type: "scenario"
name: "User deletes a todo"
description: "User deletes a todo"
refines:
  - "UC-002"
---

# User deletes a todo

- Given a todo is selected
- When the user presses d and confirms with y
- Then the todo is removed from the list and from the todos file
