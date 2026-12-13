---
id: "SWDD-005"
type: software_detailed_design
name: "Input handling"
description: "Key conversion, focus movement, key routing, text input and confirmation"
satisfies:
  - "SWREQ-003"
  - "SWREQ-007"
  - "SWREQ-008"
---

# Input handling

Code (WP-D): `terminal::convert_key`, `src/app/focus.rs`, `src/ui/text_input.rs`, `src/ui/confirm.rs`. Key types: `src/event.rs`.

## `convert_key`

- Only `KeyEventKind::Press` events count; release and repeat events give `None`.
- `Char(c)`: `ctrl` and `alt` are taken from the modifiers. `shift` is always `false`, because crossterm already gives the shifted character. When `ctrl` is set, the character is lowercased.
- `BackTab` becomes `BackTab` with no modifiers.
- Enter, Esc, Backspace, Delete, Tab, the arrow keys, Home, End, PageUp and PageDown map one to one, keeping `alt` and `ctrl`.
- Everything else (function keys, media keys, etc.) gives `None`.

## Focus (`focus.rs`)

- `focus_action`: Tab → `FocusNext`; BackTab → `FocusPrev`; Alt+h/j/k/l and Alt+arrows → `Focus(dir)`.
- `global_action`: `q` → `Quit`; Ctrl-R → `Reload`; `?` → `ToggleHelp`; Esc → `DismissBanner`.
- `is_force_quit`: Ctrl-C.
- **`neighbour(rects, from, dir)`:**
  - A candidate must lie entirely on the `dir` side of `from`. For `Right`, that means `c.x >= f.right()`; the other directions are the mirror image.
  - Pick the candidate with the smallest score, compared in this order:
    1. the gap along `dir` (e.g. `c.x - f.right()`);
    2. the distance between the two centres across `dir`, measured in doubled coordinates so there are no fractions (e.g. `|2c.y + c.height - 2f.y - f.height|`);
    3. the index.
  - If there are no candidates, return `None`.

## Key routing (done by the core, SWDD-006)

1. `is_force_quit` → quit.
2. If the help overlay is open, any key closes it and is used up.
3. If the focused widget's `capturing_input()` is true, the widget gets the key, whatever it returns.
4. If `focus_action` matches, apply it.
5. Otherwise the focused widget's `handle_key` runs. If it returns `NotUsed`, the core tries `global_action`.

## `TextInput`

- Holds the text, the cursor as a char index, and an optional error.
- **Keys:**
  - Printable `Char` with no ctrl/alt inserts at the cursor.
  - Left and Right move the cursor; Home and Ctrl-A move to the start; End and Ctrl-E move to the end.
  - Backspace deletes before the cursor and Delete deletes at it.
  - Ctrl-U clears the text.
  - Enter: if the text is blank, set the error to `"Cannot be empty"` and return `Pending`; otherwise return `Submitted(text)`.
  - Esc returns `Cancelled`.
- Any key that changes the text clears the error. Other keys are ignored and return `Pending`.
- **`render(prompt, area, buf)`:**
  - Line 1 is the prompt followed by the text, scrolled sideways so the cursor stays visible. Widths are measured with unicode-width.
  - The cursor cell is shown in reverse video, using a space when the cursor is at the end.
  - Line 2 shows the error in red, if there is one and `area.height >= 2`.

## `Confirm`

- `y`/`Y` → `Yes`; `n`/`N`/Esc → `No`; anything else → `Pending`.
- Renders `<prompt> (y/n)` in yellow on one line.

## How widgets use them

A widget keeps an `Option<Mode>`, where the mode holds the open `TextInput` or `Confirm`. `capturing_input()` returns `mode.is_some()`. The widget saves room at the bottom of its area for the component: 2 lines for text input, 1 for a confirmation.

## Tests

The vectors in `focus.rs`, `text_input.rs`, `confirm.rs` and the `key_conversion` test in `terminal.rs`. Also add a test that a long value scrolls so the cursor stays visible in a narrow area.
