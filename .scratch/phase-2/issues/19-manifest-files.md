# 19: Manifests saved as files

**Status:** ready-for-agent
**Level:** Standard
**Blocked by:** 18
**SRS:** 15.1, 15.3, 15.4, 22 (Phase 2, item 6), FR-26, AC-14
**ADRs:** 0002, 0007
**Test seams:** the public interface of `econlab-model` (`Manifest::to_text`, `Manifest::from_text`), called natively from `crates/model/tests/`; the example files, checked from `crates/bench/tests/`.
**Test command:** `cargo test`

## Goal

A manifest can be written to a file and read back exactly. People can open the file, read it and edit it by hand. Two materially different economies are committed as files, ready for the browser editor in item 7 and for the Phase 2 exit criterion.

## Why now

It is item 6 of Phase 2 (SRS 22), and item 7, the editor, opens and saves these files. AC-14 asks that a saved and reloaded manifest is identical, gives an identical simulation, and that a malformed file is refused with a reason before it runs. Today a manifest only exists as Rust code or inside a checkpoint.

## The idea

A manifest file is plain, indented JSON with a `"format": 1` field first. It is a valid `.json` file with no header line and no checksum. Unlike a checkpoint it is meant to be edited, and `Model::start` already checks everything about its content.

```json
{
  "format": 1,
  "name": "growth village",
  "version": 1,
  "engine": "...",
  "modules": [ ... ],
  ...
  "seed": 18
}
```

`econlab-model` turns a manifest into this text and back. It does no disk I/O, so the browser can use it unchanged. Writing to disk is the caller's job.

## Scope

### 1. Saving and reading

| Function | What it does |
|---|---|
| `Manifest::to_text(&self) -> String` | Indented JSON, `"format": 1` first, then the manifest's fields in their declared order. The same manifest always gives the same text. |
| `Manifest::from_text(text: &str) -> Result<Manifest, ManifestFileError>` | Reads the text back. It checks the format and the shape, not the meaning: that is `Model::start`'s job. |

`from_text(to_text(m)) == m` for every manifest, with every value preserved exactly. That covers whole numbers too large for a float (`i64::MIN`, `i64::MAX`, `u64::MAX` as a seed) and decimals that must round-trip bit for bit (ADR 0007's `float_roundtrip`).

### 2. Refusals

`ManifestFileError` names the cause, so the editor can show it:

| Cause | Example |
|---|---|
| Not JSON | truncated text, a stray comma; the message gives the line and column |
| No `format`, or one that isn't a whole number | `{"name": ...}` |
| A format this engine doesn't read | `"format": 2`, named with the format the engine does read (SRS 15.4) |
| Wrong shape | an unknown field, a missing field, a repeated field, a value of the wrong type; the message names the field |

A file that reads cleanly but describes an invalid economy is refused by `Model::start` with its usual `ManifestError`, before any tick runs.

### 3. The examples

Two files under `examples/`:

| File | Built by | What it is |
|---|---|---|
| `examples/first-village.json` | `econlab_mechanisms::village()` | The Phase 1 village: no money, administrative allocation (AC-01) |
| `examples/growth-village.json` | `econlab_bench::growth_village(1_000)` | Issued money, adjusting prices, population and business (ticket 18) |

A test in `crates/bench/tests/` checks that each file is exactly `to_text` of what its builder makes, and that each starts and runs 30 days. The test rewrites the files when `ECONLAB_BLESS=1` is set, so a deliberate change to a builder is a one-command update that shows in the diff.

## Interface

New in `econlab-model`: `Manifest::to_text`, `Manifest::from_text`, `ManifestFileError`. New files: `examples/first-village.json`, `examples/growth-village.json`. Nothing in `econlab-kernel` or `econlab-mechanisms` changes.

## Design limits

- The kernel stays free of economic mechanisms (SRS 3.2) and of disk I/O. `npm run check:kernel-deps` still passes.
- `econlab-model` reads and writes text only, never files.
- No new dependency: `serde_json` is already there (ADR 0007).
- The manifest types don't change shape. A checkpoint embeds a manifest, so changing them would change the checkpoint format too.
- The format number lives in the file and nowhere else. A checkpoint's manifest stays as it is today, without the field.

## Out of scope

- Friendlier shapes for hand editing, such as parameters as a JSON object rather than a list of pairs. That changes the manifest types and the checkpoint format. If the editor needs it, it gets its own ticket with a format 2 and a migration (SRS 15.4).
- Migrating old formats: there is only format 1.
- Opening and saving files in the browser (item 7).
- A command-line runner for manifest files.

## Known limits

- The JSON follows the Rust types, so values read as `{"Integer": 5}` and parameters as `["name", value]` pairs. It is readable but not elegant.
- A non-finite decimal (infinity, NaN) is written as `null` and refused on reading. `Model::start` refuses such values anyway (found in review).
- The field named for a wrong-type value is the nearest key before the error, so a `":` inside a string or non-ASCII text earlier on the line can name the wrong one. Only the message is affected (found in review).
- Without a checksum, an accidental edit that still makes a valid economy goes unnoticed. That is intended, since hand edits are the point.

## Acceptance criteria

- [ ] `to_text` gives indented JSON with `"format": 1` first, and the same manifest always gives the same text.
- [ ] `from_text(to_text(m)) == m` for the Phase 1 village, the money village and `growth_village(100)`, and for a manifest holding `i64::MIN`, `i64::MAX`, a `u64::MAX` seed and awkward decimals.
- [ ] A manifest saved and reloaded starts a simulation whose checkpoint after 30 days is identical to the original's (AC-14).
- [ ] Each refusal in Scope 2 returns its own cause and a message naming what is wrong, and never panics.
- [ ] A file that reads cleanly but is invalid is refused by `Model::start` before any tick.
- [ ] `examples/first-village.json` and `examples/growth-village.json` are committed, equal `to_text` of their builders, and each runs 30 days with every check passing.
- [ ] `ECONLAB_BLESS=1 cargo test -p econlab-bench` rewrites the examples. Without it the test only compares.
- [ ] The kernel depends on no economic mechanism and does no disk I/O.
- [ ] `npm run check` passes.

## Decisions

1. The file is plain, indented JSON with a `format` field, and no header or checksum (agreed with the user, 2026-12-12).
2. The two examples are committed in this ticket (agreed with the user, 2026-12-12).
3. The level is Standard: no kernel, money or transaction code changes, so no economist review.

## Progress

- [x] 1. `to_text` writes indented JSON with `"format": 1` first; `from_text` reads it back exactly, extreme integers and float bits included.
- [x] 2. Malformed text is refused with its own cause: not JSON (line and column), no format, another format, wrong shape naming the field.
- [x] 3. Builder manifests read back equal; a reloaded manifest gives an identical 30-day checkpoint (AC-14); a clean but invalid file is refused by `Model::start`.
- [x] 4. `examples/first-village.json` and `examples/growth-village.json` committed, equal to their builders, run 30 days; `ECONLAB_BLESS=1` rewrites them.
- [x] Review fixes: non-object text is refused as a wrong shape, a repeated `format` is refused, and a not-JSON message gives its position once.
