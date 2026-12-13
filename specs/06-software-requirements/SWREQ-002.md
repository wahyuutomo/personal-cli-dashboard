---
id: "SWREQ-002"
type: software_requirement
name: "Widget registry"
description: "Widget registry"
specification: "The software SHALL create widget instances through a registry that maps each widget type name to a constructor, which checks the instance's options table without doing I/O and returns either a widget or an options error naming the option at fault."
derives_from:
  - "SYSARCH-006"
depends_on:
  - "SWREQ-001"
---

# Widget registry

The software SHALL create widget instances through a registry that maps each widget type name to a constructor, which checks the instance's options table without doing I/O and returns either a widget or an options error naming the option at fault.
