---
id: "SCEN-028"
type: "scenario"
name: "A timed todo comes due"
description: "A timed todo comes due"
refines:
  - "UC-005"
---

# A timed todo comes due

- Given the dashboard is running and an open todo is due today at 09:30
- When the clock reaches 09:30
- Then within 2 seconds the todo is marked with `!` and shown in bold red
- And the widget title shows how many todos are due, e.g. `1 due!`
- And the widget's border turns red
- And no sound is made
