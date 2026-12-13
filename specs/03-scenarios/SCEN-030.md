---
id: "SCEN-030"
type: "scenario"
name: "User snoozes a due todo"
description: "User snoozes a due todo"
refines:
  - "UC-005"
---

# User snoozes a due todo

- Given a timed todo is due and the snooze length is 10 minutes
- When the user presses `z` on it
- Then its due time becomes 10 minutes from now in the todos file and it is no longer shown as due
- And it comes due again 10 minutes later
