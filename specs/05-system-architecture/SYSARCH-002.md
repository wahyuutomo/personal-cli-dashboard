---
id: "SYSARCH-002"
type: system_architecture
name: "Application core and event loop"
description: "Application core and event loop"
platform: "Rust binary (Linux, macOS)"
satisfies:
  - "SYSREQ-072"
  - "SYSREQ-002"
  - "SYSREQ-009"
  - "SYSREQ-016"
  - "SYSREQ-019"
---

# Application core and event loop

Owns the application state and runs a single-threaded event loop.

**Startup:** parse the command line (`--config`), load the config (SYSARCH-004), build the widgets (SYSARCH-006) and the layout (SYSARCH-005), set up the terminal (SYSARCH-003), then draw the first frame. Nothing slow happens before the first frame. Widgets load their files when they are built; those files are small and local.

**Loop:** block until one of these events arrives, then handle it and redraw once:

| Event | Handling |
|---|---|
| Key press | Routed by SYSARCH-007 |
| Terminal resize | Recalculate the layout (SYSARCH-005) |
| Tick (every 1 s) | Call each widget's `tick`, which checks for outside file changes and date rollover |
| Action returned by a widget | E.g. run an external program (SYSARCH-003) or quit |

- The app sleeps between events and never busy-polls, so it uses no CPU while idle.
- Redrawing is skipped when an event changed nothing visible.
- **Reload (Ctrl-R):** load the config again. If it is valid, rebuild the widget instances and the layout. Because widgets save every change to disk as soon as it happens (SYSARCH-009), rebuilding loses no data. Focus moves to the widget at the same position in the layout, if there still is one. If the config is invalid, keep the current widgets and show the error (SYSARCH-004).
- **Attention:** when drawing, the core asks each widget how many things need the user now (SYSARCH-006) and draws the border of a widget above zero in red. It makes no sound.
- Errors inside a widget are shown inside that widget. They never stop the loop.
