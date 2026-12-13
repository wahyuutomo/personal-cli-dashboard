---
id: "SWDD-002"
type: software_detailed_design
name: "Widget contract"
description: "Widget trait, Ctx, registry and shared data types"
satisfies:
  - "SWREQ-001"
  - "SWREQ-002"
  - "SWREQ-009"
  - "SWREQ-017"
---

# Widget contract

Already written: `src/widget/mod.rs`, `src/widget/registry.rs` and `src/data.rs`. This item explains the rules the code alone does not show.

**Lifecycle:** `Registry::get(type)(options)` → `start(ctx)` → any mix of `draw`, `handle_key`, `tick` and `external_finished`. On reload, every instance is dropped and new ones are built and started. Widgets keep no state across a reload except what is in their files.

**Responsibilities:**

| Who | Does |
|---|---|
| Core | Draws the border and the `title()`, highlights the focused border, draws the border red while `attention()` is above 0 (SWDD-006), works out the inner area, shows "too small" when the inner area is below `min_size()`, and turns an `OptionsError` into a config error at the node's line |
| Widget | Draws inside the inner area, shows its own errors there, reads and writes only its own files |

**`InstanceId`** is the widget's index in depth-first layout order. It is what `SharedData` stores data under. It changes on reload, which is fine because `SharedData` is cleared then.

**`Ctx`:**
- `now()` is local time, read once per event by the core.
- `publish_dated(items)` replaces this widget's items. The `source` field is overwritten with the caller's ID, so a widget cannot publish as another.
- `data()` is read-only.
- In `draw`, the core passes `&Ctx`, so publishing while drawing is impossible.

**`KeyOutcome`:** widgets return `NotUsed` for any key they don't bind, so global keys (q, ?, Esc, Ctrl-R) work. While `capturing_input()` is true, the widget gets every key except Ctrl-C and should return `Used`.

**`attention()`:** optional, 0 by default. It returns how many things need the user now; the Todos widget returns its number of due timed todos. The core calls it on every draw, so it must be cheap. The core never makes a sound.

**`Action::RunExternal`:** the core runs the program with the terminal handed over (SWDD-006), then calls `external_finished` on the same instance with the result.

**Adding a widget type:** create `src/widgets/<name>/mod.rs` with `pub fn construct(&toml::Table) -> Result<Box<dyn Widget>, OptionsError>`, then add one `register` line in `Registry::builtin`.

**Option parsing convention, for all widgets:** unknown keys are errors (`OptionsError::new(key, "unknown option")`), and so are values of the wrong type (`"expected a boolean"` etc.).
