---
id: "SYSARCH-006"
type: system_architecture
name: "Widget framework"
description: "Widget framework"
platform: "Rust binary (Linux, macOS)"
satisfies:
  - "SYSREQ-072"
  - "SYSREQ-006"
  - "SYSREQ-020"
  - "SYSREQ-021"
---

# Widget framework

Defines what a widget is and how widget types are found by name.

**Widget interface:** a Rust trait that every widget type implements.

| Part | Purpose |
|---|---|
| `title` | Text for the border |
| `draw(area, focused, ctx)` | Draw into the given rectangle |
| `handle_key(key, ctx)` | Returns *used*, *not used*, or an action for the core (e.g. run an external program) |
| `capturing_input` | True while the widget has text input or a confirmation open (see SYSARCH-007) |
| `tick(now, ctx)` | Called every second, e.g. to check files for outside changes or to notice that the date changed |
| `min_size` | Smallest usable width and height |
| `key_help` | Key bindings listed in the help overlay |
| `attention` | How many things need the user now (e.g. due timed todos). Optional, 0 by default. The core draws the border red while it is above zero (SYSARCH-002) |

- `ctx` gives the widget access to the shared data store (SYSARCH-008), storage (SYSARCH-009) and the current time. Widgets never touch the terminal or the config file.
- **Registry:** a table from type name (`"todos"`, `"calendar"`, `"notes"`) to a constructor. The constructor takes the instance's options table and returns a widget or an options error. A new widget type is one module plus one line in the registry.
- **Instances:** each widget in the layout becomes its own instance with its own options. The same type may appear any number of times. Each instance gets an ID from its position in the layout, which the shared data store uses to tell owners apart.
- Widgets are compiled into the binary. Plugins loaded at runtime are out of scope for V1.
