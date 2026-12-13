---
id: "SCEN-021"
type: "scenario"
name: "User edits a note in their editor"
description: "User edits a note in their editor"
refines:
  - "UC-004"
---

# User edits a note in their editor

- Given a note is selected
- When the user presses Enter or e
- Then the note opens in the user's editor in place of the dashboard
- And when the editor closes, the dashboard comes back and shows the updated note
