# 28: The guide's "What isn't possible yet" is out of date

**Status:** resolved
**Level:** Light
**Blocked by:** none
**SRS:** 16, 19.4, 15.1, AC-14, AC-15
**Test seams:** none
**Test command:** `cargo test --doc -p econlab-mechanisms` (the guide is a doctest, `crates/mechanisms/src/lib.rs`)

## Goal

`docs/creating-worlds.md` ends with "What isn't possible yet", which still lists "Saving a world to a file, or making one without writing Rust." Ticket 19 made manifests JSON files (`Manifest::from_text` / `to_text`), and tickets 20–22 added the browser editor that opens, edits, checks and runs them. A reader is told the opposite of what the product does.

Raised by the economist's assessment, `docs/research/2026-12-18-econlab-assessment.md` §4.3 ("A barrier for economists").

## What to do

- Remove or correct the stale line. Say how to save and load a manifest file, and point at the browser editor, in the guide's existing style.
- Read the rest of that section and the guide's intro for other claims tickets 19–25 made false, and fix them too.
- If a new item belongs on the list (for example, new mechanisms still need Rust until ticket 26's rules land), say so plainly.

- The guide has no `materials_recipe` section (ticket 24), and never mentions Spread references (ticket 23) or per-agent settings outside the module tables (ticket 25). Add them.

## Acceptance criteria

- [x] "What isn't possible yet" lists only things that are not possible on `develop`.
- [x] The guide says how to save, load and edit a world as a file and in the browser editor.
- [x] The guide documents `materials_recipe` (version, category, parameters) like the other modules, plus Spread references, `Between` ranges and per-agent settings.
- [x] The `random_need` section keeps the warning, with its number: need 1 and variation 3 average 1.43.
- [x] The guide's doctests pass.

## Decisions

1. Triage by the economist on the user's delegation (2026-12-18): widened to cover everything tickets 19–25 added that the guide lacks.

## Progress
- Guide updated: intro, save/load as a file, browser editor, Spread, per-agent settings, `materials_recipe`, "What isn't possible yet". Doctests: 8 passed.
