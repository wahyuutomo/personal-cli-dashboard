---
id: "SCEN-004"
type: "scenario"
name: "User reloads an invalid configuration"
description: "User reloads an invalid configuration"
refines:
  - "UC-001"
---

# User reloads an invalid configuration

- Given the dashboard is running
- When the user saves a configuration with a mistake (bad TOML, unknown widget type or bad size)
- And presses Ctrl-R
- Then the dashboard keeps the last valid layout
- And shows an error naming the file, line and problem
