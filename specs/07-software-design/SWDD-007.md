---
id: "SWDD-007"
type: software_detailed_design
name: "Paths and storage"
description: "XDG path rules, safe writes and file stamps"
satisfies:
  - "SWREQ-005"
  - "SWREQ-010"
---

# Paths and storage

Code (WP-A): `src/paths.rs`, `src/storage.rs`.

## Paths

- **`Env::from_process`:**
    - `HOME` comes from `std::env::var_os`. If it is missing, use `/`; this is a last resort, and the app still runs.
    - `XDG_CONFIG_HOME` and `XDG_DATA_HOME` are kept only if they are set, not empty, and absolute.
- **`config_file`:** the CLI override if given, otherwise `xdg_config_home` (if valid) or `home/.config`, then `cli-dashboard/config.toml`. Check validity in this function too, so a hand-built `Env` behaves the same.
- **`data_dir`:** the same rule with `xdg_data_home` or `home/.local/share`, then `cli-dashboard`.
- **`expand_tilde`:** `~` becomes `home`, and `~/rest` becomes `home/rest`. Anything else, including `~user`, is returned unchanged.
- **`Storage::resolve(option, default_name)`:**
    - `None` → `data_dir/default_name`.
    - Otherwise apply `expand_tilde`; an absolute result is used as is, and a relative one is joined to `data_dir`.

## `safe_write(path, contents)`

1. If `path` is a symlink, write to its target instead, worked out with `fs::canonicalize`, so the link survives.
2. `create_dir_all(parent)`.
3. `tempfile::NamedTempFile::new_in(parent)`, then `write_all(contents)`.
4. If the target exists, copy its permissions onto the temp file.
5. `as_file().sync_all()`.
6. `persist(target)`, turning a `PersistError` into its `io::Error`. On failure the temp file is removed automatically.
7. Sync the parent folder as well (`File::open(parent)?.sync_all()`), ignoring any error.
8. Return `stamp(target)`, or an `io::Error` if the file has vanished.

## `stamp(path)`

`fs::metadata(path)` gives `FileStamp { modified, len }`. `NotFound` gives `Ok(None)`. Any other error is returned.

## How widgets detect outside changes

1. Keep `last: Option<FileStamp>`.
2. After reading or writing the file, set `last` from `stamp(path)` or from the value `safe_write` returned.
3. On `tick`, compare `stamp(path)` with `last`. If they differ (including the file appearing or disappearing), reload.

## Tests

The vectors in `paths.rs` and `storage.rs`, plus:
- a write through a symlink keeps the link and changes its target;
- writing into a missing folder creates it;
- a failed write leaves the original untouched (e.g. a read-only parent folder; skip the test when running as root).
