---
id: "SYSARCH-001"
type: system_architecture
name: "System context"
description: "System context"
platform: "Whole system"
satisfies:
  - "SYSREQ-001"
  - "SYSREQ-003"
---

# System context

Technology choices are recorded as ADRs in `specs/decisions/` (ADR-001 to ADR-008).

The dashboard is one Rust binary, `cli-dashboard`, that runs in the user's terminal. It is local-only: it has no server, no network access and no background daemon.

| Element | Role |
|---|---|
| `cli-dashboard` binary (SYSARCH-002 to SYSARCH-012) | The whole application, single process |
| Terminal emulator | External. Supplies keyboard input and resize events and displays output (Linux and macOS terminals) |
| Config file | `config.toml`, written by the user and read by SYSARCH-004 |
| Data folder | Todos file and notes folder, read and written by the widgets through SYSARCH-009 |
| User's editor (`$VISUAL` / `$EDITOR` / `vi`) | External program, started for note editing (SYSARCH-003, SYSARCH-012) |
| Other programs | May change the config, todos or notes files at any time. The dashboard checks for these changes rather than locking files |

Internal structure:

| Layer | Items |
|---|---|
| Runtime | Application core (SYSARCH-002), Terminal adapter (SYSARCH-003) |
| Framework | Configuration (SYSARCH-004), Layout engine (SYSARCH-005), Widget framework (SYSARCH-006), Input and focus (SYSARCH-007), Shared data store (SYSARCH-008), Storage (SYSARCH-009) |
| Widgets | Todos (SYSARCH-010), Calendar (SYSARCH-011), Notes (SYSARCH-012) |

Widgets depend only on the framework layer. They never depend on each other or on the terminal adapter.

- Rust stable, one crate to start with. Split into a workspace only if widgets grow large.
- Built and tested on Linux and macOS. Windows is not a target, but avoid Unix-only APIs outside the terminal adapter and signal handling.
