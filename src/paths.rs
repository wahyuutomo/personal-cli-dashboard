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
        todo!("SWDD-007")
    }
}

/// `cli_override`, else `$XDG_CONFIG_HOME/cli-dashboard/config.toml`,
/// else `~/.config/cli-dashboard/config.toml`.
pub fn config_file(env: &Env, cli_override: Option<&Path>) -> PathBuf {
    todo!("SWDD-007")
}

/// `$XDG_DATA_HOME/cli-dashboard`, else `~/.local/share/cli-dashboard`.
pub fn data_dir(env: &Env) -> PathBuf {
    todo!("SWDD-007")
}

/// Expands a leading `~` or `~/`. Any other path is returned unchanged (relative paths stay
/// relative; `Storage::resolve` decides what they are relative to).
pub fn expand_tilde(path: &str, env: &Env) -> PathBuf {
    todo!("SWDD-007")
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
    #[ignore = "SWDD-007: not implemented"]
    fn config_file_defaults_to_dot_config() {
        assert_eq!(
            config_file(&env(), None),
            PathBuf::from("/home/u/.config/cli-dashboard/config.toml")
        );
    }

    #[test]
    #[ignore = "SWDD-007: not implemented"]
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
    #[ignore = "SWDD-007: not implemented"]
    fn config_file_cli_override_wins() {
        let mut e = env();
        e.xdg_config_home = Some("/x".into());
        assert_eq!(
            config_file(&e, Some(Path::new("/tmp/c.toml"))),
            PathBuf::from("/tmp/c.toml")
        );
    }

    #[test]
    #[ignore = "SWDD-007: not implemented"]
    fn data_dir_rules() {
        let mut e = env();
        assert_eq!(data_dir(&e), PathBuf::from("/home/u/.local/share/cli-dashboard"));
        e.xdg_data_home = Some("/d".into());
        assert_eq!(data_dir(&e), PathBuf::from("/d/cli-dashboard"));
    }

    #[test]
    #[ignore = "SWDD-007: not implemented"]
    fn tilde_expansion() {
        let e = env();
        assert_eq!(expand_tilde("~/notes", &e), PathBuf::from("/home/u/notes"));
        assert_eq!(expand_tilde("~", &e), PathBuf::from("/home/u"));
        assert_eq!(expand_tilde("/abs/x", &e), PathBuf::from("/abs/x"));
        assert_eq!(expand_tilde("rel/x", &e), PathBuf::from("rel/x"));
        assert_eq!(expand_tilde("~other/x", &e), PathBuf::from("~other/x"));
    }
}
