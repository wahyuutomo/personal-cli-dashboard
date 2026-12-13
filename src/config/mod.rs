//! Configuration (SWDD-004, SWREQ-004, SYSARCH-004, ADR-003).
//!
//! `parse` is pure and does all checking except widget options, which the core checks by
//! calling each widget's constructor (SWDD-006) and reporting `OptionsError`s at the node's line.

use std::fmt;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use toml::de::{DeTable, DeValue};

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
        let bad = || format!("invalid size {s:?}: expected a number of cells, \"N%\" (0..=100) or \"Nfr\" (N >= 1)");
        let (digits, is_percent) = if let Some(d) = s.strip_suffix('%') {
            (d, true)
        } else if let Some(d) = s.strip_suffix("fr") {
            (d, false)
        } else {
            return Err(bad());
        };
        if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
            return Err(bad());
        }
        let n: u16 = digits.parse().map_err(|_| bad())?;
        match (is_percent, n) {
            (true, 0..=100) => Ok(SizeSpec::Percent(n)),
            (false, 1..) => Ok(SizeSpec::Fraction(n)),
            _ => Err(bad()),
        }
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
    let mut cx = Cx {
        text,
        path,
        known_types,
        errors: Vec::new(),
    };
    let spanned = match DeTable::parse(text) {
        Ok(t) => t,
        Err(e) => {
            let line = e.span().map(|s| cx.line_at(s.start));
            return Err(vec![ConfigError {
                path: path.to_path_buf(),
                line,
                message: e.message().to_string(),
            }]);
        }
    };
    // The owned copy is only used to take `options` tables; the spanned tree is walked in parallel.
    let owned: toml::Table = text.parse().unwrap_or_default();

    let Some(layout) = spanned.get_ref().get("layout") else {
        return Err(vec![ConfigError {
            path: path.to_path_buf(),
            line: None,
            message: "missing [layout] table".to_string(),
        }]);
    };
    let DeValue::Table(layout_table) = layout.get_ref() else {
        cx.err(Some(layout.span().start), "`layout` must be a table");
        return Err(cx.errors);
    };
    let empty = toml::Table::new();
    let owned_layout = owned.get("layout").and_then(|v| v.as_table()).unwrap_or(&empty);
    let node = cx.node(layout_table, owned_layout, cx.line_at(layout.span().start));
    match node {
        Some(layout) if cx.errors.is_empty() => Ok(Config { layout }),
        _ => Err(cx.errors),
    }
}

struct Cx<'a> {
    text: &'a str,
    path: &'a Path,
    known_types: &'a [&'a str],
    errors: Vec<ConfigError>,
}

