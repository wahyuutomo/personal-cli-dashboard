# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project status

This repository is in the specification phase. There is no source code, build system, package manifest, or test suite yet. The product is a Rust terminal productivity dashboard for Linux and macOS (see `specs/01-solution/SOL-001.md`). Update this file once the Rust project is set up.

## Specs: Sara knowledge tree

Specs are managed with [Sara](https://github.com/cledouarec/sara) (`sara` CLI, built-in model schema). `sara.toml` scans `./specs`.

```sh
sara check --strict          # parse all specs, validate IDs, types and links (run after every spec change)
sara report coverage         # traceability coverage per item type
sara query <ID>              # show an item and its traceability chain
sara init <type> <file.md>   # create a new item with frontmatter (e.g. `sara init sysreq ...`)
sara schema                  # print allowed item types, fields and relations
```

Hierarchy and folders (each item is one Markdown file named by its ID):

| Folder | Type | ID | Links upward with |
|---|---|---|---|
| `specs/01-solution/` | `solution` | `SOL-nnn` | (none) |
| `specs/02-use-cases/` | `use_case` | `UC-nnn` | `refines: [SOL-…]` |
| `specs/03-scenarios/` | `scenario` | `SCEN-nnn` | `refines: [UC-…]` |
| `specs/04-system-requirements/` | `system_requirement` | `SYSREQ-nnn` | `derives_from: [SCEN-…]`, plus optional `depends_on: [SYSREQ-…]` |

Further layers allowed by the schema but not created yet: `system_architecture` (SYSARCH, `satisfies` SYSREQ), `software_requirement` (SWREQ), `software_detailed_design` (SWDD), and `architecture_decision_record` (ADR).

Conventions, matching the owner's other Sara projects:
- Frontmatter has `id`, `type`, `name`, `description`, and the relation fields. System requirements also have a `specification` field holding one "The system SHALL …" sentence, and the body repeats that sentence under an `# <name>` heading.
- Use cases have a short body: a description, then **Actors**, **Precondition** and **Postcondition**.
- Scenarios are Given/When/Then bullet lists.
- Frontmatter fields that the schema doesn't define are rejected unless they are listed in `allowed_custom_fields` in `sara.toml`.

V1 content: UC-001 covers the dashboard shell (layout, config, focus and the widget interface), UC-002 Todos, UC-003 Calendar and UC-004 Notes. The calendar stores no data of its own; it shows todo due dates through the shared widget data requirement (SYSREQ-024/044).
