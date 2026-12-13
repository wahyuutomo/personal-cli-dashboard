---
id: "SCEN-005"
type: "scenario"
name: "User resizes the terminal"
description: "User resizes the terminal"
refines:
  - "UC-001"
---

# User resizes the terminal

- Given the dashboard is running
- When the user resizes the terminal window
- Then every widget is laid out again for the new size
- And a widget that no longer has room shows a too-small notice instead of a broken display
