---
id: "SCEN-036"
type: "scenario"
name: "User adds a todo outside the current period"
description: "User adds a todo outside the current period"
refines:
  - "UC-005"
---

# User adds a todo outside the current period

- Given the Todos widget shows today
- When the user adds `Renew passport due:2027-02-01`
- Then the todo is saved
- And a notice says it is outside the current period, since it is not in the list
