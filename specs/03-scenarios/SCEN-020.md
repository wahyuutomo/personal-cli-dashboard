---
id: "SCEN-020"
type: "scenario"
name: "User creates a note"
description: "User creates a note"
refines:
  - "UC-004"
---

# User creates a note

- Given the Notes widget has focus
- When the user presses n and enters a title
- Then a new Markdown file with that title is created and opened in the user's editor
- And the new note is selected when the editor closes
