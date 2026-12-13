---
id: "SCEN-014"
type: "scenario"
name: "User hides completed todos"
description: "User hides completed todos"
refines:
  - "UC-002"
---

# User hides completed todos

- Given the list contains done todos
- When the user presses h
- Then done todos are hidden
- And pressing h again shows them
