---
id: "SCEN-007"
type: "scenario"
name: "Widget author adds a new widget type"
description: "Widget author adds a new widget type"
refines:
  - "UC-001"
---

# Widget author adds a new widget type

- Given the dashboard source code
- When the widget author implements the widget interface for a new widget type and registers it under a name
- Then the user can place the new widget in the layout by that name in the configuration
- And no layout or rendering code had to change
