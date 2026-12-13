---
id: "SWREQ-001"
type: software_requirement
name: "Widget trait"
description: "Widget trait"
specification: "The software SHALL let widgets interact with the rest of the application only through the Widget trait and the Ctx passed to its methods, which give access to the current local time, shared data and storage, and never to the terminal, the configuration or other widgets."
derives_from:
  - "SYSARCH-006"
---

# Widget trait

The software SHALL let widgets interact with the rest of the application only through the Widget trait and the Ctx passed to its methods, which give access to the current local time, shared data and storage, and never to the terminal, the configuration or other widgets.
