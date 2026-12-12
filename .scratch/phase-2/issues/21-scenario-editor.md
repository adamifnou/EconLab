# 21: The scenario editor: open, edit with forms, see refusals, save

**Status:** ready-for-agent
**Level:** Standard
**Blocked by:** 20
**SRS:** 15.1, 15.4, 18, 22 (Phase 2, item 7), FR-26, FR-27, AC-11, AC-15
**ADRs:** 0001, 0007, new 0008
**Test seams:** the editor's pure TypeScript functions (reading and writing manifest text, form state to manifest), tested with Vitest; the built page, driven in Chromium by Playwright from `tests/browser/`.
**Test command:** `npm run test:ui`, then `npm run test:browser`

## Goal

A person opens a manifest file, or one of the two examples, changes it with forms and no code, sees at once why it is refused if it is, and saves it as a file (AC-15, except running, which is ticket 22).

## Why now

Item 7 of Phase 2 (SRS 22). Ticket 19 made manifest files, and ticket 20 put the engine's catalogue and checks in the browser. This is the first UI code in the repo.

## The idea

A Svelte and TypeScript single page under `ui/`, built by Vite, with the engine from ticket 20 loaded as WebAssembly. The page holds one manifest. Each section of the manifest has a form. After every change, the page asks the engine to `check` the manifest and shows the result next to the form. Saving goes through the engine's `tidy`, so a saved file always has the canonical shape from ticket 19.

## Scope

### 1. The stack (ADR 0008)

- Svelte 5 with TypeScript, built by Vite, in `ui/`. Vitest for unit tests and `svelte-check` for types.
- New npm scripts: `dev` (Vite dev server), `build`, `test:ui` (Vitest) and `check:ui` (svelte-check). `npm run check` runs `check:ui` and `test:ui`, and the browser test runs against the built page.
- ADR 0008 records the choice: Svelte and Vite were chosen over plain TypeScript and over React.

### 2. Opening and saving

| Action | What happens |
|---|---|
| New | A minimal manifest: current engine version, no modules, every category `absent`, a one-period daily calendar, `standard_phases()`, seed 1 |
| Open file | A file picker reads a `.json` file. A refusal from `check` still opens it, so it can be fixed. Text that is not a manifest at all shows the file-stage message and opens nothing. |
| Open example | `first-village.json` or `growth-village.json`, bundled from `examples/` at build time |
| Save | `tidy` the current manifest and download it as `<name>.json`. A file-stage refusal blocks saving. An economy-stage refusal does not, so half-finished work can be kept. |

### 3. Lossless numbers

Whole numbers are read as `BigInt` (`JSON.parse` with source text access) and written back exactly (`JSON.rawJSON`). Decimals stay JS numbers, which are the same 64-bit floats. Opening and saving an example without changes gives the same file, byte for byte.

### 4. The forms

| Section | What can be edited |
|---|---|
| Model | name, version, seed. The engine version is shown, not edited. |
| Modules | add from the catalogue, remove, reorder; each module's parameters as inputs typed from the catalogue (whole number, decimal, yes/no, text, choice), with the unit shown and the default offered |
| Categories | which categories are declared `absent` |
| Entity types | add, remove, rename; properties with name and value type |
| Resources | add, remove; name, unit, nature and the four flags |
| Starting groups | per group: entity type, count, property values, stocks |
| Calendar | unit and periods |

Phases are shown but not edited. They stay the standard list.

### 5. Refusals

After each change, debounced, the page runs `check`. A refusal is shown in a panel with its stage and message. Where the message names a field, a module or a parameter, the matching form is highlighted. Otherwise only the panel shows. A clean check shows "ready to run".

## Interface

New: `ui/` (Svelte app), ADR 0008, npm scripts `dev`, `build`, `test:ui` and `check:ui`, and Vitest and Playwright tests. No Rust changes.

## Design limits

- No Rust changes: everything the page needs is in ticket 20.
- The page never decides on its own whether a manifest is valid. Only `check` does.
- No number is rounded on the way through the page.
- Dev dependencies only: svelte, vite, @sveltejs/vite-plugin-svelte, typescript, svelte-check, vitest. No runtime dependency beyond Svelte.

## Out of scope

- Running and results (ticket 22).
- Undo history, autosave, browser storage.
- Friendlier JSON shapes (ticket 19, Out of scope).
- Editing phases, raw JSON editing, styling beyond plain and readable.

## Acceptance criteria

- [ ] `npm run dev` serves the editor, and `npm run build` produces a static page that loads the wasm engine.
- [ ] Opening either example and saving it unchanged gives a byte-identical file (Vitest on the text functions, Playwright on the page).
- [ ] A manifest with `i64::MAX` in a starting value and a `u64::MAX` seed survives open and save exactly.
- [ ] In Chromium: open `first-village.json`, change a parameter, add a starting group, save, and reopen. The change is there and `check` says ready.
- [ ] A change that makes the economy invalid (for example, removing a module another requires) shows the economy-stage message within a second, and the page does not crash.
- [ ] Opening a broken file shows the file-stage message with its line and column.
- [ ] Every edit in Scope 4 is reachable without typing JSON.
- [ ] ADR 0008 exists. `npm run check` runs the UI checks and passes.

## Decisions

1. Svelte with Vite, in TypeScript (agreed with the user, 2026-12-12).
2. Forms per section, no raw JSON view (agreed with the user, 2026-12-12).

## Progress

- [x] 1. Manifest text: whole numbers read as BigInt and written back exactly; examples round-trip byte for byte.
- [x] 2. New manifest: minimal, every category absent, standard phases, seed 1.
- [x] 3. Value inputs: typed text becomes a tagged value and back, exactly; range left to `check`.
- [x] 4. Edits: add, move and remove modules with catalogue defaults; rename an entity type with its groups; blank entries.
- [x] 5. Refusals: the forms a `check` message names (model, category, module, parameter) are found for highlighting.
- [x] 6. Page: loads the engine, shows its version, starts on a new model, model form, debounced check panel.
- [x] 7. Open an example or a file, save through `tidy` byte for byte (incl. i64::MAX and u64::MAX), New resets.
- [x] 8. Refusals on the page: file-stage message with line and column opens nothing; removing a needed module shows the economy message and highlights the named module.
- [x] 9. Modules: add from the catalogue (parameters without a default left unset), reorder, typed parameter inputs with unit and default, refused parameters highlighted.
- [x] 10. Forms for categories, entity types and properties, resources, starting groups and stocks, calendar and periods; phases shown read-only.
- [x] 12. Review round A: rename an entity type by position; a parameter is highlighted only with its named module, set or not; Null shows empty.
- [x] 13. Review round B: pending checks shown busy, visible highlights incl. model and categories, bad seed text refused, stale values and unlisted parameters removable.
- [x] 14. Review round C: renaming through a name another type shares moves no starting group.
- [x] 15. Review round D: starting groups follow a renamed type once, when the name edit is finished.
