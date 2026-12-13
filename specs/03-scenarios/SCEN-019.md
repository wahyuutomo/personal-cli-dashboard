---
id: "SCEN-019"
type: "scenario"
name: "User reads a note"
description: "User reads a note"
refines:
  - "UC-004"
---

# User reads a note

- Given the notes folder contains notes
- When the user selects a note in the list
- Then its contents are shown in the preview
- And the user can scroll the preview