impl Cx<'_> {
    fn line_at(&self, offset: usize) -> usize {
        let end = offset.min(self.text.len());
        self.text.as_bytes()[..end].iter().filter(|&&b| b == b'\n').count() + 1
    }

    fn err(&mut self, offset: Option<usize>, message: impl Into<String>) {
        let line = offset.map(|o| self.line_at(o));
        self.errors.push(ConfigError {
            path: self.path.to_path_buf(),
            line,
            message: message.into(),
        });
    }

    fn err_at_line(&mut self, line: usize, message: impl Into<String>) {
        self.errors.push(ConfigError {
            path: self.path.to_path_buf(),
            line: Some(line),
            message: message.into(),
        });
    }

    /// Checks one node. Returns `None` if it (or, for value errors, something inside) is invalid;
    /// the errors are pushed to `self.errors`.
    fn node(&mut self, table: &DeTable<'_>, owned: &toml::Table, line: usize) -> Option<Node> {
        let mut size: Option<SizeSpec> = None;
        let mut size_ok = true;
        let mut widget: Option<String> = None;
        let mut widget_ok = true;
        let mut direction: Option<Direction> = None;
        let mut direction_ok = true;
        let mut has_widget = false;
        let mut has_direction = false;
        let mut options = None;
        let mut children = None;

        for (key, value) in table.iter() {
            let koff = key.span().start;
            let voff = value.span().start;
            match key.get_ref().as_ref() {
                "size" => match value.get_ref() {
                    DeValue::Integer(i) => match i64::from_str_radix(i.as_str(), i.radix()) {
                        Ok(n) if (0..=65535).contains(&n) => size = Some(SizeSpec::Cells(n as u16)),
                        _ => {
                            size_ok = false;
                            self.err(Some(voff), "size in cells must be an integer from 0 to 65535");
                        }
                    },
                    DeValue::String(s) => match SizeSpec::parse_str(s) {
                        Ok(sz) => size = Some(sz),
                        Err(m) => {
                            size_ok = false;
                            self.err(Some(voff), m);
                        }
                    },
                    _ => {
                        size_ok = false;
                        self.err(Some(voff), "size must be an integer, \"N%\" or \"Nfr\"");
                    }
                },
                "widget" => {
                    has_widget = true;
                    match value.get_ref() {
                        DeValue::String(s) => {
                            if self.known_types.contains(&s.as_ref()) {
                                widget = Some(s.to_string());
                            } else {
                                widget_ok = false;
                                let mut known: Vec<&str> = self.known_types.to_vec();
                                known.sort_unstable();
                                self.err(
                                    Some(voff),
                                    format!("unknown widget type \"{s}\" (known: {})", known.join(", ")),
                                );
                            }
                        }
                        _ => {
                            widget_ok = false;
                            self.err(Some(voff), "widget must be a string");
                        }
                    }
                }
                "options" => options = Some((value, voff)),
                "direction" => {
                    has_direction = true;
                    match value.get_ref() {
                        DeValue::String(s) if s.as_ref() == "rows" => direction = Some(Direction::Rows),
                        DeValue::String(s) if s.as_ref() == "columns" => direction = Some(Direction::Columns),
                        _ => {
                            direction_ok = false;
                            self.err(Some(voff), "direction must be \"rows\" or \"columns\"");
                        }
                    }
                }
                "children" => children = Some((value, voff)),
                other => self.err(Some(koff), format!("unknown key \"{other}\"")),
            }
        }

        let is_container = has_direction || children.is_some();
        let mut structural = false;
        if has_widget && is_container {
            self.err_at_line(line, "a node is either a widget or a container, not both");
            structural = true;
        } else if !has_widget && !is_container {
            self.err_at_line(line, "a node needs either `widget` or `direction` and `children`");
            structural = true;
        } else if is_container {
            if options.is_some() {
                self.err_at_line(line, "`options` is only allowed on a widget");
                structural = true;
            }
            if !has_direction {
                self.err_at_line(line, "a container needs `direction`");
                structural = true;
            }
            if children.is_none() {
                self.err_at_line(line, "a container needs `children` with at least one entry");
                structural = true;
            }
        }

        if structural {
            return None;
        }

        let size = if size_ok {
            size.unwrap_or(SizeSpec::Fraction(1))
        } else {
            SizeSpec::Fraction(1)
        };

        if has_widget {
            let mut opts = toml::Table::new();
            let mut options_ok = true;
            if let Some((v, voff)) = options {
                if matches!(v.get_ref(), DeValue::Table(_)) {
                    if let Some(t) = owned.get("options").and_then(|v| v.as_table()) {
                        opts = t.clone();
                    }
                } else {
                    options_ok = false;
                    self.err(Some(voff), "options must be a table");
                }
            }
            return match widget {
                Some(widget_type) if size_ok && widget_ok && options_ok => Some(Node::Widget {
                    size,
                    widget_type,
                    options: opts,
                    line,
                }),
                _ => None,
            };
        }

        // Container: `children` is present here.
        let (children_value, children_off) = children?;
        let DeValue::Array(items) = children_value.get_ref() else {
            self.err(Some(children_off), "children must be an array of tables");
            return None;
        };
        if items.is_empty() {
            self.err_at_line(line, "a container needs `children` with at least one entry");
            return None;
        }
        let owned_children = owned.get("children").and_then(|v| v.as_array());
        let empty = toml::Table::new();
        let mut nodes = Vec::new();
        let mut all_ok = true;
        for (i, item) in items.iter().enumerate() {
            let DeValue::Table(child) = item.get_ref() else {
                self.err(Some(item.span().start), "each child must be a table");
                all_ok = false;
                continue;
            };
            let owned_child = owned_children
                .and_then(|a| a.get(i))
                .and_then(|v| v.as_table())
                .unwrap_or(&empty);
            match self.node(child, owned_child, self.line_at(item.span().start)) {
                Some(n) => nodes.push(n),
                None => all_ok = false,
            }
        }
        match direction {
            Some(direction) if all_ok && size_ok && direction_ok => Some(Node::Container {
                size,
                direction,
                children: nodes,
                line,
            }),
            _ => None,
        }
    }
}

