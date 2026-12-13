---
id: "SYSARCH-005"
type: system_architecture
name: "Layout engine"
description: "Layout engine"
platform: "Rust binary (Linux, macOS)"
satisfies:
  - "SYSREQ-007"
  - "SYSREQ-008"
  - "SYSREQ-016"
  - "SYSREQ-017"
---

# Layout engine

Turns the layout tree from the config into one screen rectangle per widget.

- **Input:** the layout tree (SYSARCH-004), the terminal size, and each widget's minimum size (SYSARCH-006).
- **Output:** a list of (widget instance, rectangle) pairs in layout order. SYSARCH-007 uses this order for focus.
- **Sizing, per container along its direction:**
    1. Fixed sizes (`20`) take their cells first.
    2. Percentages (`"40%"`) take their share of the container.
    3. Fractions (`"1fr"`, `"2fr"`) split what is left in proportion.
    4. Rounding leftovers go to the last fraction child, or to the last child if there is none, so the children always fill the container exactly.
    5. If fixed sizes and percentages add up to more than the container, they are shrunk in proportion.
- A pure function with no terminal access, so every sizing rule can be unit-tested.
- **Recalculated** on every resize and on reload.
- **Too small:** if a widget's rectangle is below its minimum size, the core draws a "too small" notice in that rectangle and does not call the widget's draw. If the whole terminal is smaller than the root container's minimum size (the minimum sizes added up along each direction), a single full-screen notice shows the current and required sizes.
