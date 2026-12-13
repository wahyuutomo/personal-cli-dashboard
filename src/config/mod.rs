//! Configuration (SWDD-004, SWREQ-004, SYSARCH-004, ADR-003).
//!
//! `parse` is pure and does all checking except widget options, which the core checks by
//! calling each widget's constructor (SWDD-006) and reporting `OptionsError`s at the node's line.

use std::fmt;
use std::io;
use std::path::{Path, PathBuf};

/// Written to the config path on first launch; also the fallback layout.
pub const DEFAULT_CONFIG: &str = include_str!("default_config.toml");

/// A child's size along its container's direction (SWDD-003). Contract.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SizeSpec {
    /// TOML integer `20`: that many cells.
    Cells(u16),
    /// TOML string `"40%"`: 0..=100 percent of the container.
    Percent(u16),
    /// TOML string `"2fr"`: weight >= 1 in sharing what is left.
    Fraction(u16),
}

impl SizeSpec {
    /// Parses the string forms `"N%"` and `"Nfr"`. Whitespace is not allowed.
    pub fn parse_str(s: &str) -> Result<Self, String> {
        todo!("SWDD-004")
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    /// Children stacked top to bottom.
    Rows,
    /// Children side by side, left to right.
    Columns,
}

/// A layout tree node. Contract. `line` is the 1-based line of the node's table header
/// (`[layout]` or `[[...children]]`), used for error messages.
#[derive(Debug, Clone, PartialEq)]
pub enum Node {
    Container {
        size: SizeSpec,
        direction: Direction,
        children: Vec<Node>,
        line: usize,
    },
    Widget {
        size: SizeSpec,
        widget_type: String,
        options: toml::Table,
        line: usize,
    },
}

impl Node {
    pub fn size(&self) -> SizeSpec {
        match self {
            Node::Container { size, .. } | Node::Widget { size, .. } => *size,
        }
    }

    pub fn line(&self) -> usize {
        match self {
            Node::Container { line, .. } | Node::Widget { line, .. } => *line,
        }
    }

    /// Widget leaves in depth-first order. Index `i` is `InstanceId(i)`.
    pub fn widgets(&self) -> Vec<&Node> {
        let mut out = Vec::new();
        fn walk<'n>(n: &'n Node, out: &mut Vec<&'n Node>) {
            match n {
                Node::Widget { .. } => out.push(n),
                Node::Container { children, .. } => children.iter().for_each(|c| walk(c, out)),
            }
        }
        walk(self, &mut out);
        out
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Config {
    /// The root node. Its own `size` is ignored; it always fills the screen.
    pub layout: Node,
}

/// One problem, shown as `path:line: message`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConfigError {
    pub path: PathBuf,
    /// 1-based. `None` when the problem is not tied to a line (e.g. the file cannot be read).
    pub line: Option<usize>,
    pub message: String,
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.line {
            Some(l) => write!(f, "{}:{}: {}", self.path.display(), l, self.message),
            None => write!(f, "{}: {}", self.path.display(), self.message),
        }
    }
}

/// Parses and checks config text. Collects every error it can rather than stopping at the
/// first. `path` is only used in error messages. `known_types` comes from `Registry::names`.
pub fn parse(text: &str, path: &Path, known_types: &[&str]) -> Result<Config, Vec<ConfigError>> {
    todo!("SWDD-004")
}

/// Reads `path` and parses it.
pub fn load(path: &Path, known_types: &[&str]) -> Result<Config, Vec<ConfigError>> {
    todo!("SWDD-004")
}

/// Writes `DEFAULT_CONFIG` to `path` (creating folders) if nothing exists there.
/// Returns whether it wrote the file. Never overwrites.
pub fn write_default_if_missing(path: &Path) -> io::Result<bool> {
    todo!("SWDD-004")
}

/// The built-in default config, parsed.
pub fn default_config() -> Config {
    parse(
        DEFAULT_CONFIG,
        Path::new("<default config>"),
        &["todos", "calendar", "notes"],
    )
    .expect("built-in default config is valid")
}

#[cfg(test)]
mod tests {
    use super::*;

    const KNOWN: &[&str] = &["todos", "calendar", "notes"];

    fn p(text: &str) -> Result<Config, Vec<ConfigError>> {
        parse(text, Path::new("c.toml"), KNOWN)
    }

