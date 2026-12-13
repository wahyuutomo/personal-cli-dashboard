---
id: "SYSARCH-004"
type: system_architecture
name: "Configuration"
description: "Configuration"
platform: "Rust binary (Linux, macOS)"
satisfies:
  - "SYSREQ-004"
  - "SYSREQ-005"
  - "SYSREQ-009"
  - "SYSREQ-010"
---

# Configuration

Loads, checks and supplies the user's configuration.

- **Path:** the `--config` value if given, otherwise `$XDG_CONFIG_HOME/cli-dashboard/config.toml`, otherwise `~/.config/cli-dashboard/config.toml`. The same rules apply on macOS; the macOS `~/Library` folders are deliberately not used. The path is worked out by our own code, not a platform-directories crate, so it is the same on both systems.
- **Format:** TOML, read with serde and the toml crate (ADR-003). The model is:
    - `layout`: the root container. Each node has a `size` plus either `direction` and `children` (a container) or `widget` and optional `options` (a widget).
    - Widget `options` stay as a raw TOML table and are checked by the widget itself (SYSARCH-006).
- **Default config:** a built-in TOML text (Todos on the left at 40%, Calendar at the top right, Notes at the bottom right), written to the config path on first launch if no file exists there. It is also the fallback layout when the first load fails.
- **Checks:** TOML syntax, layout structure, size syntax, known widget types and widget options. Every error has a file, a line (from the TOML span) and a message.
- **On error:** return the errors without replacing the current config. The app keeps the last valid config (or the default one) and shows a banner that can be dismissed with Esc.
