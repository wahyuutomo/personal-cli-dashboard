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

/// Splits `total` cells among children with the given sizes. The result always has one entry
/// per size and sums to exactly `total` (when `sizes` is non-empty). Algorithm: SWDD-003.
pub fn split(total: u16, sizes: &[SizeSpec]) -> Vec<u16> {
    todo!("SWDD-003")
}

/// Places every widget of the tree inside `area`. The root fills `area`; its size is ignored.
/// Output is in depth-first order, so `result[i].instance == InstanceId(i)`.
pub fn compute(root: &Node, area: Rect) -> Vec<Placement> {
    todo!("SWDD-003")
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
    todo!("SWDD-003")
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
    #[ignore = "SWDD-003: not implemented"]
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
    #[ignore = "SWDD-003: not implemented"]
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
    #[ignore = "SWDD-003: not implemented"]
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
    #[ignore = "SWDD-003: not implemented"]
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
    #[ignore = "SWDD-003: not implemented"]
    fn required_size_adds_along_and_maxes_across() {
        let mins = [
            MinSize { width: 20, height: 5 },  // todos
            MinSize { width: 22, height: 10 }, // calendar
            MinSize { width: 30, height: 6 },  // notes
        ];
        // columns: 20 + max(22, 30) = 50 wide; max(5, 10 + 6) = 16 high
        assert_eq!(required_size(&default_tree(), &mins), MinSize { width: 50, height: 16 });
    }
}
