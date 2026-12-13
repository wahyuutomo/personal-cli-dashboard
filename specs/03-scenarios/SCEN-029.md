---
id: "SCEN-029"
type: "scenario"
name: "Timed todos came due while the dashboard was closed"
description: "Timed todos came due while the dashboard was closed"
refines:
  - "UC-005"
---

# Timed todos came due while the dashboard was closed

- Given an open todo's due time passed while the dashboard was not running
- When the user launches the dashboard
- Then the todo is shown as due, with `!`, in bold red, and the widget's border is red
