# Work packages: V1 implementation

The plan for implementing the skeleton crate with sub-agents. The design behind it is SWDD-001 (`specs/07-software-design/SWDD-001.md`). This file adds **who does what, on which model, in which order**. Edit the **Model** and **Status** columns freely.

## Model assignments

Rule of thumb: use **Haiku** when the design spells out the behaviour and the tests pin it down (pure functions, clear test cases). Use **Sonnet** when the agent must make judgement calls the tests can't fully check (state machines, file system edge cases, terminal handling, integrating several modules). No package needs Opus. The main session (Opus) only reviews and integrates.

| WP | Scope | Files | Design | Size | Model | Why this model | Status |
|---|---|---|---|---|---|---|---|
| A | Paths & storage | `src/paths.rs`, `src/storage.rs` | SWDD-007 | S | **Haiku** | Short functions with exact rules and test cases. The one tricky part, safe-write order, is spelled out step by step | merged (b089a6a) |
| B | Config parsing | `src/config/` | SWDD-004 | M | **Sonnet** | Getting line numbers from toml spans, and collecting every error without stopping, needs knowledge of the toml crate and judgement | merged (c26ba71) |
| C | Layout engine | `src/layout.rs` | SWDD-003 | S | **Haiku** | A pure algorithm described step by step, with exact test cases | merged (f3a7127) |
| D | Input & UI components | `src/app/focus.rs`, `src/ui/`, `terminal::convert_key` | SWDD-005 | M | **Haiku** | Each function is small and fully specified. Text-input drawing is the only fiddly part, and it has a test | merged (656271b) |
| E | Todos widget | `src/widgets/todos/` | SWDD-008 | L | **Sonnet** | A modal state machine, saving and reloading, and keeping selections stable. The byte-exact file round trip is unforgiving | merged (0f53412) |
| F | Calendar widget | `src/widgets/calendar/` | SWDD-009 | M | **Haiku** | The date logic is pure, with test cases. Drawing is a fixed grid with listed styles. The calendar stores no data | merged (1aa4644) |
| G | Notes widget | `src/widgets/notes/` | SWDD-010 | L | **Sonnet** | File system edge cases (renames that only change case, trash, partial UTF-8), the editor hand-off and the most UI states | merged (198d0e3) |
| H | Runtime: event loop & terminal | `src/app/mod.rs`, `src/terminal.rs`, `src/main.rs` | SWDD-006 | L | **Sonnet** | Terminal restore on every exit, signals, the panic hook, reloads and running external programs. A mistake here leaves the user's terminal broken | merged (f25035f) |
| I | Integration & review | whole crate | SWDD-001 | – | **Main session (Opus)** | Joins the work packages together, runs the full suite, removes the skeleton's `allow`s, tries the app by hand. It reviews the code; it doesn't write packages | done |

**Split:** 4 packages on Haiku (A, C, D, F) and 4 on Sonnet (B, E, G, H).

**Escalation:** if a Haiku package still has failing tests after its run, or its code breaks a rule in SWDD-001, re-run that package once on Sonnet. Don't go straight to Opus: if Sonnet fails too, the design is probably unclear, so fix the SWDD instead.

## Order

| Wave | Packages (in parallel) | Starts when |
|---|---|---|
| 0 | Prerequisites (below) | You approve this plan |
| 1 | A, B, C, D | Wave 0 is done |
| 2 | E, F, G, H | All of wave 1 is merged and `cargo test` passes |
| 3 | I | All of wave 2 is merged |

Wave 2 packages E, F and G only need wave 1's `ui/` and `storage`, and H needs all of wave 1. So nothing in wave 2 can start early without risking work against unfinished code.

## Wave 0: prerequisites

1. **Commit the specs and skeleton on `dev`.** Each agent works in its own git worktree (`isolation: worktree`), which starts from the committed `HEAD`, so uncommitted work would not reach the agents. `.gitignore` excludes `target/`.
2. The main session reviews each package and merges it into `dev` as one commit. `dev` is merged into `main` when you decide.

