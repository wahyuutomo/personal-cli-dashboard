---
id: "SWREQ-006"
type: software_requirement
name: "Layout calculation"
description: "Layout calculation"
specification: "The software SHALL compute widget rectangles with pure functions that split each container's cells by fixed, percentage and fraction sizes so the children always fill the container exactly, and that number widget instances in depth-first order."
derives_from:
  - "SYSARCH-005"
depends_on:
  - "SWREQ-004"
---

# Layout calculation

The software SHALL compute widget rectangles with pure functions that split each container's cells by fixed, percentage and fraction sizes so the children always fill the container exactly, and that number widget instances in depth-first order.
