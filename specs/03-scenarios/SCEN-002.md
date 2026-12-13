---
id: "SCEN-002"
type: "scenario"
name: "User changes the widgets, layout and sizes, then reloads"
description: "User changes the widgets, layout and sizes, then reloads"
refines:
  - "UC-001"
---

# User changes the widgets, layout and sizes, then reloads

- Given the dashboard is running
- When the user edits the configuration file to add, remove, move or resize widgets
- And presses Ctrl-R
- Then the dashboard shows the new layout without restarting
- And no widget data is lost
