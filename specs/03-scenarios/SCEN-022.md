---
id: "SCEN-022"
type: "scenario"
name: "User renames a note"
description: "User renames a note"
refines:
  - "UC-004"
---

# User renames a note

- Given a note is selected
- When the user presses r and enters a new title
- Then the note's file is renamed and the list shows the new title
