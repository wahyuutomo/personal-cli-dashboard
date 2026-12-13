---
id: "SWDD-004"
type: software_detailed_design
name: "Configuration format"
description: "TOML layout schema, checks and error lines"
satisfies:
  - "SWREQ-004"
---

# Configuration format

Code: `src/config/` (WP-B). The default file is `src/config/default_config.toml`.

## Schema

The file must have a `[layout]` table. It is the root node. Every node (the root and each entry of `children`) is a table with these keys:

| Key | Type | Notes |
|---|---|---|
| `size` | integer 0..=65535, or string `"N%"` (0..=100) or `"Nfr"` (N ≥ 1) | Optional, default `"1fr"`. Ignored on the root |
| `widget` | string | Makes the node a widget. Must be a known type |
| `options` | table | Only allowed with `widget`. Kept as a raw `toml::Table` |
| `direction` | `"rows"` or `"columns"` | Required for a container |
| `children` | array of tables (`[[...children]]`) | Required for a container, at least one |

A node is either a widget (`widget`, optionally `options`) or a container (`direction` and `children`). Other top-level tables besides `[layout]` are ignored, so later versions can add sections.

## Errors

Collect every error rather than stopping at the first. Do not look inside a node once it has a structural error.

| Problem | Line reported |
|---|---|
| TOML syntax error | From `toml::de::Error::span()` |
| No `[layout]` | `None` |
| Bad `size`, `direction`, or a `widget` value that is not a string | The value's line |
| Unknown widget type: message `unknown widget type "X" (known: calendar, notes, todos)` | The `widget` value's line |
| Unknown key in a node | The key's line |
| Both `widget` and `direction`/`children`; neither; container without `direction`; missing or empty `children`; `options` on a container | The node's header line (`[layout]` or `[[...children]]`) |

**Getting line numbers:** parse with the toml crate's spanned API (e.g. deserialise into `toml::Spanned<toml::Value>`-based structures, or use `toml::de::DeTable` if available). Convert a byte offset to a line by counting `\n` before it, plus 1. If only the first key's span of a table is available, the header line is the nearest line above it that starts with `[` (ignoring leading whitespace).

`Node::line` stores the header line, so the core can report widget `OptionsError`s against it.

## Other functions

- `load(path)`: if reading fails, return one error with `line: None` and the I/O message. Otherwise call `parse`.
- `write_default_if_missing(path)`: `create_dir_all(parent)`, then `OpenOptions::new().write(true).create_new(true)`. If the file already exists, return `Ok(false)`. Write `DEFAULT_CONFIG` and return `Ok(true)`. This never overwrites, even if two copies of the app start at once.

## Tests

The vectors in `src/config/mod.rs`, plus: an `options` table on a container is rejected, an unknown key inside a node is rejected, and a three-level nested layout parses.
