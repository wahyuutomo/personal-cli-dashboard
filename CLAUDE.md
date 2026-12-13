# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project status

A Rust terminal productivity dashboard for Linux and macOS (`specs/01-solution/SOL-001.md`). **v0.2.0** is the latest release tag: the Todos, Calendar and Notes widgets plus the configurable layout (v0.1.0), and reminders built into Todos as due times, with period views, snooze, repeats and a red-border attention cue (v0.2.0, UC-005, SWDD-011). The next candidates are the widgets SOL-001 defers: schedules and a bullet journal. User-facing behaviour is documented in `README.md`.

## Commands

```sh
cargo build
cargo test
cargo test layout::tests::split_vectors      # one test
cargo clippy --all-targets -- -D warnings
cargo fmt --check                            # rustfmt.toml: max_width = 120
cargo run -- --config /path/to/config.toml
cargo build --release && python3 scripts/smoke.py   # 25 checks on the real binary in a pseudo-terminal
```

`scripts/smoke.py` runs the release binary with throwaway XDG folders and `HOME`, so it never touches the real `~/.config` or `~/.local/share`. Extend it when adding user-visible behaviour. Always run it as well as `cargo test` before merging to `main`.

## Code structure and rules

Library crate (`src/lib.rs`) plus a thin `src/main.rs`. **SWDD-001 (`specs/07-software-design/SWDD-001.md`) is the module map and work-package plan. Read it before changing code.** Who implements each package, on which model, and their status: `WORK_PACKAGES.md`.

- **Contracts (do not change without updating SWDD-002 and every caller):**
    - `src/event.rs`: own `Key` type. Shift is folded into `Char`, so no crossterm types outside `terminal.rs`.
    - `src/widget/`: the `Widget` trait, `Ctx`, `KeyOutcome`/`Action`, and the `Registry`.
    - `src/data.rs`: `SharedData`/`DatedItem`.
    - Also the public signatures of the other modules (see SWDD-001).
- The tests next to the code hold spec test vectors from the SWDDs. Never change an expected value to make a test pass; change the SWDD first if the spec is wrong.
- **Widgets:**
    - read time only through `Ctx::now()/today()`;
    - resolve paths through `Ctx::storage()`;
    - write files only with `storage::safe_write`;
    - detect outside changes by comparing `storage::stamp` on `tick`.
- **The core, not the widget,** draws each widget's border and title and handles the "too small" notice. `draw` receives the inner area.
- **Pure logic is separated from I/O so it can be unit-tested:** layout, config parsing, the todo model and schedule (due times, repeats, views), calendar dates, note-title checks and the editor command.
- **New widget type:** add `src/widgets/<name>/mod.rs` with `construct`, plus one line in `Registry::builtin`.

## Workflow (how the owner works on this repo)

1. **Specs first.** A new feature starts in the Sara tree, top-down: use case → scenarios → SYSREQ → SYSARCH → SWREQ → SWDD. Technology choices get an ADR, created as `proposed`; the owner accepts it. Run `sara check --strict` after every spec change. Show the owner the spec before writing code.
2. **Skeleton before parallel work.** For a feature large enough to split:
    - write the shared types and traits plus `todo!()` stubs that compile;
    - add the SWDD test vectors next to the code as `#[ignore]`d tests;
    - list the work packages in `WORK_PACKAGES.md`.
3. **Sub-agents, cheapest model that fits.**
    - Use Haiku where the SWDD and test vectors pin the behaviour down (pure functions).
    - Use Sonnet where judgement is needed (state machines, file system edge cases, terminal handling, integration).
    - No package runs on Opus; the main session reviews and integrates.
    - If a Haiku package fails, re-run it once on Sonnet. If Sonnet fails, fix the SWDD.
    - Packages run in parallel waves. Each agent works in its own git worktree (`isolation: worktree`) and commits on its branch. Its instructions are short and point at files (the template is in `WORK_PACKAGES.md`).
4. **Review and merge**, done by the main session. Check that:
    - only the package's own files changed;
    - no `todo!()` or `#[ignore]` is left;
    - no expected test values were changed;
    - there's no `unwrap` or `panic` outside the tests;
    - `cargo test`, clippy and fmt pass.

    Then cherry-pick the package onto `dev` as one commit, update the Status column in `WORK_PACKAGES.md`, and remove the merged worktrees and branches when the owner asks.
5. **Git.**
    - Work on `dev`, and fast-forward `main` from `dev` only when the owner asks.
    - Keep code commits separate from spec and doc commits.
    - Use conventional prefixes (`feat:`, `fix:`, `docs:`, `chore:`; `feat(wp-x):` for work packages).
    - Releases are annotated semver tags (`v0.2.0` now). Bump `Cargo.toml`'s `version` in the same commit as a new tag. Stay on 0.x until the config format, the `todos.md` format and the key bindings are stable.
    - There is no git remote yet.
    - Commit, merge, tag or push only when the owner asks.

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
- **ADR bodies:** **Decision:**, **Alternatives** and **Consequences**. ADR-001 to ADR-005 and ADR-007 to ADR-008 are `accepted` and cover ratatui + crossterm, XDG folders on macOS too, TOML, signal-hook, tempfile, polling instead of a file watcher, and the external editor for notes. ADR-006 (chrono) is `superseded` by ADR-009 (chrono for dates and due times, accepted). To change one, write a new ADR with `supersedes:`. A new undecided technology choice is marked _(proposed)_ until its ADR is accepted.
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
- **Widgets:** Todos (a line-preserving Markdown checklist; tasks have no date, a deadline, or a due time that acts as a reminder; grouped period views; turns the widget border red while a reminder is due, with no sound; publishes dated items), Calendar (stores nothing; reads `DatedItem`s when it draws), and Notes (a folder of `.md` files, edited only in the external editor; deletes go to `.trash/`).
