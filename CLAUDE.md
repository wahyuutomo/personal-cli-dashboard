# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project status

A Rust terminal productivity dashboard for Linux and macOS (`specs/01-solution/SOL-001.md`). The crate is currently a **skeleton**: shared contracts are written, and most function bodies are `todo!("SWDD-nnn")`, to be filled in by the work packages in SWDD-001. Work happens on the `dev` branch; `main` takes merges from `dev`.

## Commands

```sh
cargo build
cargo test                                   # implemented tests; unimplemented ones are #[ignore]d
cargo test -- --include-ignored              # everything, including not-yet-implemented work
cargo test layout::tests::split_vectors -- --include-ignored   # one test
cargo clippy --all-targets -- -D warnings
cargo fmt --check                            # rustfmt.toml: max_width = 120
cargo run -- --config /path/to/config.toml
```

## Code structure and rules

Library crate (`src/lib.rs`) plus a thin `src/main.rs`. **SWDD-001 (`specs/07-software-design/SWDD-001.md`) is the module map and work-package plan. Read it before changing code.** Who implements each package, on which model, and their status: `WORK_PACKAGES.md`.

- **Contracts (do not change without updating SWDD-002 and every caller):**
    - `src/event.rs`: own `Key` type. Shift is folded into `Char`, so no crossterm types outside `terminal.rs`.
    - `src/widget/`: the `Widget` trait, `Ctx`, `KeyOutcome`/`Action`, and the `Registry`.
    - `src/data.rs`: `SharedData`/`DatedItem`.
    - Also every public signature already present in the skeleton.
- Each `todo!()` names the SWDD that specifies it. The tests next to the code hold spec test vectors: remove `#[ignore]` when you implement a module, and never change expected values to make a test pass.
- **Widgets:**
    - read time only through `Ctx::now()/today()`;
    - resolve paths through `Ctx::storage()`;
    - write files only with `storage::safe_write`;
    - detect outside changes by comparing `storage::stamp` on `tick`.
- **The core, not the widget,** draws each widget's border and title and handles the "too small" notice. `draw` receives the inner area.
- **Pure logic is separated from I/O so it can be unit-tested:** layout, config parsing, the todo model, calendar dates, note-title checks and the editor command.
- **New widget type:** add `src/widgets/<name>/mod.rs` with `construct`, plus one line in `Registry::builtin`.
- The skeleton has `#![allow(dead_code, unused_variables, unused_imports)]` in `lib.rs`. Remove it when all work packages are done.

## Specs: Sara knowledge tree

Specs are managed with [Sara](https://github.com/cledouarec/sara) (`sara` CLI, built-in model schema). `sara.toml` scans `./specs`.

```sh
sara check --strict          # validate IDs, types and links (run after every spec change)
sara report coverage         # traceability coverage per item type
sara query <ID>              # show an item and its traceability chain
sara schema                  # allowed item types, fields and relations
```

| Folder | Type | ID | Links upward with |
|---|---|---|---|
| `specs/01-solution/` | `solution` | `SOL-nnn` | (none) |
| `specs/02-use-cases/` | `use_case` | `UC-nnn` | `refines: [SOL-…]` |
| `specs/03-scenarios/` | `scenario` | `SCEN-nnn` | `refines: [UC-…]` |
| `specs/04-system-requirements/` | `system_requirement` | `SYSREQ-nnn` | `derives_from: [SCEN-…]`, optional `depends_on: [SYSREQ-…]` |
| `specs/05-system-architecture/` | `system_architecture` | `SYSARCH-nnn` | `satisfies: [SYSREQ-…]`, plus `platform` |
| `specs/06-software-requirements/` | `software_requirement` | `SWREQ-nnn` | `derives_from: [SYSARCH-…]`, optional `depends_on: [SWREQ-…]` |
| `specs/07-software-design/` | `software_detailed_design` | `SWDD-nnn` | `satisfies: [SWREQ-…]` |
| `specs/decisions/` | `architecture_decision_record` | `ADR-nnn` | `justifies: [SYSARCH-…/SWDD-…]`, plus `status` and `deciders` |

Conventions (matching the owner's other Sara projects):
- **Frontmatter:** `id`, `type`, `name`, `description`, plus the relation fields.
- **Requirements:** SYSREQ/SWREQ also have a `specification` field with one "The system/software SHALL …" sentence, repeated in the body under `# <name>`.
- **Use cases:** a description, then **Actors**, **Precondition** and **Postcondition**.
- **Scenarios:** Given/When/Then bullet lists.
- **ADR bodies:** **Decision:**, **Alternatives** and **Consequences**. ADR-001 to ADR-008 are `accepted` and cover ratatui + crossterm, XDG folders on macOS too, TOML, signal-hook, tempfile, chrono, polling instead of a file watcher, and the external editor for notes. To change one, write a new ADR with `supersedes:`. A new undecided technology choice is marked _(proposed)_ until its ADR is accepted.
- Frontmatter fields the schema doesn't define are rejected unless they are listed in `allowed_custom_fields` in `sara.toml`.

## Architecture in brief

A single-process, single-threaded binary.
- **Event loop (SYSARCH-002, SWDD-006):** wakes only on a key press, a resize, the 1 s tick, a termination signal, or a widget's `Action::RunExternal`, which hands the terminal to `$EDITOR`.
- **Key routing (SWDD-005):**
    1. Ctrl-C quits.
    2. An open help overlay takes the key.
    3. A widget that is `capturing_input` gets every key.
    4. Focus keys (Tab, Alt+h/j/k/l).
    5. The focused widget.
    6. Global keys (q, Ctrl-R, ?, Esc), only for keys the widget did not use.
- **Config (SWDD-004):** a TOML layout tree with sizes `20` (cells), `"40%"` and `"1fr"`. An invalid config or reload never replaces the last valid one; errors go in a banner with `path:line`.
- **V1 widgets:** Todos (a line-preserving Markdown checklist; publishes due dates as `DatedItem`s), Calendar (stores nothing; reads `DatedItem`s when it draws), and Notes (a folder of `.md` files, edited only in the external editor; deletes go to `.trash/`).
