---
id: "SCEN-016"
type: "scenario"
name: "User views the current month"
description: "User views the current month"
refines:
  - "UC-003"
---

# User views the current month

- Given the dashboard is started
- When the Calendar widget is drawn
- Then it shows the current month with today highlighted and selected
- And weeks start on the configured weekday
