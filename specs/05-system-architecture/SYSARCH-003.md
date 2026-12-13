---
id: "SYSARCH-003"
type: system_architecture
name: "Terminal adapter"
description: "Terminal adapter"
platform: "Linux and macOS terminal emulators"
satisfies:
  - "SYSREQ-001"
  - "SYSREQ-018"
  - "SYSREQ-025"
---

# Terminal adapter

The only component that talks to the terminal directly.

- Uses ratatui for drawing and crossterm for terminal control and input (ADR-001). Both work on Linux and macOS terminals and need only ANSI colours, Unicode, the alternate screen and raw mode.
- **Enter:** turn on raw mode, switch to the alternate screen and hide the cursor.
- **Leave:** undo each of those steps. One restore function is called from every exit path:
    - a normal quit;
    - an error returned from the event loop;
    - a panic hook installed before entering, which restores the terminal before the panic message prints;
    - SIGTERM, SIGINT and SIGHUP handlers using signal-hook (ADR-004), which ask the loop to quit cleanly.
- **Run an external program:** leave the terminal, start the program with the real terminal attached, wait for it to exit, enter the terminal again and force a full redraw. Key events that arrived while the program was running are thrown away.
- Turns crossterm events into the app's own key and resize event types, so the rest of the system does not depend on crossterm.
