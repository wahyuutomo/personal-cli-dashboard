---
id: "SYSREQ-004"
type: "system_requirement"
name: "Configuration file location"
description: "Configuration file location"
specification: "The system SHALL read its configuration from the TOML file $XDG_CONFIG_HOME/cli-dashboard/config.toml, or ~/.config/cli-dashboard/config.toml when XDG_CONFIG_HOME is not set, on both Linux and macOS, unless a different path is given with the --config option."
derives_from:
  - "SCEN-001"
  - "SCEN-002"
---

# Configuration file location

The system SHALL read its configuration from the TOML file $XDG_CONFIG_HOME/cli-dashboard/config.toml, or ~/.config/cli-dashboard/config.toml when XDG_CONFIG_HOME is not set, on both Linux and macOS, unless a different path is given with the --config option.
