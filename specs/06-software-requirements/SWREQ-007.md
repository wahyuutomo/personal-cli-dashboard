---
id: "SWREQ-007"
type: software_requirement
name: "Focus and key routing"
description: "Focus and key routing"
specification: "The software SHALL route each key in this order: Ctrl-C quits; an open help overlay closes; a widget capturing input gets the key; focus keys move focus; the focused widget gets the key; and only a key the widget did not use triggers a global binding."
derives_from:
  - "SYSARCH-007"
depends_on:
  - "SWREQ-001"
  - "SWREQ-003"
---

# Focus and key routing

The software SHALL route each key in this order: Ctrl-C quits; an open help overlay closes; a widget capturing input gets the key; focus keys move focus; the focused widget gets the key; and only a key the widget did not use triggers a global binding.
