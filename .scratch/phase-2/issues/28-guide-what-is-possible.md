# 28: The guide's "What isn't possible yet" is out of date

**Status:** needs-triage
**Level:** Light (proposed)
**Blocked by:** none
**SRS:** 16 (observability, documentation of models), 19.4
**Test seams:** none
**Test command:** `cargo test --doc -p econlab-mechanisms`

## Goal

`docs/creating-worlds.md` ends with "What isn't possible yet", which still lists "Saving a world to a file, or making one without writing Rust." Ticket 19 made manifests JSON files (`Manifest::from_text` / `to_text`), and tickets 20–22 added the browser editor that opens, edits, checks and runs them. A reader is told the opposite of what the product does.

Raised by the economist's assessment, `docs/research/2026-12-18-econlab-assessment.md` §4.3 ("A barrier for economists").

## What to do

- Remove or correct the stale line. Say how to save and load a manifest file, and point at the browser editor, in the guide's existing style.
- Read the rest of that section and the guide's intro for other claims tickets 19–25 made false, and fix them too.
- If a new item belongs on the list (for example, new mechanisms still need Rust until ticket 26's rules land), say so plainly.

## Acceptance criteria

- [ ] "What isn't possible yet" lists only things that are not possible on `develop`.
- [ ] The guide says how to save, load and edit a world as a file.
- [ ] The guide's doctests still pass.

## Progress
