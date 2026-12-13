//! Focus movement and key bindings (SWDD-005, SWREQ-007). Pure functions.

use ratatui::layout::Rect;

use crate::event::{Key, KeyCode};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Dir {
    Left,
    Down,
    Up,
    Right,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GlobalAction {
    Quit,
    Reload,
    ToggleHelp,
    /// Esc: dismiss the config error banner.
    DismissBanner,
    FocusNext,
    FocusPrev,
    Focus(Dir),
}

/// Ctrl-C: quits from any state, even while a widget captures input.
pub fn is_force_quit(key: Key) -> bool {
    key.mods.ctrl && key.code == KeyCode::Char('c')
}

/// Tab, Shift-Tab, Alt-h/j/k/l, Alt-arrows. Checked before the focused widget sees the key.
pub fn focus_action(key: Key) -> Option<GlobalAction> {
    match key.code {
        KeyCode::Tab => return Some(GlobalAction::FocusNext),
        KeyCode::BackTab => return Some(GlobalAction::FocusPrev),
        _ => {}
    }
    if !key.mods.alt || key.mods.ctrl {
        return None;
    }
    let dir = match key.code {
        KeyCode::Char('h') | KeyCode::Left => Dir::Left,
        KeyCode::Char('j') | KeyCode::Down => Dir::Down,
        KeyCode::Char('k') | KeyCode::Up => Dir::Up,
        KeyCode::Char('l') | KeyCode::Right => Dir::Right,
        _ => return None,
    };
    Some(GlobalAction::Focus(dir))
}

/// q, Ctrl-R, ?, Esc. Checked only after the focused widget returned `NotUsed`.
pub fn global_action(key: Key) -> Option<GlobalAction> {
    let plain = !key.mods.ctrl && !key.mods.alt;
    match key.code {
        KeyCode::Char('q') if plain => Some(GlobalAction::Quit),
        KeyCode::Char('r') if key.mods.ctrl && !key.mods.alt => Some(GlobalAction::Reload),
        KeyCode::Char('?') if plain => Some(GlobalAction::ToggleHelp),
        KeyCode::Esc => Some(GlobalAction::DismissBanner),
        _ => None,
    }
}

/// The widget to focus when moving `dir` from `rects[from]`, or `None`. Algorithm: SWDD-005.
pub fn neighbour(rects: &[Rect], from: usize, dir: Dir) -> Option<usize> {
    let f = *rects.get(from)?;
    let (fx, fy) = (i32::from(f.x), i32::from(f.y));
    let (fr, fb) = (fx + i32::from(f.width), fy + i32::from(f.height));
    let (fcx2, fcy2) = (2 * fx + i32::from(f.width), 2 * fy + i32::from(f.height));

    rects
        .iter()
        .enumerate()
        .filter(|&(i, _)| i != from)
        .filter_map(|(i, c)| {
            let (cx, cy) = (i32::from(c.x), i32::from(c.y));
            let (cr, cb) = (cx + i32::from(c.width), cy + i32::from(c.height));
            // Lies entirely on the `dir` side of `from`, and the gap along `dir`.
            let gap = match dir {
                Dir::Right if cx >= fr => cx - fr,
                Dir::Left if cr <= fx => fx - cr,
                Dir::Down if cy >= fb => cy - fb,
                Dir::Up if cb <= fy => fy - cb,
                _ => return None,
            };
            // Distance between the centres across `dir`, in doubled coordinates.
            let across = match dir {
                Dir::Left | Dir::Right => (2 * cy + i32::from(c.height) - fcy2).abs(),
                Dir::Up | Dir::Down => (2 * cx + i32::from(c.width) - fcx2).abs(),
            };
            Some((gap, across, i))
        })
        .min()
        .map(|(_, _, i)| i)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn default_rects() -> Vec<Rect> {
        vec![
            Rect::new(0, 0, 40, 30),
            Rect::new(40, 0, 60, 12),
            Rect::new(40, 12, 60, 18),
        ]
    }

    #[test]
    fn bindings() {
        assert!(is_force_quit(Key::ctrl('c')));
        assert!(!is_force_quit(Key::char('c')));
        assert_eq!(focus_action(Key::new(KeyCode::Tab)), Some(GlobalAction::FocusNext));
        assert_eq!(focus_action(Key::new(KeyCode::BackTab)), Some(GlobalAction::FocusPrev));
        assert_eq!(
            focus_action(Key::alt(KeyCode::Char('h'))),
            Some(GlobalAction::Focus(Dir::Left))
        );
        assert_eq!(
            focus_action(Key::alt(KeyCode::Char('j'))),
            Some(GlobalAction::Focus(Dir::Down))
        );
        assert_eq!(
            focus_action(Key::alt(KeyCode::Char('k'))),
            Some(GlobalAction::Focus(Dir::Up))
        );
        assert_eq!(
            focus_action(Key::alt(KeyCode::Right)),
            Some(GlobalAction::Focus(Dir::Right))
        );
        assert_eq!(focus_action(Key::char('l')), None);
        assert_eq!(global_action(Key::char('q')), Some(GlobalAction::Quit));
        assert_eq!(global_action(Key::ctrl('r')), Some(GlobalAction::Reload));
        assert_eq!(global_action(Key::char('?')), Some(GlobalAction::ToggleHelp));
        assert_eq!(global_action(Key::new(KeyCode::Esc)), Some(GlobalAction::DismissBanner));
        assert_eq!(global_action(Key::char('x')), None);
    }

    #[test]
    fn neighbours_in_default_layout() {
        let r = default_rects();
        assert_eq!(neighbour(&r, 0, Dir::Right), Some(2)); // notes' centre is closer vertically
        assert_eq!(neighbour(&r, 0, Dir::Left), None);
        assert_eq!(neighbour(&r, 1, Dir::Left), Some(0));
        assert_eq!(neighbour(&r, 1, Dir::Down), Some(2));
        assert_eq!(neighbour(&r, 2, Dir::Up), Some(1));
        assert_eq!(neighbour(&r, 2, Dir::Down), None);
    }

    #[test]
    fn neighbour_out_of_range_is_none() {
        assert_eq!(neighbour(&default_rects(), 9, Dir::Right), None);
        assert_eq!(neighbour(&[], 0, Dir::Down), None);
    }

    #[test]
    fn neighbour_prefers_smaller_gap_over_centre_distance() {
        // Two candidates to the right: one touching (gap 0, far off-centre), one with a gap of 5
        // but centred on the same row.
        let rects = [
            Rect::new(0, 0, 10, 10),
            Rect::new(10, 9, 10, 2),  // gap 0, centre far below
            Rect::new(15, 0, 10, 10), // gap 5, centred
        ];
        assert_eq!(neighbour(&rects, 0, Dir::Right), Some(1));
    }

    #[test]
    fn neighbour_ties_break_on_index() {
        let rects = [
            Rect::new(10, 0, 10, 10),
            Rect::new(0, 0, 10, 10),
            Rect::new(0, 0, 10, 10),
        ];
        // Both candidates sit identically to the left of index 0 in the same position.
        assert_eq!(neighbour(&rects, 0, Dir::Left), Some(1));
    }
}
