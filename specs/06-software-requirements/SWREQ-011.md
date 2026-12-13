---
id: "SWREQ-011"
type: software_requirement
name: "Terminal session and event loop"
description: "Terminal session and event loop"
specification: "The software SHALL run one event loop that waits for a key, resize, 1-second tick or termination signal, draws only after a change, runs external programs for widgets, and restores the terminal on every exit path."
derives_from:
  - "SYSARCH-002"
  - "SYSARCH-003"
depends_on:
  - "SWREQ-003"
  - "SWREQ-007"
---

# Terminal session and event loop

The software SHALL run one event loop that waits for a key, resize, 1-second tick or termination signal, draws only after a change, runs external programs for widgets, and restores the terminal on every exit path.
