---
id: "SWDD-008"
type: software_detailed_design
name: "Todos widget design"
description: "Todo file model, state, views, keys, saving and reloading"
satisfies:
  - "SWREQ-012"
  - "SWREQ-016"
---

# Todos widget design

Code: `src/widgets/todos/model.rs` and `src/widgets/todos/schedule.rs` (pure; SWDD-011, WP-J) and `src/widgets/todos/mod.rs` (the widget; V1 was WP-E, v0.2 is WP-L).

## Model (`model.rs`)

- **Splitting lines:** split on `\n`. A line ending in `\r` is CRLF, and the `\r` is removed from the line. `newline` is taken from the first line break. `trailing_newline` is true if the text ends with `\n` or is empty. `""` has no lines, and `"\n"` has one empty line.
- **Task line:** it must start at column 0 with `- ` or `* `, then `[ ]`, `[x]` or `[X]`, then exactly one space. The text is everything after that and may be empty. Anything else, including indented lines, is `Other`.
- **Unchanged tasks:** a parsed task keeps `raw` (the line without its line ending). `set_done` and `set_text` clear it. `Task::new` has `raw: None`.
- **`write`:**
    - Join the lines with `newline`. A task with `raw` is written as `raw`; otherwise as `- [ ] {text}` or `- [x] {text}`.
    - Add a final `newline` if `trailing_newline` is set and there is at least one line.
- **Due dates and times, repeats, entry shortcuts, status and views:** SWDD-011.

## Options

| Key | Type | Default | Error |
|---|---|---|---|
| `file` | string | `<data dir>/todos.md` | `expected a string` |
| `show_completed` | boolean | `true` | `expected a boolean` |
| `period` | `"today"`, `"7d"`, `"30d"` or `"all"` | `"7d"` | `expected one of "today", "7d", "30d", "all"` |
| `snooze_minutes` | integer 1–1440 | 10 | `expected an integer from 1 to 1440` |

Unknown keys: `unknown option`.

## Widget state

- `path`
- `file: Option<TodoFile>`: `None` while the file cannot be read
- `error: Option<String>`
- `notice: Option<String>`: cleared by the next key
- `last: Option<FileStamp>`
- `show_completed`, `period`, `snooze_minutes`
- `now: NaiveDateTime`: set from `ctx.now()` at the start of `start`, `tick` and `handle_key`
- `selected`: an index into the visible tasks
- `scroll`
- `mode: Option<Mode>`, where `Mode` is `Add(TextInput)`, `Edit { line: usize, input: TextInput }` or `Delete { line: usize, confirm: Confirm }`

**Visible tasks** (`visible()`) are the line indices of `build_view(file, now, period, show_completed)` (SWDD-011), group after group, in order. Heading rows are not counted, so the selection never lands on one.

**The selection follows the task.** After any change, a period or filter switch, or a `tick`: if the selected line is still visible, select it again; otherwise keep the same index, clamped. After Add, select the new line if it is visible. After an outside reload, a task with the same text counts as the same task, as in V1.

## Behaviour

- **`start`:** `path = ctx.storage().resolve(options.file, DEFAULT_FILE)`, then `load`, then `publish`.
- **`load`:**
    - File missing → an empty `TodoFile`, no error. The file is not created until the first change.
    - Read error or invalid UTF-8 → `file = None` and `error = Some(message)`. The widget is then read-only: editing keys return `Used` and do nothing.
- **`publish`:** one `DatedItem` per task with a due date. `date = due.date`; `text` is `display_text(text)` (SWDD-011), with `HH:MM ` in front for timed tasks; `done` is copied.
- **`attention()`:** `attention_count(file, now)` (SWDD-011), or 0 while the file is unreadable. The core draws the border red while it is above 0 (SWDD-006).
- **Keys** (when `mode` is `None`):

| Key | Action |
|---|---|
| `j`/Down, `k`/Up | Move selection |
| `g`, `G` | First, last |
| `a` | Open `Add` |
| `e`/Enter | Open `Edit` with the selected task's text |
| Space, `x` | Open task with `repeat` and `due`: `set_text(replace_due(text, next))` with `next = next_occurrence(..)`; if that is `None`, do nothing. Other open task: done. Done task: open again |
| `z` | Only on a `DueNow` task: `set_text(replace_due(text, Due::at(truncate_to_minute(now) + snooze_minutes)))`. On any other task: `Used`, nothing happens |
| `d` | Open `Delete` with `Delete "<text cut to 30 chars>"?` |
| `J`, `K` | Only when the selected task is in the `Unscheduled` group: swap its line with the next or previous task's line in that group (other lines stay where they are). The selection follows. Otherwise `Used`, nothing happens |
| `h` | Toggle `show_completed` |
| `p` | `period = period.next()` |

  Any other key returns `NotUsed`.
- **Submitting Add or Edit:**
    - Run `expand_due_shortcuts(text.trim(), now)`. On `Err(e)`, call `input.set_error(e.to_string())` and stay open.
    - Add: insert `Line::Task(Task::new(..))` right after the selected task's line, or at the end of the file if there are no tasks. If the new line is not visible, set `notice` to `Added for <format_when(due, today)>, outside this view`.
    - Edit: `set_text`.
