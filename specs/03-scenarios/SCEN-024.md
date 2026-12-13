---
id: "SCEN-024"
type: "scenario"
name: "User filters notes by title"
description: "User filters notes by title"
refines:
  - "UC-004"
---

# User filters notes by title

- Given the notes list is shown
- When the user presses / and types part of a title
- Then only notes whose titles contain that text are listed
- And pressing Esc clears the filter
