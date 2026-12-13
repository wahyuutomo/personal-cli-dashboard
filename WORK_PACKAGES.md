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
