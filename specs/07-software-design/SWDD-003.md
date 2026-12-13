---
id: "SWDD-003"
type: software_detailed_design
name: "Layout algorithm"
description: "Size splitting, placement and required terminal size"
satisfies:
  - "SWREQ-006"
---

# Layout algorithm

Code: `src/layout.rs` (WP-C). Pure functions. Use `u32`/`u64` internally so nothing overflows.

## `split(total, sizes)`

1. `Cells(n)` asks for `n`. `Percent(p)` asks for `floor(total * p / 100)`. Call the sum of these requests `claimed`.
2. If `claimed > total`: each fixed and percent child gets `floor(request * total / claimed)`, and every `Fraction` child gets 0.
3. Otherwise: `remaining = total - claimed`, and each `Fraction(w)` child gets `floor(remaining * w / sum_of_weights)`.
4. `leftover = total - sum(assigned)` goes to the last `Fraction` child, or to the last child if there is none.
5. If `sizes` is empty, the result is empty.

The result always has `sizes.len()` entries and sums to exactly `total`.

## `compute(root, area)`

- The root gets the whole `area`.
- A container splits its width (`Columns`) or height (`Rows`) with `split`, and places the children one after another from its top-left corner. The other dimension is the container's own.
- Widgets are output in depth-first order, so `result[i].instance == InstanceId(i)`, matching `Node::widgets()`.
- Rectangles include the border.

## `required_size(root, outer_mins)`

- A widget needs `outer_mins[i]`, its inner minimum plus 2 for the border (`outer_min`).
- `Rows`: width is the largest child width, height is the sum of child heights.
- `Columns`: width is the sum of child widths, height is the largest child height.
- Fixed sizes are not taken into account. A `Cells(5)` child that is smaller than its widget's minimum gets the per-widget "too small" notice instead.

## How the core uses it (SWDD-006)

- If the terminal is smaller than `required_size` in either dimension, a full-screen notice shows the current and required sizes.
- Otherwise each widget is drawn in its placement. If a placement's inner area is smaller than that widget's `min_size`, the core draws "too small" in it.

## Tests

The vectors in `src/layout.rs`: `split_vectors`, `split_always_sums_to_total`, `compute_default_layout`, `compute_respects_area_origin` and `required_size_adds_along_and_maxes_across`. Also add a test with nested containers three levels deep.
