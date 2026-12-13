---
id: "SYSREQ-022"
type: "system_requirement"
name: "Data folder"
description: "Data folder"
specification: "The system SHALL store widget data under $XDG_DATA_HOME/cli-dashboard/, or ~/.local/share/cli-dashboard/ when XDG_DATA_HOME is not set, unless a widget's options give a different path."
derives_from:
  - "SCEN-008"
  - "SCEN-019"
---

# Data folder

The system SHALL store widget data under $XDG_DATA_HOME/cli-dashboard/, or ~/.local/share/cli-dashboard/ when XDG_DATA_HOME is not set, unless a widget's options give a different path.
