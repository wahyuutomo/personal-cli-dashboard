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
    todo!("SWDD-005")
}

/// Tab, Shift-Tab, Alt-h/j/k/l, Alt-arrows. Checked before the focused widget sees the key.
pub fn focus_action(key: Key) -> Option<GlobalAction> {
    todo!("SWDD-005")
}

/// q, Ctrl-R, ?, Esc. Checked only after the focused widget returned `NotUsed`.
pub fn global_action(key: Key) -> Option<GlobalAction> {
    todo!("SWDD-005")
}

/// The widget to focus when moving `dir` from `rects[from]`, or `None`. Algorithm: SWDD-005.
pub fn neighbour(rects: &[Rect], from: usize, dir: Dir) -> Option<usize> {
    todo!("SWDD-005")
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
    #[ignore = "SWDD-005: not implemented"]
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
    #[ignore = "SWDD-005: not implemented"]
    fn neighbours_in_default_layout() {
        let r = default_rects();
        assert_eq!(neighbour(&r, 0, Dir::Right), Some(2)); // notes' centre is closer vertically
        assert_eq!(neighbour(&r, 0, Dir::Left), None);
        assert_eq!(neighbour(&r, 1, Dir::Left), Some(0));
        assert_eq!(neighbour(&r, 1, Dir::Down), Some(2));
        assert_eq!(neighbour(&r, 2, Dir::Up), Some(1));
        assert_eq!(neighbour(&r, 2, Dir::Down), None);
    }
}
