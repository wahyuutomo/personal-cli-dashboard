//! Layout engine (SWDD-003, SWREQ-006, SYSARCH-005). Pure functions, no terminal access.

use ratatui::layout::Rect;

use crate::config::{Direction, Node, SizeSpec};
use crate::widget::{InstanceId, MinSize};

/// Width/height of the border the core draws around every widget, per side.
pub const BORDER: u16 = 1;

/// A widget's place on screen, including its border.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Placement {
    pub instance: InstanceId,
    pub area: Rect,
}

/// The cells a child asks for before any shrinking. Fraction children ask for nothing up front.
fn request(size: SizeSpec, total: u64) -> u64 {
    match size {
        SizeSpec::Cells(n) => n as u64,
        SizeSpec::Percent(p) => total * p as u64 / 100,
        SizeSpec::Fraction(_) => 0,
    }
}

/// Splits `total` cells among children with the given sizes. The result always has one entry
/// per size and sums to exactly `total` (when `sizes` is non-empty). Algorithm: SWDD-003.
pub fn split(total: u16, sizes: &[SizeSpec]) -> Vec<u16> {
    if sizes.is_empty() {
        return Vec::new();
    }
    let total = total as u64;
    let claimed: u64 = sizes.iter().map(|&s| request(s, total)).sum();
    let mut out = vec![0u64; sizes.len()];

    if claimed > total {
        // Overflow: fixed and percent children shrink in proportion; fr children get nothing.
        for (slot, &size) in out.iter_mut().zip(sizes) {
            if !matches!(size, SizeSpec::Fraction(_)) {
                *slot = request(size, total) * total / claimed;
            }
        }
    } else {
        // Fixed and percent children get what they asked for; fr children share the rest.
        let remaining = total - claimed;
        let weights: u64 = sizes
            .iter()
            .map(|&s| match s {
                SizeSpec::Fraction(w) => w as u64,
                _ => 0,
            })
            .sum();
        for (slot, &size) in out.iter_mut().zip(sizes) {
            *slot = match size {
                SizeSpec::Fraction(w) if weights > 0 => remaining * w as u64 / weights,
                SizeSpec::Fraction(_) => 0,
                _ => request(size, total),
            };
        }
    }

    // Rounding leftovers go to the last fr child, or to the last child if there is none.
    let used: u64 = out.iter().sum();
    let target = sizes
        .iter()
        .rposition(|s| matches!(s, SizeSpec::Fraction(_)))
        .unwrap_or(sizes.len() - 1);
    out[target] += total - used;

    // Every entry is at most `total`, which fits in u16.
    out.into_iter().map(|x| x as u16).collect()
}

/// Places every widget of the tree inside `area`. The root fills `area`; its size is ignored.
/// Output is in depth-first order, so `result[i].instance == InstanceId(i)`.
pub fn compute(root: &Node, area: Rect) -> Vec<Placement> {
    let mut out = Vec::new();
    let mut next = 0;
    place(root, area, &mut next, &mut out);
    out
}

/// Appends the placements of `node` (inside `area`) to `out`. `next` is the next instance index.
fn place(node: &Node, area: Rect, next: &mut usize, out: &mut Vec<Placement>) {
    match node {
        Node::Widget { .. } => {
            out.push(Placement {
                instance: InstanceId(*next),
                area,
            });
            *next += 1;
        }
        Node::Container {
            direction, children, ..
        } => {
            let sizes: Vec<SizeSpec> = children.iter().map(Node::size).collect();
            let along = match direction {
                Direction::Columns => area.width,
                Direction::Rows => area.height,
            };
            let parts = split(along, &sizes);
            let mut offset: u16 = 0;
            for (child, len) in children.iter().zip(parts) {
                let child_area = match direction {
                    Direction::Columns => Rect::new(area.x.saturating_add(offset), area.y, len, area.height),
                    Direction::Rows => Rect::new(area.x, area.y.saturating_add(offset), area.width, len),
                };
                place(child, child_area, next, out);
                // The parts sum to `along`, so this cannot overflow.
                offset += len;
            }
        }
    }
}

/// A widget's inner minimum plus its border.
pub fn outer_min(inner: MinSize) -> MinSize {
    MinSize {
        width: inner.width + 2 * BORDER,
        height: inner.height + 2 * BORDER,
    }
}

