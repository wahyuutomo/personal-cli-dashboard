---
id: "SWDD-001"
type: software_detailed_design
name: "Crate structure and work packages"
description: "Crate structure and work packages"
satisfies:
  - "SWREQ-001"
  - "SWREQ-002"
  - "SWREQ-003"
  - "SWREQ-004"
  - "SWREQ-005"
  - "SWREQ-006"
  - "SWREQ-007"
  - "SWREQ-008"
  - "SWREQ-009"
  - "SWREQ-010"
  - "SWREQ-011"
  - "SWREQ-012"
  - "SWREQ-013"
  - "SWREQ-014"
  - "SWREQ-015"
  - "SWREQ-016"
  - "SWREQ-017"
---

# Crate structure and work packages

One crate, `cli-dashboard`: a library (`src/lib.rs`) plus a thin binary (`src/main.rs`). All logic lives in the library so it can be tested.

## Module map

| Module | Design | Work package | Status |
|---|---|---|---|
| `event.rs` | SWDD-005 | contract | done |
| `widget/mod.rs`, `widget/registry.rs` | SWDD-002 | contract | done |
| `data.rs` | SWDD-002 | contract | done |
| `paths.rs`, `storage.rs` | SWDD-007 | WP-A | `todo!()` |
| `config/` | SWDD-004 | WP-B | `todo!()` |
| `layout.rs` | SWDD-003 | WP-C | `todo!()` |
| `app/focus.rs`, `ui/`, `terminal::convert_key` | SWDD-005 | WP-D | `todo!()` |
| `widgets/todos/` | SWDD-008 | WP-E | `todo!()` |
| `widgets/calendar/` | SWDD-009 | WP-F | `todo!()` |
| `widgets/notes/` | SWDD-010 | WP-G | `todo!()` |
| `app/mod.rs`, `terminal.rs` (except `convert_key`) | SWDD-006 | WP-H | `todo!()` |
| v0.2: `widgets/todos/model.rs` (due times), `widgets/todos/schedule.rs` | SWDD-011 | WP-J | `todo!()` |
| v0.2: `app/mod.rs` attention border only | SWDD-006 | WP-K | `todo!()` |
| v0.2: `widgets/todos/mod.rs` (views, snooze, repeat) | SWDD-008 | WP-L | `todo!()` |

Model assignments, status and the instructions given to each agent are in `WORK_PACKAGES.md` at the repo root.

## Order

- **Wave 1 (parallel):** WP-A, WP-B, WP-C, WP-D. None depends on another.
- **Wave 2 (parallel):** WP-E, WP-F, WP-G, WP-H. The widgets need `ui/` (WP-D) and `storage` (WP-A). WP-H needs all of wave 1.
- **v0.2 (scheduled todos):** the main session first adds `Widget::attention()` and the `schedule.rs` skeleton. Wave R1 runs WP-J and WP-K in parallel; wave R2 runs WP-L, which needs WP-J.
- **Integration:** run the whole test suite, try the binary by hand on Linux and macOS, and check against the scenarios (SCEN-001 to SCEN-025).

## Rules for every work package

1. Change only the files of your own package. In `terminal.rs`, WP-D owns `convert_key` and WP-H owns the rest.
2. **Contracts are fixed.** Do not change the public items in `event.rs`, `widget/`, `data.rs`, or any public signature already in the skeleton. If one looks wrong, stop and report it instead of working around it. You may add private helpers, private fields, private modules inside your folder, and new public items that nothing else uses yet.
3. Remove `#[ignore]` from your package's tests and make them pass. The test vectors in the skeleton are part of the spec: do not change expected values. Add tests for the other behaviour your design describes.
4. `cargo test`, `cargo clippy --all-targets -- -D warnings` and `cargo fmt --check` must pass.
5. No new dependencies without asking. Available crates: ratatui 0.30 (crossterm through `ratatui::crossterm`), toml 1, serde, chrono 0.4, signal-hook 0.4, tempfile 3, unicode-width 0.2, shell-words 1, anyhow 1.
6. Never panic on user data or I/O errors. `unwrap`/`expect` are only for things that cannot happen, and must say why.
7. Widgets read the time only through `Ctx` and touch files only under the paths they resolve through `Ctx::storage`.

When all packages are done, remove the skeleton's `#![allow(...)]` in `lib.rs` and fix any warnings.
