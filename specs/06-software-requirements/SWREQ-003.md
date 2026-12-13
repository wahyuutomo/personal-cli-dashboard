---
id: "SWREQ-003"
type: software_requirement
name: "Key event model"
description: "Key event model"
specification: "The software SHALL convert terminal key events into its own key type, ignoring key release and repeat events and folding Shift into the character for character keys, so that no module except the terminal adapter depends on crossterm."
derives_from:
  - "SYSARCH-003"
  - "SYSARCH-007"
---

# Key event model

The software SHALL convert terminal key events into its own key type, ignoring key release and repeat events and folding Shift into the character for character keys, so that no module except the terminal adapter depends on crossterm.