- **After any change:**
    1. `write`, then `safe_write`.
    2. On success, set `last`. On failure, show the error in the widget and keep the change in memory; the next change tries to save again.
    3. `publish`.
- **`tick`:** update `now`. If `stamp(path) != last`, reload and publish, keeping the selection as described above. If an Add, Edit or Delete was open, it stays open, and a Delete or Edit whose line no longer exists is cancelled. Due timed todos need nothing else: status, styles and `attention()` all follow from `now`.

## Drawing

- **Group heading row:** `── <heading(kind, today)> ` followed by `─` to the full width, dim and bold.
- **Task row:**
    1. A 2-column gutter: `! ` for `DueNow`, otherwise two spaces.
    2. `[ ] ` or `[x] `.
    3. The *when*, followed by a space if there is one:
        - in `Day` groups, `HH:MM` for timed tasks and nothing for dated ones;
        - in every other group, `format_when(due, today)` if the task has a due.
    4. `display_text(text)`.
    5. ` ↻` if the task repeats.

    Text that is too wide is cut with `…`, measured with unicode-width.
- **Styles, by status:**
    - `DueNow`: red and bold;
    - `Overdue`: red;
    - `Today`: yellow;
    - `Done`: dim and crossed out.

    The selected row is reversed when focused and bold when not.
- The list scrolls to keep the selected row visible, and the heading of the selected row's group too when there is room.
- **No tasks in the file:** `No todos. Press 'a' to add one.` (dim).
- **Tasks, but none visible:** `Nothing here. Press 'p' for another period.` (dim).
- An error goes on the first line in red, or else the notice in dim. The list moves down one line.
- The bottom 2 lines are kept for an open text input, or 1 line for a confirmation (SWDD-005).
- **Title:** `Todos: <period label> (open/total)`, counting all tasks whatever the filters, e.g. `Todos: 7 days (3/7)`. When `attention() > 0`: `Todos: 7 days (3/7, 1 due!)`. `Todos (!)` while there is an error.
- **`min_size`:** 20 × 3.

## Tests

The vectors in `model.rs` and `schedule.rs` (SWDD-011), and the options test in `mod.rs` (extended for `period` and `snooze_minutes`). Widget tests use a temp folder through `Storage`, `SharedData` and a fixed `Ctx` time of **2026-12-13 09:00:00**. The V1 widget tests are updated to these expected values:

- `a`, typing `Buy milk due:tomorrow`, Enter writes `- [ ] Buy milk due:2026-12-14\n`. The title is `Todos: 7 days (1/1)`, and one dated item, `Buy milk` on 2026-12-14, is published.
- `x due:soon` keeps the input open and creates no file.
- `d` then `y` deletes; `d` then `n` does not.
- **Toggle and edit:** starting from `# H\n* [X] Caps\n- [ ] two\n`, the first visible task is `two` (Unscheduled comes before Done).
    - Space writes `# H\n* [X] Caps\n- [x] two\n`.
    - `k`, `e`, typing `!`, Enter writes `# H\n- [x] Caps!\n- [x] two\n`.
- `J` then `K` on `- [ ] a\n# H\n- [ ] b\n` gives `- [ ] b\n# H\n- [ ] a\n`, then the original back: the heading stays in place.
- **Hide completed:** on `- [x] a\n- [ ] b\n- [ ] c\n`, `visible()` is `[1, 2, 0]`.
    - `G`, then `h`: `visible()` is `[1, 2]` and `selected` is 1.
    - `h` again: `visible()` is `[1, 2, 0]` and `selected` is still 1.
- An outside edit is picked up on `tick`, and the title becomes `Todos: 7 days (3/3)`.
- An unreadable file (invalid UTF-8) is never overwritten, and the title is `Todos (!)`.
- `q` returns `NotUsed`.
- **Draw (20 × 4):** for `- [ ] hello\n`, cell (0, 0) is `─` (the `Unscheduled` heading) and cell (2, 1) is `[`. With no file, cell (0, 0) is `N`.

New widget tests:
- `p` cycles the period and the title label: `7 days`, then `30 days`, `all`, `today`, and `7 days` again.
- `- [ ] Stand-up due:2026-12-13T09:30\n`:
    - `attention()` is 0 at 09:00;
    - after a `tick` at 09:30:00 it is 1, and the title ends with `, 1 due!)`;
    - drawn, the row starts with `!` and is red.
- `z` on that due task at 09:30:20, with `snooze_minutes = 10`, writes `due:2026-12-13T09:40`, and `attention()` is 0.
- `x` on `- [ ] Pay due:2026-12-01 every:month\n` at 2026-12-13 writes `- [ ] Pay due:2027-01-01 every:month\n`.
- Adding `Renew due:2027-02-01` with period `today` sets the notice `Added for 2027-02-01, outside this view`.
- `J` on a scheduled task changes nothing.
- A timed task publishes `09:30 Stand-up`.
