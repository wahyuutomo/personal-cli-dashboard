---
id: "SCEN-023"
type: "scenario"
name: "User deletes a note"
description: "User deletes a note"
refines:
  - "UC-004"
---

# User deletes a note

- Given a note is selected
- When the user presses d and confirms with y
- Then the note is moved to the .trash folder inside the notes folder
- And it disappears from the list
