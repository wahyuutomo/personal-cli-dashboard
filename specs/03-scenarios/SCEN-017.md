---
id: "SCEN-017"
type: "scenario"
name: "User checks what is due on a day"
description: "User checks what is due on a day"
refines:
  - "UC-003"
---

# User checks what is due on a day

- Given some todos have due dates
- When the user looks at the calendar and selects a marked day
- Then each day with todos due is marked
- And the todos due on the selected day are listed under the month
