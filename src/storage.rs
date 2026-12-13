//! File helpers shared by all widgets (SWDD-007, SWREQ-010, ADR-005, ADR-007).

use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use crate::paths::{Env, expand_tilde};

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
        match option {
            None => self.data_dir.join(default_name),
            Some(value) => {
                let path = expand_tilde(value, &self.env);
                if path.is_absolute() {
                    path
                } else {
                    self.data_dir.join(path)
                }
            }
        }
    }
}

/// Atomically replaces `path` with `contents`: temp file in the same folder, `sync_all`,
/// copy the original's permissions if it exists, then rename over it. Creates missing parent
/// folders. Returns the stamp of the written file so the caller does not reload its own write.
pub fn safe_write(path: &Path, contents: &[u8]) -> io::Result<FileStamp> {
    // Write through a symlink to its target, so the link itself survives the rename.
    let target = match fs::symlink_metadata(path) {
        Ok(meta) if meta.file_type().is_symlink() => fs::canonicalize(path)?,
        Ok(_) => path.to_path_buf(),
        Err(e) if e.kind() == io::ErrorKind::NotFound => path.to_path_buf(),
        Err(e) => return Err(e),
    };

    // A bare file name has an empty parent; the current folder is then the right place.
    let parent = target
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    fs::create_dir_all(parent)?;

    let mut temp = tempfile::NamedTempFile::new_in(parent)?;
    temp.write_all(contents)?;
    match fs::metadata(&target) {
        Ok(meta) => fs::set_permissions(temp.path(), meta.permissions())?,
        Err(e) if e.kind() == io::ErrorKind::NotFound => {}
        Err(e) => return Err(e),
    }
    temp.as_file().sync_all()?;
    temp.persist(&target).map_err(|e| e.error)?;

    // Make the rename durable. Not every filesystem supports this, so errors are ignored.
    let _ = File::open(parent).and_then(|dir| dir.sync_all());

    stamp(&target)?.ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "file vanished after write"))
}

/// `Ok(None)` if the file does not exist.
pub fn stamp(path: &Path) -> io::Result<Option<FileStamp>> {
    match fs::metadata(path) {
        Ok(meta) => Ok(Some(FileStamp {
            modified: meta.modified()?,
            len: meta.len(),
        })),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e),
    }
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
    fn stamp_of_missing_file_is_none() {
        let dir = tempfile::tempdir().unwrap();
        assert_eq!(stamp(&dir.path().join("nope")).unwrap(), None);
    }

    #[test]
    fn safe_write_through_symlink_keeps_link_and_changes_target() {
        let dir = tempfile::tempdir().unwrap();
        let target = dir.path().join("real.md");
        let link = dir.path().join("link.md");
        std::fs::write(&target, b"old").unwrap();
        std::os::unix::fs::symlink(&target, &link).unwrap();

        let s = safe_write(&link, b"new").unwrap();

        assert!(std::fs::symlink_metadata(&link).unwrap().file_type().is_symlink());
        assert_eq!(std::fs::read(&target).unwrap(), b"new");
        assert_eq!(std::fs::read(&link).unwrap(), b"new");
        assert_eq!(stamp(&target).unwrap(), Some(s));
    }

    #[test]
    fn safe_write_creates_missing_nested_folders() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("a/b/c/note.md");
        let s = safe_write(&path, b"hello").unwrap();
        assert_eq!(std::fs::read(&path).unwrap(), b"hello");
        assert_eq!(s.len, 5);
    }

    #[test]
    fn failed_write_leaves_original_untouched() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        let folder = dir.path().join("ro");
        std::fs::create_dir(&folder).unwrap();
        let path = folder.join("a.md");
        std::fs::write(&path, b"original").unwrap();

        std::fs::set_permissions(&folder, std::fs::Permissions::from_mode(0o500)).unwrap();
        // Root ignores permission bits. Probe with a plain write: if it succeeds, skip the test.
        if std::fs::write(folder.join("probe"), b"").is_ok() {
            std::fs::set_permissions(&folder, std::fs::Permissions::from_mode(0o700)).unwrap();
            eprintln!("skipped: permissions are not enforced here (running as root?)");
            return;
        }

        let result = safe_write(&path, b"replacement");

        std::fs::set_permissions(&folder, std::fs::Permissions::from_mode(0o700)).unwrap();
        assert!(result.is_err());
        assert_eq!(std::fs::read(&path).unwrap(), b"original");
        assert_eq!(std::fs::read_dir(&folder).unwrap().count(), 1);
    }
}
