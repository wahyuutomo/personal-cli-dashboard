---
id: "SWREQ-004"
type: software_requirement
name: "Configuration parsing"
description: "Configuration parsing"
specification: "The software SHALL turn configuration text into a layout tree with a pure function that reports every error it finds, each with the file path, a 1-based line number and a message, and that treats a missing size as 1fr."
derives_from:
  - "SYSARCH-004"
---

# Configuration parsing

The software SHALL turn configuration text into a layout tree with a pure function that reports every error it finds, each with the file path, a 1-based line number and a message, and that treats a missing size as 1fr.
