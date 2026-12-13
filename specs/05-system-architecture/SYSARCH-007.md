---
id: "SYSARCH-007"
type: system_architecture
name: "Input and focus"
description: "Input and focus"
platform: "Rust binary (Linux, macOS)"
satisfies:
  - "SYSREQ-011"
  - "SYSREQ-012"
  - "SYSREQ-013"
  - "SYSREQ-014"
  - "SYSREQ-015"
---

# Input and focus

Decides which widget has focus and where each key press goes.

**Focus:** exactly one focused widget, drawn with a highlighted border.
- Tab and Shift-Tab step through widgets in layout order.
- Alt-h/j/k/l and Alt with the arrow keys pick the nearest widget in that direction, measured from the centre of the focused rectangle using the rectangles from SYSARCH-005.

**Key routing:**
1. Ctrl-C always quits.
2. An open overlay (help or error banner) handles the key first.
3. If the focused widget is `capturing_input`, it gets every key.
4. Otherwise the focus keys are handled, then the key goes to the focused widget.
5. If the widget does not use the key, the global bindings run: q quits, Ctrl-R reloads and ? shows help.

**Help overlay:** lists the global bindings and the focused widget's `key_help`. Any key closes it.

**Shared components** that widgets embed:
- *Text input:* a single-line editor supporting Enter, Esc, Left, Right, Backspace, Ctrl-A, Ctrl-E and Ctrl-U. It rejects empty or whitespace-only text and can show an error below the line (used for due dates and note titles).
- *Confirmation:* a y/n prompt (used for deletes).

While either one is open, its widget reports `capturing_input`.
