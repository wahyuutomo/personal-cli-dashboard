//! Todos widget (SWDD-008, SYSARCH-010). Widget type `todos`.

pub mod model;

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;

use crate::event::Key;
use crate::widget::{Ctx, KeyHelp, KeyOutcome, MinSize, OptionsError, Widget};

pub const DEFAULT_FILE: &str = "todos.md";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Options {
    /// `file`: path to the todos file; `None` = `<data dir>/todos.md`.
    pub file: Option<String>,
    /// `show_completed`: initial state of the `h` toggle. Default `true`.
    pub show_completed: bool,
}

/// Unknown keys and wrong value types are errors.
pub fn parse_options(table: &toml::Table) -> Result<Options, OptionsError> {
    todo!("SWDD-008")
}

pub fn construct(table: &toml::Table) -> Result<Box<dyn Widget>, OptionsError> {
    Ok(Box::new(TodosWidget::new(parse_options(table)?)))
}

pub const KEY_HELP: &[KeyHelp] = &[
    KeyHelp {
        keys: "j/k ↓/↑",
        action: "Move selection",
    },
    KeyHelp {
        keys: "g/G",
        action: "First / last",
    },
    KeyHelp {
        keys: "a",
        action: "Add todo (due:YYYY-MM-DD, due:today, due:tomorrow)",
    },
    KeyHelp {
        keys: "e/Enter",
        action: "Edit todo",
    },
    KeyHelp {
        keys: "Space/x",
        action: "Toggle done",
    },
    KeyHelp {
        keys: "d",
        action: "Delete todo",
    },
    KeyHelp {
        keys: "J/K",
        action: "Move todo down / up",
    },
    KeyHelp {
        keys: "h",
        action: "Show / hide done todos",
    },
];

/// Internal state is up to the implementer (SWDD-008 lists what it must cover).
pub struct TodosWidget {
    options: Options,
}

impl TodosWidget {
    pub fn new(options: Options) -> Self {
        Self { options }
    }
}

impl Widget for TodosWidget {
    fn title(&self) -> String {
        todo!("SWDD-008")
    }

    fn start(&mut self, ctx: &mut Ctx) {
        todo!("SWDD-008")
    }

    fn draw(&mut self, area: Rect, buf: &mut Buffer, focused: bool, ctx: &Ctx) {
        todo!("SWDD-008")
    }

    fn handle_key(&mut self, key: Key, ctx: &mut Ctx) -> KeyOutcome {
        todo!("SWDD-008")
    }

    fn capturing_input(&self) -> bool {
        todo!("SWDD-008")
    }

    fn tick(&mut self, ctx: &mut Ctx) {
        todo!("SWDD-008")
    }

    fn min_size(&self) -> MinSize {
        MinSize { width: 20, height: 3 }
    }

    fn key_help(&self) -> &'static [KeyHelp] {
        KEY_HELP
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "SWDD-008: not implemented"]
    fn options() {
        let t: toml::Table = toml::from_str("").unwrap();
        assert_eq!(
            parse_options(&t),
            Ok(Options {
                file: None,
                show_completed: true
            })
        );
        let t: toml::Table = toml::from_str("file = \"~/t.md\"\nshow_completed = false").unwrap();
        assert_eq!(
            parse_options(&t),
            Ok(Options {
                file: Some("~/t.md".into()),
                show_completed: false
            })
        );
        let t: toml::Table = toml::from_str("show_completed = \"no\"").unwrap();
        assert_eq!(parse_options(&t).unwrap_err().key.as_deref(), Some("show_completed"));
        let t: toml::Table = toml::from_str("colour = \"red\"").unwrap();
        assert_eq!(parse_options(&t).unwrap_err().key.as_deref(), Some("colour"));
    }
}
