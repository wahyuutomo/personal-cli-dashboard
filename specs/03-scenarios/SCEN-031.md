---
id: "SCEN-031"
type: "scenario"
name: "User completes a repeating todo"
description: "User completes a repeating todo"
refines:
  - "UC-005"
---

# User completes a repeating todo

- Given an open todo contains `due:2026-12-01 every:month`
- When the user presses `x` on it on 3 December 2026
- Then its due date becomes 2027-01-01 and it stays open
- And the todos file shows the new date
