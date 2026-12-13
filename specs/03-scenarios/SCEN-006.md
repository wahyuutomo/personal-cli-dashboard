---
id: "SCEN-006"
type: "scenario"
name: "User quits the dashboard"
description: "User quits the dashboard"
refines:
  - "UC-001"
---

# User quits the dashboard

- Given the dashboard is running
- When the user presses q, or the dashboard stops because of an error, a crash or a termination signal
- Then the terminal returns to its normal state with the cursor visible and the previous screen restored
