---
id: "SYSREQ-057"
type: "system_requirement"
name: "Edit note in external editor"
description: "Edit note in external editor"
specification: "The system SHALL, when the user presses Enter or e, open the selected note in the program named by $VISUAL, else $EDITOR, else vi, and reload the note when the editor exits."
derives_from:
  - "SCEN-021"
depends_on:
  - "SYSREQ-025"
---

# Edit note in external editor

The system SHALL, when the user presses Enter or e, open the selected note in the program named by $VISUAL, else $EDITOR, else vi, and reload the note when the editor exits.
