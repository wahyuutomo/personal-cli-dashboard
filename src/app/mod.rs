//! Application core and event loop (SWDD-006, SWREQ-011, SYSARCH-002).
//!
//! Owns: config, registry, widget instances, placements, focus, overlays (help, error banner),
//! `SharedData`, `Storage`, and the `Tui`. See SWDD-006 for the loop and key-routing order.

pub mod focus;

use std::path::PathBuf;

/// Command-line arguments.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Args {
    /// `--config <path>`
    pub config: Option<PathBuf>,
}

impl Args {
    /// Accepts `--config <path>` and `--config=<path>`. Anything else is an error message
    /// that includes a one-line usage string.
    pub fn parse_from(args: impl IntoIterator<Item = String>) -> Result<Self, String> {
        todo!("SWDD-006")
    }
}

/// Runs the dashboard until the user quits or a termination signal arrives.
pub fn run(args: Args) -> anyhow::Result<()> {
    todo!("SWDD-006")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn a(v: &[&str]) -> Result<Args, String> {
        Args::parse_from(v.iter().map(|s| s.to_string()))
    }

    #[test]
    #[ignore = "SWDD-006: not implemented"]
    fn args() {
        assert_eq!(a(&[]), Ok(Args { config: None }));
        assert_eq!(
            a(&["--config", "/a.toml"]),
            Ok(Args {
                config: Some("/a.toml".into())
            })
        );
        assert_eq!(
            a(&["--config=/a.toml"]),
            Ok(Args {
                config: Some("/a.toml".into())
            })
        );
        assert!(a(&["--config"]).is_err());
        assert!(a(&["--bogus"]).unwrap_err().contains("--config"));
    }
}
