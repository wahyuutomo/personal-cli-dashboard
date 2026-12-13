---
id: "SCEN-035"
type: "scenario"
name: "Done todos move to the bottom"
description: "Done todos move to the bottom"
refines:
  - "UC-005"
---

# Done todos move to the bottom

- Given the todos file has open and done todos in any order
- When the Todos widget shows them
- Then the done todos are listed under a `Done` heading below every other group
- And the order of lines in the todos file does not change
- And pressing `h` hides or shows the done todos