    #[test]
    #[ignore = "SWDD-004: not implemented"]
    fn size_strings() {
        assert_eq!(SizeSpec::parse_str("40%"), Ok(SizeSpec::Percent(40)));
        assert_eq!(SizeSpec::parse_str("0%"), Ok(SizeSpec::Percent(0)));
        assert_eq!(SizeSpec::parse_str("100%"), Ok(SizeSpec::Percent(100)));
        assert_eq!(SizeSpec::parse_str("1fr"), Ok(SizeSpec::Fraction(1)));
        assert_eq!(SizeSpec::parse_str("3fr"), Ok(SizeSpec::Fraction(3)));
        for bad in ["101%", "0fr", "abc", "40", " 40%", "1.5fr", "-1fr", ""] {
            assert!(SizeSpec::parse_str(bad).is_err(), "{bad:?} should be rejected");
        }
    }

    #[test]
    #[ignore = "SWDD-004: not implemented"]
    fn default_config_shape() {
        let c = default_config();
        let types: Vec<_> = c
            .layout
            .widgets()
            .iter()
            .map(|n| match n {
                Node::Widget { widget_type, .. } => widget_type.as_str(),
                _ => unreachable!(),
            })
            .collect();
        assert_eq!(types, vec!["todos", "calendar", "notes"]);
        let Node::Container {
            direction, children, ..
        } = &c.layout
        else {
            panic!()
        };
        assert_eq!(*direction, Direction::Columns);
        assert_eq!(children[0].size(), SizeSpec::Percent(40));
        let Node::Widget { size, options, .. } = &c.layout.widgets()[1] else {
            panic!()
        };
        assert_eq!(*size, SizeSpec::Cells(12));
        assert_eq!(options.get("week_start").and_then(|v| v.as_str()), Some("monday"));
    }

    #[test]
    #[ignore = "SWDD-004: not implemented"]
    fn missing_size_defaults_to_1fr() {
        let c = p("[layout]\ndirection = \"rows\"\n[[layout.children]]\nwidget = \"todos\"\n").unwrap();
        assert_eq!(c.layout.widgets()[0].size(), SizeSpec::Fraction(1));
    }

    #[test]
    #[ignore = "SWDD-004: not implemented"]
    fn root_may_be_a_single_widget() {
        let c = p("[layout]\nwidget = \"notes\"\n").unwrap();
        assert!(matches!(c.layout, Node::Widget { .. }));
    }

    #[test]
    #[ignore = "SWDD-004: not implemented"]
    fn unknown_widget_type_reports_line() {
        let errs = p("[layout]\ndirection = \"rows\"\n[[layout.children]]\nwidget = \"weather\"\n").unwrap_err();
        assert_eq!(errs.len(), 1);
        assert_eq!(errs[0].line, Some(4));
        assert!(errs[0].message.contains("weather"));
        assert!(errs[0].message.contains("todos"), "message should list known types");
    }

    #[test]
    #[ignore = "SWDD-004: not implemented"]
    fn syntax_error_reports_line() {
        let errs = p("[layout]\ndirection = \"rows\"\n[[layout.children]\n").unwrap_err();
        assert_eq!(errs[0].line, Some(3));
    }

    #[test]
    #[ignore = "SWDD-004: not implemented"]
    fn structural_errors_are_all_collected() {
        let text = "\
[layout]
direction = \"diagonal\"

[[layout.children]]
size = \"40\"
widget = \"todos\"

[[layout.children]]
widget = \"notes\"
direction = \"rows\"

[[layout.children]]
size = -3
direction = \"rows\"
";
        let errs = p(text).unwrap_err();
        let lines: Vec<_> = errs.iter().map(|e| e.line).collect();
        // bad direction (2), bad size string (5), widget+direction together (8),
        // negative size (13), container without children (12)
        for l in [2, 5, 8, 12, 13] {
            assert!(lines.contains(&Some(l)), "expected an error on line {l}, got {errs:?}");
        }
    }

    #[test]
    #[ignore = "SWDD-004: not implemented"]
    fn missing_layout_is_an_error() {
        assert!(p("").is_err());
        assert!(p("[other]\nx = 1\n").is_err());
    }

    #[test]
    #[ignore = "SWDD-004: not implemented"]
    fn write_default_never_overwrites() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("a/b/config.toml");
        assert!(write_default_if_missing(&path).unwrap());
        assert_eq!(std::fs::read_to_string(&path).unwrap(), DEFAULT_CONFIG);
        std::fs::write(&path, "mine").unwrap();
        assert!(!write_default_if_missing(&path).unwrap());
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "mine");
    }
}