/// Smallest terminal size the whole layout needs. `outer_mins[i]` is the outer minimum of
/// `InstanceId(i)`. Along a container's direction the children's minimums add up; across it
/// the largest one counts.
pub fn required_size(root: &Node, outer_mins: &[MinSize]) -> MinSize {
    let mut next = 0;
    let (width, height) = need(root, outer_mins, &mut next);
    MinSize {
        width: u16::try_from(width).unwrap_or(u16::MAX),
        height: u16::try_from(height).unwrap_or(u16::MAX),
    }
}

/// Returns `(width, height)` needed by `node`. `next` is the next instance index.
fn need(node: &Node, outer_mins: &[MinSize], next: &mut usize) -> (u32, u32) {
    match node {
        Node::Widget { .. } => {
            // A missing entry means no minimum is known for that widget, so it needs nothing.
            let min = outer_mins.get(*next).copied().unwrap_or_default();
            *next += 1;
            (min.width as u32, min.height as u32)
        }
        Node::Container {
            direction, children, ..
        } => {
            let (mut sum_w, mut max_w, mut sum_h, mut max_h) = (0u32, 0u32, 0u32, 0u32);
            for child in children {
                let (w, h) = need(child, outer_mins, next);
                sum_w += w;
                max_w = max_w.max(w);
                sum_h += h;
                max_h = max_h.max(h);
            }
            match direction {
                Direction::Rows => (max_w, sum_h),
                Direction::Columns => (sum_w, max_h),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use SizeSpec::*;

    fn w(size: SizeSpec, t: &str) -> Node {
        Node::Widget {
            size,
            widget_type: t.into(),
            options: toml::Table::new(),
            line: 0,
        }
    }

    fn c(size: SizeSpec, direction: Direction, children: Vec<Node>) -> Node {
        Node::Container {
            size,
            direction,
            children,
            line: 0,
        }
    }

    /// The default layout: todos | (calendar / notes).
    fn default_tree() -> Node {
        c(
            Fraction(1),
            Direction::Columns,
            vec![
                w(Percent(40), "todos"),
                c(
                    Fraction(1),
                    Direction::Rows,
                    vec![w(Cells(12), "calendar"), w(Fraction(1), "notes")],
                ),
            ],
        )
    }

    #[test]
    fn split_vectors() {
        assert_eq!(split(100, &[Percent(40), Fraction(1)]), vec![40, 60]);
        assert_eq!(split(100, &[Cells(20), Fraction(1), Fraction(2)]), vec![20, 26, 54]);
        assert_eq!(split(50, &[Cells(12), Fraction(1)]), vec![12, 38]);
        assert_eq!(split(30, &[Cells(12), Fraction(1), Cells(5)]), vec![12, 13, 5]);
        assert_eq!(split(7, &[Fraction(1), Fraction(1), Fraction(1)]), vec![2, 2, 3]);
        // No fr child: leftover goes to the last child.
        assert_eq!(split(100, &[Percent(30), Percent(30)]), vec![30, 70]);
        // Fixed + percent overflow: shrink proportionally, then leftover to the last child.
        assert_eq!(split(10, &[Cells(8), Percent(50)]), vec![6, 4]);
        // Overflow starves fr children.
        assert_eq!(split(10, &[Cells(20), Fraction(1)]), vec![10, 0]);
        assert_eq!(split(0, &[Fraction(1)]), vec![0]);
        assert_eq!(split(5, &[]), Vec::<u16>::new());
    }

    #[test]
    fn split_always_sums_to_total() {
        let cases: &[&[SizeSpec]] = &[
            &[Percent(33), Percent(33), Percent(33)],
            &[Cells(3), Percent(50), Fraction(2), Fraction(5)],
            &[Cells(1000), Cells(1000)],
            &[Percent(100), Percent(100)],
        ];
        for sizes in cases {
            for total in [0u16, 1, 7, 80, 333, u16::MAX] {
                let out = split(total, sizes);
                assert_eq!(out.len(), sizes.len());
                assert_eq!(
                    out.iter().map(|&x| x as u32).sum::<u32>(),
                    total as u32,
                    "{sizes:?} @ {total}"
                );
            }
        }
    }

    #[test]
    fn split_zero_weights_still_sums_to_total() {
        // Config requires weights >= 1, but the function must not divide by zero anyway.
        assert_eq!(split(10, &[Fraction(0), Fraction(0)]), vec![0, 10]);
        assert_eq!(split(10, &[Cells(3), Fraction(0)]), vec![3, 7]);
    }

    #[test]
    fn compute_default_layout() {
        let out = compute(&default_tree(), Rect::new(0, 0, 100, 30));
        assert_eq!(
            out,
            vec![
                Placement {
                    instance: InstanceId(0),
                    area: Rect::new(0, 0, 40, 30)
                },
                Placement {
                    instance: InstanceId(1),
                    area: Rect::new(40, 0, 60, 12)
                },
                Placement {
                    instance: InstanceId(2),
                    area: Rect::new(40, 12, 60, 18)
                },
            ]
        );
    }

    #[test]
    fn compute_respects_area_origin() {
        let out = compute(&w(Fraction(1), "notes"), Rect::new(5, 3, 20, 10));
        assert_eq!(
            out,
            vec![Placement {
                instance: InstanceId(0),
                area: Rect::new(5, 3, 20, 10)
            }]
        );
    }

    #[test]
    fn compute_nested_three_levels_deep() {
        // Rows[ Columns[ Rows[ A(5), B(fr) ] (fr), C(25%) ] (fr), D(4) ] in (2,1) 40x20.
        let tree = c(
            Fraction(1),
            Direction::Rows,
            vec![
                c(
                    Fraction(1),
                    Direction::Columns,
                    vec![
                        c(
                            Fraction(1),
                            Direction::Rows,
                            vec![w(Cells(5), "todos"), w(Fraction(1), "calendar")],
                        ),
                        w(Percent(25), "notes"),
                    ],
                ),
                w(Cells(4), "todos"),
            ],
        );
        let out = compute(&tree, Rect::new(2, 1, 40, 20));
        assert_eq!(out.len(), tree.widgets().len());
        assert_eq!(
            out,
            vec![
                Placement {
                    instance: InstanceId(0),
                    area: Rect::new(2, 1, 30, 5)
                },
                Placement {
                    instance: InstanceId(1),
                    area: Rect::new(2, 6, 30, 11)
                },
                Placement {
                    instance: InstanceId(2),
                    area: Rect::new(32, 1, 10, 16)
                },
                Placement {
                    instance: InstanceId(3),
                    area: Rect::new(2, 17, 40, 4)
                },
            ]
        );
    }

    #[test]
    fn required_size_adds_along_and_maxes_across() {
        let mins = [
            MinSize { width: 20, height: 5 },  // todos
            MinSize { width: 22, height: 10 }, // calendar
            MinSize { width: 30, height: 6 },  // notes
        ];
        // columns: 20 + max(22, 30) = 50 wide; max(5, 10 + 6) = 16 high
        assert_eq!(required_size(&default_tree(), &mins), MinSize { width: 50, height: 16 });
    }

    #[test]
    fn required_size_nested_three_levels_deep() {
        // Same tree as compute_nested_three_levels_deep.
        let tree = c(
            Fraction(1),
            Direction::Rows,
            vec![
                c(
                    Fraction(1),
                    Direction::Columns,
                    vec![
                        c(
                            Fraction(1),
                            Direction::Rows,
                            vec![w(Cells(5), "todos"), w(Fraction(1), "calendar")],
                        ),
                        w(Percent(25), "notes"),
                    ],
                ),
                w(Cells(4), "todos"),
            ],
        );
        let mins = [
            MinSize { width: 8, height: 1 },  // A: outer 10 x 3
            MinSize { width: 10, height: 2 }, // B: outer 12 x 4
            MinSize { width: 3, height: 3 },  // C: outer 5 x 5
            MinSize { width: 6, height: 1 },  // D: outer 8 x 3
        ]
        .map(outer_min);
        // Rows[A, B]: 12 wide, 7 high. Columns[that, C]: 17 wide, 7 high.
        // Rows[Columns, D]: 17 wide, 7 + 3 = 10 high.
        assert_eq!(required_size(&tree, &mins), MinSize { width: 17, height: 10 });
    }

    #[test]
    fn required_size_ignores_fixed_sizes() {
        // A Cells(5) child smaller than its widget's minimum still counts the widget's minimum.
        let tree = c(
            Fraction(1),
            Direction::Columns,
            vec![w(Cells(5), "notes"), w(Fraction(1), "todos")],
        );
        let mins = [MinSize { width: 20, height: 4 }, MinSize { width: 10, height: 9 }];
        assert_eq!(required_size(&tree, &mins), MinSize { width: 30, height: 9 });
    }
}
