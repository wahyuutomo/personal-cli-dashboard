---
id: "SCEN-032"
type: "scenario"
name: "User switches the period"
description: "User switches the period"
refines:
  - "UC-005"
---

# User switches the period

- Given the Todos widget shows the next 7 days
- When the user presses `p`
- Then it shows the next 30 days, and further presses show all todos, then today, then the next 7 days again
- And the title names the period
- And overdue todos stay at the top and unscheduled todos below the scheduled ones in every period
