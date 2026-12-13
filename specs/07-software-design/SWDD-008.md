---
id: "SWDD-008"
type: software_detailed_design
name: "Todos widget design"
description: "Todo file model, state, keys, saving and reloading"
satisfies:
  - "SWREQ-012"
---

# Todos widget design

Code (WP-E): `src/widgets/todos/model.rs` (pure) and `src/widgets/todos/mod.rs` (the widget).

## Model (`model.rs`)

- **Splitting lines:** split on `\n`. A line ending in `\r` is CRLF, and the `\r` is removed from the line. `newline` is taken from the first line break. `trailing_newline` is true if the text ends with `\n` or is empty. `""` has no lines, and `"\n"` has one empty line.
- **Task line:** it must start at column 0 with `- ` or `* `, then `[ ]`, `[x]` or `[X]`, then exactly one space. The text is everything after that and may be empty. Anything else, including indented lines, is `Other`.
- **Unchanged tasks:** a parsed task keeps `raw` (the line without its line ending). `set_done` and `set_text` clear it. `Task::new` has `raw: None`.
- **`write`:**
    - Join the lines with `newline`. A task with `raw` is written as `raw`; otherwise as `- [ ] {text}` or `- [x] {text}`.
    - Add a final `newline` if `trailing_newline` is set and there is at least one line.
- **`parse_due`:** split the text on whitespace, take the tokens starting with `due:`, and parse the rest as `%Y-%m-%d` with chrono. The first one that parses wins.
- **`expand_due_shortcuts`:** go through the whitespace-separated tokens and change only the `due:` ones, keeping the original spacing:
    - `due:today` and `due:tomorrow` become `due:YYYY-MM-DD`;
    - a `due:` token that is not a real date gives `Err(DueError { token })`.

## Widget state

- `path`
- `file: Option<TodoFile>`: `None` while the file cannot be read
- `error: Option<String>`
- `last: Option<FileStamp>`
- `show_completed`
- `selected`: an index into the visible tasks
- `scroll`
- `mode: Option<Mode>`, where `Mode` is `Add(TextInput)`, `Edit { line: usize, input: TextInput }` or `Delete { line: usize, confirm: Confirm }`

The visible tasks are the task lines in file order, with done tasks left out when `show_completed` is false.

## Behaviour

- **`start`:** `path = ctx.storage().resolve(options.file, DEFAULT_FILE)`, then `load`, then `publish`.
- **`load`:**
    - File missing → an empty `TodoFile`, no error. The file is not created until the first change.
    - Read error or invalid UTF-8 → `file = None` and `error = Some(message)`. The widget is then read-only: editing keys return `Used` and do nothing.
- **`publish`:** one `DatedItem` per task with a due date. The `text` is the task text with its `due:` tokens removed and trimmed; `done` is copied.
- **Keys** (when `mode` is `None`):

| Key | Action |
|---|---|
| `j`/Down, `k`/Up | Move selection |
| `g`, `G` | First, last |
| `a` | Open `Add` |
| `e`/Enter | Open `Edit` with the selected task's text |
| Space, `x` | Toggle done |
| `d` | Open `Delete` with `Delete "<text cut to 30 chars>"?` |
| `J`, `K` | Swap the selected task with the next or previous visible task, by swapping their line positions (other lines stay where they are). The selection follows |
| `h` | Toggle `show_completed`, keeping the selection on the same task if it is still visible, otherwise clamping it |

  Any other key returns `NotUsed`.
- **Submitting Add or Edit:**
    - Run `expand_due_shortcuts(text.trim(), ctx.today())`. On `Err`, call `input.set_error(format!("Invalid date: {token}"))` and stay open.
    - Add: insert `Line::Task(Task::new(..))` right after the selected task's line, or at the end of the file if there are no tasks, and select it.
    - Edit: `set_text`.
- **After any change:**
    1. `write`, then `safe_write`.
    2. On success, set `last`. On failure, show the error in the widget and keep the change in memory; the next change tries to save again.
    3. `publish`.
- **`tick`:** if `stamp(path) != last`, reload and publish. Keep the selection on the task with the same text, otherwise keep the same index, clamped. If an Add, Edit or Delete was open, it stays open, and a Delete or Edit whose line no longer exists is cancelled.

## Drawing

- Rows look like `[ ] text`. The due token stays in the text. Text that is too wide is cut with `…`, measured with unicode-width.
- **Styles:**
    - done: dim and crossed out;
    - open and due before today: red;
    - due today: yellow;
    - selected row: reversed when focused, bold when not.
- The list scrolls to keep the selection visible.
- Empty list: `No todos. Press 'a' to add one.` (dim).
- An error goes on the first line in red, and the list moves down one line.
- The bottom 2 lines are kept for an open text input, or 1 line for a confirmation (SWDD-005).
- **Title:** `Todos (open/total)`, counting all tasks whatever the filter; `Todos (!)` while there is an error.

## Tests

The model vectors in `model.rs` and the options test in `mod.rs`. Widget tests use a temp folder through `Storage`, a fixed `Ctx` date and `SharedData`:
- `a`, typing, Enter writes the file;
- `d` then `y` deletes;
- `J` keeps a heading in place;
- an outside edit is picked up on `tick`;
- an unreadable file (e.g. invalid UTF-8) is never overwritten;
- the published dated items match the tasks with due dates.
