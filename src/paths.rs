//! Config and data locations (SWDD-007, SWREQ-005, ADR-002).
//!
//! XDG rules on both Linux and macOS. An XDG variable that is unset, empty or not an absolute
//! path is ignored, as the XDG spec requires.

use std::path::{Path, PathBuf};

pub const APP_DIR: &str = "cli-dashboard";
pub const CONFIG_FILE: &str = "config.toml";

/// The parts of the process environment that paths depend on. Injected so tests never read
/// the real environment.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Env {
    pub home: PathBuf,
    pub xdg_config_home: Option<PathBuf>,
    pub xdg_data_home: Option<PathBuf>,
}

impl Env {
    /// Reads `HOME`, `XDG_CONFIG_HOME` and `XDG_DATA_HOME`.
    pub fn from_process() -> Self {
        // A missing HOME is a last resort: the app still runs, with paths under `/`.
        // An empty HOME is treated the same way, since a relative home would give relative paths.
        let home = std::env::var_os("HOME")
            .filter(|h| !h.is_empty())
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("/"));
        Self {
            home,
            xdg_config_home: std::env::var_os("XDG_CONFIG_HOME").map(PathBuf::from),
            xdg_data_home: std::env::var_os("XDG_DATA_HOME").map(PathBuf::from),
        }
    }
}

/// An XDG base directory is used only if it is set and absolute (empty paths are not absolute).
fn valid_xdg(value: Option<&PathBuf>) -> Option<&Path> {
    value.map(PathBuf::as_path).filter(|p| p.is_absolute())
}

/// `cli_override`, else `$XDG_CONFIG_HOME/cli-dashboard/config.toml`,
/// else `~/.config/cli-dashboard/config.toml`.
pub fn config_file(env: &Env, cli_override: Option<&Path>) -> PathBuf {
    if let Some(path) = cli_override {
        return path.to_path_buf();
    }
    let base = valid_xdg(env.xdg_config_home.as_ref())
        .map(Path::to_path_buf)
        .unwrap_or_else(|| env.home.join(".config"));
    base.join(APP_DIR).join(CONFIG_FILE)
}

/// `$XDG_DATA_HOME/cli-dashboard`, else `~/.local/share/cli-dashboard`.
pub fn data_dir(env: &Env) -> PathBuf {
    let base = valid_xdg(env.xdg_data_home.as_ref())
        .map(Path::to_path_buf)
        .unwrap_or_else(|| env.home.join(".local").join("share"));
    base.join(APP_DIR)
}

/// Expands a leading `~` or `~/`. Any other path is returned unchanged (relative paths stay
/// relative; `Storage::resolve` decides what they are relative to).
pub fn expand_tilde(path: &str, env: &Env) -> PathBuf {
    if path == "~" {
        return env.home.clone();
    }
    match path.strip_prefix("~/") {
        Some(rest) => env.home.join(rest),
        None => PathBuf::from(path),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn env() -> Env {
        Env {
            home: "/home/u".into(),
            xdg_config_home: None,
            xdg_data_home: None,
        }
    }

    #[test]
    fn config_file_defaults_to_dot_config() {
        assert_eq!(
            config_file(&env(), None),
            PathBuf::from("/home/u/.config/cli-dashboard/config.toml")
        );
    }

    #[test]
    fn config_file_uses_absolute_xdg_and_ignores_relative() {
        let mut e = env();
        e.xdg_config_home = Some("/x".into());
        assert_eq!(config_file(&e, None), PathBuf::from("/x/cli-dashboard/config.toml"));
        e.xdg_config_home = Some("rel".into());
        assert_eq!(
            config_file(&e, None),
            PathBuf::from("/home/u/.config/cli-dashboard/config.toml")
        );
        e.xdg_config_home = Some("".into());
        assert_eq!(
            config_file(&e, None),
            PathBuf::from("/home/u/.config/cli-dashboard/config.toml")
        );
    }

    #[test]
    fn config_file_cli_override_wins() {
        let mut e = env();
        e.xdg_config_home = Some("/x".into());
        assert_eq!(
            config_file(&e, Some(Path::new("/tmp/c.toml"))),
            PathBuf::from("/tmp/c.toml")
        );
    }

    #[test]
    fn data_dir_rules() {
        let mut e = env();
        assert_eq!(data_dir(&e), PathBuf::from("/home/u/.local/share/cli-dashboard"));
        e.xdg_data_home = Some("/d".into());
        assert_eq!(data_dir(&e), PathBuf::from("/d/cli-dashboard"));
    }

    #[test]
    fn tilde_expansion() {
        let e = env();
        assert_eq!(expand_tilde("~/notes", &e), PathBuf::from("/home/u/notes"));
        assert_eq!(expand_tilde("~", &e), PathBuf::from("/home/u"));
        assert_eq!(expand_tilde("/abs/x", &e), PathBuf::from("/abs/x"));
        assert_eq!(expand_tilde("rel/x", &e), PathBuf::from("rel/x"));
        assert_eq!(expand_tilde("~other/x", &e), PathBuf::from("~other/x"));
    }

    #[test]
    fn data_dir_ignores_relative_and_empty_xdg() {
        let mut e = env();
        e.xdg_data_home = Some("rel".into());
        assert_eq!(data_dir(&e), PathBuf::from("/home/u/.local/share/cli-dashboard"));
        e.xdg_data_home = Some("".into());
        assert_eq!(data_dir(&e), PathBuf::from("/home/u/.local/share/cli-dashboard"));
    }

    #[test]
    fn config_file_check_applies_to_hand_built_env() {
        // The XDG check lives in config_file itself, so a hand-built Env with a relative value
        // behaves the same as one read from the process.
        let mut e = env();
        e.xdg_config_home = Some("relative/dir".into());
        assert_eq!(
            config_file(&e, None),
            PathBuf::from("/home/u/.config/cli-dashboard/config.toml")
        );
    }

    #[test]
    fn tilde_slash_alone_is_home() {
        assert_eq!(expand_tilde("~/", &env()), PathBuf::from("/home/u"));
    }
}
