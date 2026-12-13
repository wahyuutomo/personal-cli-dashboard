---
id: "SCEN-025"
type: "scenario"
name: "Notes folder changes outside the dashboard"
description: "Notes folder changes outside the dashboard"
refines:
  - "UC-004"
---

# Notes folder changes outside the dashboard

- Given the dashboard is running
- When a note is added, changed or removed by another program
- Then the notes list and preview are updated within 2 seconds
