---
id: "SCEN-027"
type: "scenario"
name: "User enters an invalid due date or time"
description: "User enters an invalid due date or time"
refines:
  - "UC-005"
---

# User enters an invalid due date or time

- Given the user is adding a todo
- When the user types `Lunch due:tomorrow@25:00` and presses Enter
- Then the text input stays open with an error that shows the accepted forms
- And nothing is saved
