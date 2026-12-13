---
id: "SCEN-011"
type: "scenario"
name: "User edits a todo"
description: "User edits a todo"
refines:
  - "UC-002"
---

# User edits a todo

- Given a todo is selected
- When the user presses e or Enter, changes the text and presses Enter
- Then the todo shows the new text
- And the change is saved to the todos file
