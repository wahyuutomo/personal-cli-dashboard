---
id: "SCEN-003"
type: "scenario"
name: "User moves focus between widgets"
description: "User moves focus between widgets"
refines:
  - "UC-001"
---

# User moves focus between widgets

- Given the dashboard shows several widgets
- When the user presses Tab, Shift-Tab or Alt with a direction key
- Then focus moves to the next, previous or neighbouring widget
- And the focused widget's border is highlighted
