---
id: "SWDD-006"
type: software_detailed_design
name: "Runtime: terminal session and event loop"
description: "Startup, event loop, drawing, reload, external programs and terminal restore"
satisfies:
  - "SWREQ-011"
  - "SWREQ-017"
---

# Runtime: terminal session and event loop

Code (WP-H): `src/app/mod.rs`, `src/terminal.rs` (except `convert_key`), `src/main.rs`.

## Structure

Split the code into a **testable `App`** and a **thin `run`**:
- `App` holds the config, registry, widgets (`Vec<Box<dyn Widget>>`), placements, focus index, help-open flag, banner errors (`Vec<ConfigError>`), `SharedData`, `Storage` and the config path. It has:
    - `handle_event(&mut self, ev, now) -> Option<Action>` (plus a quit flag);
    - `render(&mut self, frame, now)`;
    - `external_finished(&mut self, result, now)`.
- `run(args)` builds the `App`, enters the `Tui` and loops. Tests drive `App` with `ratatui::backend::TestBackend` and never need a real terminal.

## Startup

1. `env = Env::from_process()`; `path = config_file(&env, args.config)`.
2. `write_default_if_missing(path)`. If it fails, add a banner error and carry on.
3. `load(path, registry.names())`. If that fails, put the errors in the banner and use `default_config()`.
4. Build the widgets: for each `Node::Widget` in `widgets()` order, call the constructor. Any `OptionsError` becomes a `ConfigError` at the node's line, with the message `"<type>: <error>"`. If any widget fails, the whole config counts as invalid, as in step 3.
5. Create `Storage::new(data_dir(&env), env)` and `SharedData::new()`, then call `start` on each widget, in order.
6. `Tui::enter()`, compute the placements, draw.

## Loop

```
loop:
  timeout = time until next tick (ticks every 1 s)
  match tui.next_event(timeout):
    Some(Key)       -> route (SWDD-005); may quit, or return an Action
    Some(Resize)    -> recompute placements
    Some(Terminate) -> quit
    None            -> if the tick is due: tick every widget
  if Action::RunExternal(cmd): result = tui.run_external(&cmd); app.external_finished(result)
  if anything changed: draw
```

- `now = chrono::Local::now().naive_local()` is read once per iteration.
- A `Ctx` is built per widget call: `Ctx::new(InstanceId(i), now, &mut data, &storage)`.
- `next_event` caps its poll at 250 ms, so signal flags are seen quickly while the app is otherwise idle.
- A tick always redraws, because time-based styling such as overdue colours may have changed.

## Drawing

- **Terminal too small** (below `required_size`): clear the screen and show a centred `Terminal too small: WxH, need WxH`.
- **Otherwise, for each placement:**
    - Draw a `Block` with all borders and the title `widget.title()`. Border style: if `widget.attention() > 0`, red, plus bold when focused; otherwise cyan and bold when focused, plain when not. Nothing else signals attention: no bell, no sound.
    - Take `inner = block.inner(area)`. If `inner` is below `min_size`, show a centred `too small`; otherwise call `widget.draw(inner, buf, focused, &ctx)`.
- **Banner:** if there are banner errors, the top row of the screen shows `Config error: <first error> (+N more) — Esc to dismiss` in white on red. While the banner is showing, the layout fills the screen below it (one row lower and one row shorter), so it never hides widget titles, and the required terminal height counts the banner row. Placements are recalculated when the banner appears or is dismissed.
- **Help:** a centred popup (`Clear` underneath). It lists the global keys first (Tab/Shift-Tab, Alt+h/j/k/l, Ctrl-R, ?, q), then the focused widget's `key_help()`.

## Reload (Ctrl-R)

1. Load and build the new widgets as in startup steps 3 and 4, without touching the current state.
2. **If it fails:** set the banner errors and keep everything else.
3. **If it works:** `data.clear()`, swap in the new config and widgets, call `start` on each, and recompute the placements. Keep the focus index if it is still in range, otherwise use 0. Clear the banner.

## Tui (terminal.rs)

- **`enter`:**
    - Install the panic hook: `restore()`, then call the previous hook.
    - Register SIGTERM, SIGINT and SIGHUP with `signal_hook::flag::register` on the shared `terminate` flag.
    - `enable_raw_mode`, `EnterAlternateScreen`, `Hide`, then `Terminal::new`.
    - If any step fails, call `restore()` and return the error.
- **`restore`:** `disable_raw_mode`, `LeaveAlternateScreen`, `Show`. Ignore all errors. Safe to call twice.
- **`next_event`:**
    - If the `terminate` flag is set, return `Terminate`.
    - Otherwise `event::poll(min(timeout, 250ms))`, then `read`.
    - A key event goes through `convert_key`, and a resize event becomes `Resize`. Everything else gives `None`.
- **`run_external`:**
    1. Leave the TUI (as `restore`).
    2. Run `Command::new(program).args(args).status()`.
    3. Re-enter: raw mode, alternate screen, hide cursor.
    4. Drain input with `poll(0)`/`read`.
    5. Call `terminal.clear()` to force a full redraw.
    6. Map the result: `Ok(status)` → `Exited { success, code }`; `Err(e)` → `FailedToStart(e.to_string())`.
- **`main`:** `Args::parse_from`. On an argument error, print the usage and exit with code 2. Otherwise call `run`. Errors from `run` are printed after the terminal has been restored (dropping `Tui` restores it).

## Tests (with TestBackend)

- The default layout draws three bordered widgets titled Todos, Calendar and Notes. Use a temp data folder through `Storage` built from a test `Env`. Inject the config path rather than reading the process environment.
- Tab cycles focus and wraps; Shift-Tab goes backwards.
- A widget with `capturing_input() == true` gets `q`, and the app does not quit. Ctrl-C still quits.
- Reloading an invalid config keeps the layout and shows the banner; Esc dismisses it.
- A terminal smaller than the required size shows the too-small notice.
- `Args` vectors in `src/app/mod.rs`.
- A fake widget with `attention() == 2` gets a red border, and a red bold border when focused; with `attention() == 0` the focused border is still cyan and bold.

Use small fake widgets (implementing `Widget`) in the tests where real widgets are not needed.
