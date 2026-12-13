//! File helpers shared by all widgets (SWDD-007, SWREQ-010, ADR-005, ADR-007).

use std::io;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use crate::paths::Env;

/// What change detection compares on each tick (ADR-007).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FileStamp {
    pub modified: SystemTime,
    pub len: u64,
}

/// Resolves widget file locations. Handed to widgets through `Ctx::storage`. Contract.
#[derive(Debug, Clone)]
pub struct Storage {
    data_dir: PathBuf,
    env: Env,
}

impl Storage {
    pub fn new(data_dir: PathBuf, env: Env) -> Self {
        Self { data_dir, env }
    }

    pub fn data_dir(&self) -> &Path {
        &self.data_dir
    }

    /// Path for a widget's `file`/`dir` option: `None` gives `data_dir/default_name`; `~` is
    /// expanded; a relative option is relative to the data folder; an absolute one is used as is.
    pub fn resolve(&self, option: Option<&str>, default_name: &str) -> PathBuf {
        todo!("SWDD-007")
    }
}

/// Atomically replaces `path` with `contents`: temp file in the same folder, `sync_all`,
/// copy the original's permissions if it exists, then rename over it. Creates missing parent
/// folders. Returns the stamp of the written file so the caller does not reload its own write.
pub fn safe_write(path: &Path, contents: &[u8]) -> io::Result<FileStamp> {
    todo!("SWDD-007")
}

/// `Ok(None)` if the file does not exist.
pub fn stamp(path: &Path) -> io::Result<Option<FileStamp>> {
    todo!("SWDD-007")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn storage() -> Storage {
        let env = Env {
            home: "/home/u".into(),
            xdg_config_home: None,
            xdg_data_home: None,
        };
        Storage::new("/home/u/.local/share/cli-dashboard".into(), env)
    }

    #[test]
    #[ignore = "SWDD-007: not implemented"]
    fn resolve_rules() {
        let s = storage();
        assert_eq!(
            s.resolve(None, "todos.md"),
            PathBuf::from("/home/u/.local/share/cli-dashboard/todos.md")
        );
        assert_eq!(s.resolve(Some("~/t.md"), "todos.md"), PathBuf::from("/home/u/t.md"));
        assert_eq!(s.resolve(Some("/abs/t.md"), "todos.md"), PathBuf::from("/abs/t.md"));
        assert_eq!(
            s.resolve(Some("work/t.md"), "todos.md"),
            PathBuf::from("/home/u/.local/share/cli-dashboard/work/t.md")
        );
    }

    #[test]
    #[ignore = "SWDD-007: not implemented"]
    fn safe_write_creates_and_replaces() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("sub/a.md");
        let s1 = safe_write(&path, b"one").unwrap();
        assert_eq!(std::fs::read(&path).unwrap(), b"one");
        assert_eq!(stamp(&path).unwrap(), Some(s1));
        safe_write(&path, b"two two").unwrap();
        assert_eq!(std::fs::read(&path).unwrap(), b"two two");
        // No temp files left behind.
        assert_eq!(std::fs::read_dir(path.parent().unwrap()).unwrap().count(), 1);
    }

    #[test]
    #[ignore = "SWDD-007: not implemented"]
    fn safe_write_keeps_permissions() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("a.md");
        std::fs::write(&path, b"x").unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600)).unwrap();
        safe_write(&path, b"y").unwrap();
        assert_eq!(std::fs::metadata(&path).unwrap().permissions().mode() & 0o777, 0o600);
    }

    #[test]
    #[ignore = "SWDD-007: not implemented"]
    fn stamp_of_missing_file_is_none() {
        let dir = tempfile::tempdir().unwrap();
        assert_eq!(stamp(&dir.path().join("nope")).unwrap(), None);
    }
}
