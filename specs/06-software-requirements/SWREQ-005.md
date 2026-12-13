---
id: "SWREQ-005"
type: software_requirement
name: "Path resolution"
description: "Path resolution"
specification: "The software SHALL work out the config file, data folder and widget file paths from an injected environment value (home folder and XDG variables), ignoring XDG variables that are empty or not absolute."
derives_from:
  - "SYSARCH-004"
  - "SYSARCH-009"
---

# Path resolution

The software SHALL work out the config file, data folder and widget file paths from an injected environment value (home folder and XDG variables), ignoring XDG variables that are empty or not absolute.
