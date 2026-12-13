# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project status

This repository is in the specification phase. There is no source code, build system, package manifest, or test suite yet. The product is a Rust terminal productivity dashboard for Linux and macOS (see `specs/01-solution/SOL-001.md`). Update this file once the Rust project is set up.

## Specs: Sara knowledge tree

Specs are managed with [Sara](https://github.com/cledouarec/sara) (`sara` CLI, built-in model schema). `sara.toml` scans `./specs`.

```sh
sara check --strict          # parse all specs, validate IDs, types and links (run after every spec change)
sara report coverage         # traceability coverage per item type
sara query <ID>              # show an item and its traceability chain
sara init <type> <file.md>   # create a new item with frontmatter (e.g. `sara init sysreq ...`)
sara schema                  # print allowed item types, fields and relations
```

Hierarchy and folders (each item is one Markdown file named by its ID):

| Folder | Type | ID | Links upward with |
|---|---|---|---|
| `specs/01-solution/` | `solution` | `SOL-nnn` | (none) |
| `specs/02-use-cases/` | `use_case` | `UC-nnn` | `refines: [SOL-…]` |
| `specs/03-scenarios/` | `scenario` | `SCEN-nnn` | `refines: [UC-…]` |
| `specs/04-system-requirements/` | `system_requirement` | `SYSREQ-nnn` | `derives_from: [SCEN-…]`, plus optional `depends_on: [SYSREQ-…]` |
| `specs/05-system-architecture/` | `system_architecture` | `SYSARCH-nnn` | `satisfies: [SYSREQ-…]`, plus a `platform` field |

| `specs/decisions/` | `architecture_decision_record` | `ADR-nnn` | `justifies: [SYSARCH-…/SWDD-…]`, plus `status` and `deciders` |

Further layers allowed by the schema but not created yet: `software_requirement` (SWREQ, `derives_from` SYSARCH) and `software_detailed_design` (SWDD).

ADR-001 to ADR-008 are all `status: accepted`. They cover ratatui + crossterm, XDG folders on macOS too, TOML, signal-hook, tempfile safe writes, chrono, polling instead of a file watcher, and using an external editor for notes. SYSARCH items cite the ADR behind each technology choice. A new, undecided choice is marked _(proposed)_ until its ADR is accepted. To change an accepted decision, write a new ADR with `supersedes:` rather than editing the old one. ADR body style: **Decision:**, **Alternatives**, **Consequences**.

## Architecture (from specs/05-system-architecture)

A single-process, single-threaded Rust binary with three layers. Widgets depend only on the framework layer, never on each other or on the terminal.
- **Runtime:** SYSARCH-002 is the core event loop. It wakes only on a key press, a resize, a 1 s tick, or an action returned by a widget. SYSARCH-003 is the terminal adapter (ratatui + crossterm, ADR-001), the only code that touches the terminal. It restores the terminal on every exit path and suspends the dashboard so `$EDITOR` can run.
- **Framework:**
    - SYSARCH-004: TOML config at an XDG path, the same on macOS. An invalid config never replaces the last valid one.
    - SYSARCH-005: pure layout function sizing in the order fixed, then %, then `fr`.
    - SYSARCH-006: the `Widget` trait and a registry from type name to constructor.
    - SYSARCH-007: focus and key routing; the `capturing_input` flag stops the global keys while a widget has text input open.
    - SYSARCH-008: the shared data store, where widgets publish under their own instance ID and read data of a given kind.
    - SYSARCH-009: storage — the data folder, safe writes (temp file, fsync, rename), and checking for outside changes by modification time and size on each tick.
- **Widgets:**
    - SYSARCH-010 Todos: a line-preserving Markdown model that publishes dated items.
    - SYSARCH-011 Calendar: stores nothing and reads dated items when it draws.
    - SYSARCH-012 Notes: `*.md` files in one folder; edited only by the external editor; deletes go to `.trash/`.

Conventions, matching the owner's other Sara projects:
- Frontmatter has `id`, `type`, `name`, `description`, and the relation fields. System requirements also have a `specification` field holding one "The system SHALL …" sentence, and the body repeats that sentence under an `# <name>` heading.
- Use cases have a short body: a description, then **Actors**, **Precondition** and **Postcondition**.
- Scenarios are Given/When/Then bullet lists.
- Frontmatter fields that the schema doesn't define are rejected unless they are listed in `allowed_custom_fields` in `sara.toml`.

V1 content: UC-001 covers the dashboard shell (layout, config, focus and the widget interface), UC-002 Todos, UC-003 Calendar and UC-004 Notes. The calendar stores no data of its own; it shows todo due dates through the shared widget data requirement (SYSREQ-024/044).