## Instructions given to every agent

Kept short on purpose. Agents start with no context, and longer prompts cost more. All the detail is in the files the prompt points to.

```text
Implement work package <WP> of the cli-dashboard crate.
Read: CLAUDE.md, specs/07-software-design/SWDD-001.md (rules), <SWDD file> (your design),
and the skeleton files you own: <files>.
Only edit those files. Remove #[ignore] from their tests and make them pass without changing
expected values; add the extra tests your SWDD lists.
Done when: cargo test, cargo clippy --all-targets -- -D warnings and cargo fmt --check pass.
If a contract or test vector looks wrong, stop and report it instead of working around it.
Reply with: what you implemented, any deviations, and anything you were unsure about.
```

## Definition of done (per package)

- [ ] Only the package's own files changed
- [ ] No `todo!()` left in the package's files, and no `#[ignore]` on its tests
- [ ] The extra tests listed in its SWDD are written
- [ ] `cargo test`, `cargo clippy --all-targets -- -D warnings` and `cargo fmt --check` pass
- [ ] Reviewed by the main session and merged

---

# Work packages: scheduled todos and reminders (v0.2)

Reminders are todos with a due time, not a separate widget. Design: SWDD-011 (pure schedule and view logic), SWDD-008 (widget), SWDD-006 and SWDD-002 (red-border attention cue, no sound). The rules, prompt template and definition of done are the same as for V1 above.

| WP | Scope | Files | Design | Size | Model | Why this model | Status |
|---|---|---|---|---|---|---|---|
| R0 | Skeleton: `Widget::attention()` (default 0); `Due`/`Repeat`/`EntryError` types and stubs in `model.rs`; `schedule.rs` with `todo!()` stubs; SWDD-011 vectors as `#[ignore]`d tests; `mod.rs` patched only so it compiles | `src/widget/mod.rs`, `src/widgets/todos/` | SWDD-002, SWDD-011 | S | **Main session** | Contract change, must exist before the agents start | done (6d1c8f1) |
| J | Due times, entry shortcuts, repeats, status, views | `src/widgets/todos/model.rs`, `src/widgets/todos/schedule.rs` | SWDD-011 | M | **Haiku** | Pure functions, each pinned by a table of exact vectors | merged (ac13a3b) |
| K | Red border while `attention() > 0` | `src/app/mod.rs` | SWDD-006 | XS | **Haiku** | One style rule plus one test | merged (e4a5417) |
| L | Todos widget: grouped view, periods, notice, snooze, repeat, `J`/`K` limits, the updated V1 tests | `src/widgets/todos/mod.rs` | SWDD-008 | L | **Sonnet** | A state machine whose selection follows tasks through a re-sorted, grouped list; drawing; updating the existing tests to the new vectors | merged (d6377cc) |
| R-I | Integration: README (format, keys, periods), `scripts/smoke.py` checks, sweep for `todo!()`/`#[ignore]`, try the binary | whole crate | SWDD-001 | – | **Main session** | Review and integrate only | done |

**Split:** 2 packages on Haiku (J, K), 1 on Sonnet (L). If a Haiku package fails, re-run it once on Sonnet.

| Wave | Packages (in parallel) | Starts when |
|---|---|---|
| R0 | Skeleton, committed on `dev` after the spec commit | The owner approves the specs |
| R1 | J, K | R0 is committed |
| R2 | L | J is merged (L uses the schedule functions) |
| R3 | R-I | K and L are merged |

**Format compatibility:** existing `todos.md` files read the same (`due:YYYY-MM-DD` is unchanged), but the todos format is still pre-1.0. The default period is the next 7 days, so the Todos title changes from `Todos (3/7)` to `Todos: 7 days (3/7)`; `scripts/smoke.py` is updated in R-I.
