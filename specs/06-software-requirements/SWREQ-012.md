---
id: "SWREQ-012"
type: software_requirement
name: "Todo file model"
description: "Todo file model"
specification: "The software SHALL read and write the todos file through a pure model in which writing an unchanged file gives back exactly the same bytes, and changed or new tasks are written in the canonical `- [ ] text` / `- [x] text` form."
derives_from:
  - "SYSARCH-010"
---

# Todo file model

The software SHALL read and write the todos file through a pure model in which writing an unchanged file gives back exactly the same bytes, and changed or new tasks are written in the canonical `- [ ] text` / `- [x] text` form.