/// Reads `path` and parses it.
pub fn load(path: &Path, known_types: &[&str]) -> Result<Config, Vec<ConfigError>> {
    match std::fs::read_to_string(path) {
        Ok(text) => parse(&text, path, known_types),
        Err(e) => Err(vec![ConfigError {
            path: path.to_path_buf(),
            line: None,
            message: e.to_string(),
        }]),
    }
}

/// Writes `DEFAULT_CONFIG` to `path` (creating folders) if nothing exists there.
/// Returns whether it wrote the file. Never overwrites.
pub fn write_default_if_missing(path: &Path) -> io::Result<bool> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    match std::fs::OpenOptions::new().write(true).create_new(true).open(path) {
        Ok(mut f) => {
            f.write_all(DEFAULT_CONFIG.as_bytes())?;
            Ok(true)
        }
        Err(e) if e.kind() == io::ErrorKind::AlreadyExists => Ok(false),
        Err(e) => Err(e),
    }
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
    fn missing_size_defaults_to_1fr() {
        let c = p("[layout]\ndirection = \"rows\"\n[[layout.children]]\nwidget = \"todos\"\n").unwrap();
        assert_eq!(c.layout.widgets()[0].size(), SizeSpec::Fraction(1));
    }

    #[test]
    fn root_may_be_a_single_widget() {
        let c = p("[layout]\nwidget = \"notes\"\n").unwrap();
        assert!(matches!(c.layout, Node::Widget { .. }));
    }

    #[test]
    fn unknown_widget_type_reports_line() {
        let errs = p("[layout]\ndirection = \"rows\"\n[[layout.children]]\nwidget = \"weather\"\n").unwrap_err();
        assert_eq!(errs.len(), 1);
        assert_eq!(errs[0].line, Some(4));
        assert!(errs[0].message.contains("weather"));
        assert!(errs[0].message.contains("todos"), "message should list known types");
    }

    #[test]
    fn syntax_error_reports_line() {
        let errs = p("[layout]\ndirection = \"rows\"\n[[layout.children]\n").unwrap_err();
        assert_eq!(errs[0].line, Some(3));
    }

    #[test]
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
    fn missing_layout_is_an_error() {
        assert!(p("").is_err());
        assert!(p("[other]\nx = 1\n").is_err());
    }

    #[test]
    fn write_default_never_overwrites() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("a/b/config.toml");
        assert!(write_default_if_missing(&path).unwrap());
        assert_eq!(std::fs::read_to_string(&path).unwrap(), DEFAULT_CONFIG);
        std::fs::write(&path, "mine").unwrap();
        assert!(!write_default_if_missing(&path).unwrap());
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "mine");
    }

    #[test]
    fn options_on_container_rejected() {
        let errs =
            p("[layout]\ndirection = \"rows\"\n[layout.options]\nx = 1\n[[layout.children]]\nwidget = \"todos\"\n")
                .unwrap_err();
        assert_eq!(errs.len(), 1, "{errs:?}");
        assert_eq!(errs[0].line, Some(1));
    }

    #[test]
    fn unknown_key_rejected() {
        let errs = p("[layout]\nwidget = \"todos\"\ncolour = \"red\"\n").unwrap_err();
        assert_eq!(errs.len(), 1);
        assert_eq!(errs[0].line, Some(3));
        assert!(errs[0].message.contains("colour"));
    }

    #[test]
    fn three_level_nesting_parses() {
        let text = "\
[layout]
direction = \"columns\"
[[layout.children]]
direction = \"rows\"
size = \"30%\"
[[layout.children.children]]
direction = \"columns\"
[[layout.children.children.children]]
widget = \"todos\"
[[layout.children.children.children]]
widget = \"notes\"
size = 20
[[layout.children.children]]
widget = \"calendar\"
options = { week_start = \"sunday\" }
";
        let c = p(text).unwrap();
        let w = c.layout.widgets();
        assert_eq!(w.len(), 3);
        assert_eq!(w[1].size(), SizeSpec::Cells(20));
        assert_eq!(w[1].line(), 10);
        let Node::Widget { options, .. } = w[2] else { panic!() };
        assert_eq!(options.get("week_start").and_then(|v| v.as_str()), Some("sunday"));
    }

    #[test]
    fn load_missing_file_reports_io_error() {
        let errs = load(Path::new("/nonexistent/dir/c.toml"), KNOWN).unwrap_err();
        assert_eq!(errs.len(), 1);
        assert_eq!(errs[0].line, None);
    }
}
