# cli-dashboard

A productivity dashboard for your terminal, written in Rust. It shows your todos, calendar and notes on one keyboard-driven screen, built from **replaceable widgets** whose layout and sizes you set in a config file.

> **Status: in development.** The specs are complete and the crate is a compiling skeleton. Most function bodies are still `todo!()`, so the app does not run yet. Progress is tracked in [`WORK_PACKAGES.md`](WORK_PACKAGES.md).

## Planned for V1

- **Todos:** add, edit, complete, reorder and delete tasks. Optional due dates (`due:2026-12-20`, `due:today`, `due:tomorrow`), with overdue tasks in red and tasks due today in yellow. Stored as a plain Markdown checklist.
- **Calendar:** a month view that marks days with todos due, plus an agenda for the selected day.
- **Notes:** browse and preview a folder of Markdown notes, and edit them in your own `$EDITOR`. Deleted notes go to `.trash/`.
- **Your layout:** nest rows and columns, and size each widget in cells, percent or fractions. Reload with `Ctrl-R` without restarting.
- **Local and plain:** no network, no accounts. Your data stays in plain files you can edit, back up or version yourself. Edits made outside the dashboard show up within about a second.
- Runs in Linux and macOS terminals.

Reminders, schedules and a bullet journal are planned as later widgets.

## Building

Requires a recent stable Rust toolchain (edition 2024).

```sh
cargo build
cargo test                        # tests for implemented code
cargo test -- --include-ignored   # also the tests for not-yet-implemented code
cargo run -- --config /path/to/config.toml
```

## Configuration

The config is read from `$XDG_CONFIG_HOME/cli-dashboard/config.toml`, or `~/.config/cli-dashboard/config.toml` when that variable isn't set. This applies on macOS too. `--config <path>` overrides it. A default config is written on first launch:

```toml
[layout]
direction = "columns"

[[layout.children]]
size = "40%"          # 20 = cells, "40%" = percent of parent, "1fr" = share of what is left
widget = "todos"

[[layout.children]]
size = "1fr"
direction = "rows"

  [[layout.children.children]]
  size = 12
  widget = "calendar"
  [layout.children.children.options]
  week_start = "monday"

  [[layout.children.children]]
  widget = "notes"
```

Widget options:

| Widget | Option | Default |
|---|---|---|
| `todos` | `file`: path to the todos file | `<data dir>/todos.md` |
| | `show_completed` | `true` |
| `calendar` | `week_start`: `"monday"` or `"sunday"` | `"monday"` |
| | `show_agenda` | `true` |
| `notes` | `dir`: notes folder | `<data dir>/notes` |
| | `stack_below`: below this width (in cells), the preview moves under the list | `60` |

Data lives in `$XDG_DATA_HOME/cli-dashboard/`, or `~/.local/share/cli-dashboard/` when that variable isn't set.

## Keys

| Key | Action |
|---|---|
| `Tab` / `Shift-Tab` | Next / previous widget |
| `Alt-h/j/k/l`, `Alt-arrows` | Move focus left / down / up / right |
| `?` | Help: all keys for the focused widget |
| `Ctrl-R` | Reload config |
| `Esc` | Dismiss the config error banner |
| `q` / `Ctrl-C` | Quit |

Each widget's own keys are shown in the help overlay (`?`).

## Project layout

```text
src/            the crate: core, layout, config, storage, input, and widgets/{todos,calendar,notes}
specs/          requirements and design, managed with Sara
WORK_PACKAGES.md  implementation plan: work packages, model assignments, status
CLAUDE.md       guidance for Claude Code working in this repo
```

## Specs

Requirements and design are written as a traceable knowledge tree with [Sara](https://github.com/cledouarec/sara). Each layer links to the one above it: solution → use cases → scenarios → system requirements → system architecture → software requirements → detailed designs. Architecture decisions are recorded as ADRs in `specs/decisions/`.

```sh
sara check --strict      # validate all items and links
sara report coverage     # traceability coverage
sara query UC-002        # show an item and its trace
```

To add a widget type, implement the `Widget` trait in `src/widgets/<name>/` and register it in `Registry::builtin`. See SWDD-002 in `specs/07-software-design/`.
