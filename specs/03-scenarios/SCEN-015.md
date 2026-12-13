---
id: "SCEN-015"
type: "scenario"
name: "Todos file is edited outside the dashboard"
description: "Todos file is edited outside the dashboard"
refines:
  - "UC-002"
---

# Todos file is edited outside the dashboard

- Given the dashboard is running
- When the todos file is changed by another program
- Then the Todos widget shows the new contents within 2 seconds
- And headings and other non-task lines in the file are left as they are
