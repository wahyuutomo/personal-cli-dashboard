---
id: "SCEN-001"
type: "scenario"
name: "User launches the dashboard for the first time"
description: "User launches the dashboard for the first time"
refines:
  - "UC-001"
---

# User launches the dashboard for the first time

- Given no configuration file exists
- When the user runs the dashboard
- Then a default configuration file is written
- And Todos, Calendar and Notes are shown together on one screen
