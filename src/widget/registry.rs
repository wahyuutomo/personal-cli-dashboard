//! Widget type registry (SWDD-002, SWREQ-002). Contract, implemented.
//!
//! Adding a widget type = one module under `widgets/` + one `register` line in `builtin`.

use std::collections::BTreeMap;
use std::fmt;

use super::Widget;

/// Builds a widget from its `options` table. Checks the options; does no I/O.
pub type Constructor = fn(&toml::Table) -> Result<Box<dyn Widget>, OptionsError>;

/// A problem with one widget instance's options. The core adds the file and line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OptionsError {
    /// The option key at fault, if any.
    pub key: Option<String>,
    pub message: String,
}

impl OptionsError {
    pub fn new(key: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            key: Some(key.into()),
            message: message.into(),
        }
    }
}

impl fmt::Display for OptionsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.key {
            Some(k) => write!(f, "option `{k}`: {}", self.message),
            None => f.write_str(&self.message),
        }
    }
}

#[derive(Clone, Default)]
pub struct Registry {
    ctors: BTreeMap<&'static str, Constructor>,
}

impl Registry {
    pub fn empty() -> Self {
        Self::default()
    }

    /// All widget types compiled into the binary.
    pub fn builtin() -> Self {
        let mut r = Self::empty();
        r.register("todos", crate::widgets::todos::construct);
        r.register("calendar", crate::widgets::calendar::construct);
        r.register("notes", crate::widgets::notes::construct);
        r
    }

    pub fn register(&mut self, name: &'static str, ctor: Constructor) {
        self.ctors.insert(name, ctor);
    }

    pub fn get(&self, name: &str) -> Option<Constructor> {
        self.ctors.get(name).copied()
    }

    pub fn names(&self) -> Vec<&'static str> {
        self.ctors.keys().copied().collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builtin_has_v1_widgets() {
        assert_eq!(Registry::builtin().names(), vec!["calendar", "notes", "todos"]);
        assert!(Registry::builtin().get("weather").is_none());
    }
}
