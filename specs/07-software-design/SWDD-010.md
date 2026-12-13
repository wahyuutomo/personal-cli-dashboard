---
id: "SWDD-010"
type: software_detailed_design
name: "Notes widget design"
description: "Notes index, preview, editor hand-off, create, rename, delete and filter"
satisfies:
  - "SWREQ-014"
---

# Notes widget design

Code (WP-G): `src/widgets/notes/mod.rs`. You may split it into private submodules in the same folder.

## Pure functions

- **`validate_title`:**
    1. Trim the title.
    2. Strip one trailing `.md`, ignoring case.
    3. Empty → `Empty`.
    4. A `/` or NUL character → `InvalidChar`.
    5. A leading `.` → `LeadingDot`.
    6. Equal, ignoring case, to one of `existing` → `Exists`.
    7. Otherwise return `title + ".md"`.
- **`editor_command`:**
    1. Use the first of `visual` and `editor` that is set and not empty, otherwise `"vi"`.
    2. `shell_words::split` it; an error becomes `Err`.
    3. The first word is `program`, the rest are `args`, and the file path goes last.
- **`filter`:** compare lowercased text with `contains`, keeping the original order.
- **`trash_name`:** `name` if it is not taken, otherwise `"{stem} {now:%Y-%m-%d %H%M%S}.md"`.

## State

- `dir`
- `entries: Vec<Entry { title, path, modified: SystemTime }>`, sorted by `modified`, newest first, then by title
- `listing: Vec<(String, FileStamp)>`, used to detect changes
- `selected`: an index into the filtered entries
- `filter: String`
- `preview`: path, lines, error and stamp
- `preview_scroll`
- `mode: Option<Mode>`, where `Mode` is `New(TextInput)`, `Rename(TextInput)`, `Filter(TextInput)` or `Delete(Confirm)`
- `pending_edit: Option<PathBuf>`
- `message: Option<String>`

## Behaviour

- **`start`:**
    - `dir = ctx.storage().resolve(options.dir, DEFAULT_DIR)`.
    - If `options.dir` is `None`, create the folder when it is missing. If the user gave a folder that does not exist, show `Folder not found: <dir>` and do not create it.
    - Then scan the folder.
- **scan:**
    - Use `read_dir`. Keep regular files (following symlinks) whose names do not start with `.` and whose extension is `md`, ignoring case. The title is the file name without the extension.
    - Rebuild `entries` and `listing`, and keep the selection on the same path where possible.
- **`tick`:** rescan; if `listing` changed, update. Reload the preview if the selected file's stamp changed.
- **Preview:**
    - Read at most `PREVIEW_LIMIT` bytes.
    - If the bytes are not valid UTF-8 only because the read cut a character at the end (`error_len() == None`), keep the valid part. Any other invalid UTF-8 shows `Cannot preview: not a UTF-8 text file`.
    - Lines that start with `#` followed by a space are bold. Wrap words with a `Paragraph` and `Wrap { trim: false }`, so indentation is kept.
    - Scroll by half the preview's height.
- **Keys** (when `mode` is `None`):

| Key | Action |
|---|---|
| `j`/`k`, Down/Up | Move selection |
| Ctrl-D, Ctrl-U | Scroll the preview |
| Enter/`e` | Edit the selected note |
| `n` | `New` |
| `r` | `Rename`, pre-filled with the title |
| `d` | `Delete` with `Delete "<title>"?` |
| `/` | `Filter`, pre-filled with the current filter |
| Esc | Clears the filter if there is one (`Used`); otherwise `NotUsed` |

  Any other key returns `NotUsed`.
- **Edit:** set `pending_edit = path` and return `Action(RunExternal(editor_command(env VISUAL, env EDITOR, path)))`. `VISUAL` and `EDITOR` are read with `std::env::var` at that moment; the logic itself is in the pure `editor_command`. If `editor_command` returns an error, show it as the `message`.
- **New:**
    1. Validate the title against all titles. On an error, call `set_error` with one of `Title is empty`, `Titles cannot contain '/'`, `Titles cannot start with '.'` or `A note with this title exists`.
    2. Create the file with `OpenOptions::create_new`.
    3. Edit it as above.
- **`external_finished`:**
    - Rescan, select `pending_edit`, reload the preview, then clear `pending_edit`.
    - `FailedToStart(e)` → message `Could not start editor: e`.
    - `Exited { success: false, code }` → message `Editor exited with code N`.
- **Rename:**
    - Validate against all titles except the selected one.
    - If the target path exists and is not the same file (a case-only rename on macOS), show an error.
    - Otherwise `fs::rename`.
- **Delete:**
    - `create_dir_all(dir/.trash)`, then rename the file to `dir/.trash/<trash_name(...)>`, using `ctx.now()`.
- **Filter:** apply the input's value after every key. Enter closes the input and keeps the filter; Esc closes it and clears the filter.
- **Messages:** shown on the bottom line and cleared by the next key.

## Drawing

- **Placement:** if the area is narrower than `stack_below`, the list takes the top 40% (at least 3 rows) and the preview goes below it. Otherwise the list takes the left 40% (at least 20 columns) and the preview goes on the right. A separator line goes between them.
- **List rows:** the title cut with `…`, plus the modification date (`YYYY-MM-DD`, local) right-aligned when there is room. The selected row is reversed when focused.
- Empty folder: `No notes. Press 'n' to create one.`
- **Title:** `Notes (N)`, or `Notes (shown/N)` while filtering.

## Tests

The vectors in `mod.rs`, plus widget tests with a temp folder:
- scan order, ignoring subfolders, hidden files and non-`.md` files;
- `n` + title returns `RunExternal` with the new file and creates it;
- rename;
- delete moves the note into `.trash`;
- a file added from outside is listed on `tick`;
- previews of invalid UTF-8 and of more than 256 KB;
- `external_finished` with `FailedToStart` shows the message.
