# cli-dashboard

A productivity dashboard for your terminal, written in Rust. It shows your todos, calendar and notes on one keyboard-driven screen, built from **replaceable widgets** whose layout and sizes you set in a config file.

> **Status: v0.1.0, the first working version.** Todos, calendar and notes all work, along with the configurable layout. The config and file formats may still change before 1.0. See [`WORK_PACKAGES.md`](WORK_PACKAGES.md) for how it was built.

## Features (V1)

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
cargo test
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

### Rearranging widgets

Edit the config, save it, and press **`Ctrl-R`** in the dashboard to reload. There's no need to restart.

The layout is a tree:
- **A container** has a `direction` (`"rows"` stacks its children top to bottom; `"columns"` puts them side by side) and `children`.
- **A widget** has `widget = "todos"`, `"calendar"` or `"notes"`, and optional `options`.
- **Every child** has a `size`:
    - `20`: exactly 20 cells;
    - `"40%"`: 40% of its parent;
    - `"1fr"`: a share of what is left. This is the default; `"2fr"` gets twice as much as `"1fr"`.

For example, notes on the left, with todos above the calendar on the right:

```toml
[layout]
direction = "columns"

[[layout.children]]
size = "50%"
widget = "notes"

[[layout.children]]
direction = "rows"

  [[layout.children.children]]
  widget = "todos"

  [[layout.children.children]]
  size = 12
  widget = "calendar"
  [layout.children.children.options]
  week_start = "sunday"
```

The same widget type can appear more than once, e.g. two notes widgets with different `dir` options.

If the config has a mistake, a red banner at the top shows the file, line and problem. The dashboard keeps your last working layout (or the default one) until you fix it. Press `Esc` to dismiss the banner.

## Usage

### Moving between panels

| Key | Action |
|---|---|
| `Tab` / `Shift-Tab` | Next / previous widget, in layout order |
| `Alt-h/j/k/l` or `Alt-←↓↑→` | Jump to the nearest widget left / down / up / right |
| `?` | Help: the global keys plus the focused widget's own keys |
| `Ctrl-R` | Reload the config |
| `Esc` | Dismiss the config error banner |
| `q` / `Ctrl-C` | Quit |

The focused widget has a cyan border.

On macOS, `Alt` keys only work if your terminal sends Option as Meta:
- **iTerm2:** Profiles → Keys → Left Option key → *Esc+*
- **Terminal.app:** Profiles → Keyboard → *Use Option as Meta key*

`Tab` and `Shift-Tab` always work.

While you're typing (a new todo, a note title, a filter), every key goes into the text box, so `Tab` and `q` don't move or quit. Press `Enter` or `Esc` to finish typing first. `Ctrl-C` always quits.

### Todos

| Key | Action |
|---|---|
| `j` / `k` (or `↓` / `↑`), `g` / `G` | Move selection; first / last |
| `a` | Add a todo below the selection |
| `e` / `Enter` | Edit the selected todo |
| `Space` / `x` | Mark done / not done |
| `d`, then `y` | Delete |
| `J` / `K` | Move the todo down / up |
| `h` | Hide / show done todos |

Add a due date anywhere in the text with `due:2026-12-20`, `due:today` or `due:tomorrow`. Dated todos show up on the calendar. Todos are stored as a Markdown checklist in `~/.local/share/cli-dashboard/todos.md`, which you can also edit by hand.

### Calendar

| Key | Action |
|---|---|
| `h` / `l` (or `←` / `→`) | Previous / next day |
| `k` / `j` (or `↑` / `↓`) | Previous / next week |
| `[` / `]` | Previous / next month |
| `{` / `}` | Previous / next year |
| `t` | Back to today |

Days with todos due are underlined, and shown in red if any are overdue. The todos due on the selected day are listed under the month.

### Making notes

| Key | Action |
|---|---|
| `n` | New note: type a title, press `Enter`, and it opens in your editor |
| `Enter` / `e` | Edit the selected note in your editor |
| `j` / `k` (or `↓` / `↑`) | Move through the list |
| `Ctrl-D` / `Ctrl-U` | Scroll the preview |
| `r` | Rename |
| `d`, then `y` | Delete. The note moves to `.trash/` and is not gone for good |
| `/` | Filter by title. `Esc` clears the filter |

The editor is `$VISUAL`, else `$EDITOR`, else `vi`. The dashboard steps aside while you edit and comes back when you quit the editor. GUI editors must be told to wait, e.g. `export VISUAL="code --wait"`; otherwise the dashboard comes back before you've finished editing.

Notes are plain `.md` files in `~/.local/share/cli-dashboard/notes/`. To use a folder you already have, set the notes widget's `dir` option:

```toml
  [layout.children.children.options]
  dir = "~/Documents/notes"
```

Files added or changed outside the dashboard show up within a couple of seconds.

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
