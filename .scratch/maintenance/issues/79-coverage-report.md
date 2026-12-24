# 79: Coverage report and test progress

**Status:** ready-for-agent
**Level:** Light (tooling and config, no behaviour change)
**Blocked by:** none
**Test command:** `npm run coverage`

## Goal

The user wants numbers when asking about the state of work: tests passed out of the total, and how much of the engine the tests exercise. Today `cargo test` prints neither a total nor coverage.

- Add a coverage report for the Rust crates with `cargo-llvm-cov` (needs the `llvm-tools-preview` component on the pinned toolchain).
- Add `npm run coverage`: prints a per-file and total line-coverage summary, and writes an HTML report to a git-ignored folder.
- Add `cargo-nextest` for a counted test run (`passed / total`) as `npm run test:count`. `npm run check` keeps `cargo test`, because nextest does not run doctests.
- Document both commands and the one-time install in CLAUDE.md under Tech stack, and in the `deliver` skill's merge-gate report: quote the coverage of the files the ticket changed.

## Acceptance criteria

- [ ] `npm run coverage` prints a per-file and total line-coverage table for the kernel and mechanisms crates and writes the HTML report to a git-ignored folder.
- [ ] `npm run test:count` prints the number of tests passed out of the total.
- [ ] `npm run check` is unchanged in what it runs and still passes.
- [ ] CLAUDE.md and the `deliver` skill name the two commands, and the skill's final report includes the coverage of the changed files.
- [ ] The install steps (tools and toolchain component) are written down, and pinned versions are used.

## Decisions

1. Requested by the user (2026-12-24) during ticket 64, to make status reports quantitative. Approved to deliver straight after 64.
2. Not added to CI for now: coverage builds are slow. Revisit if the user wants a coverage floor.

## Progress

- Tools installed and scripts trialled: 654/654 tests pass under nextest; coverage total 97.13% lines (kernel + mechanisms). `llvm-tools-preview` is installed with rustup rather than added to rust-toolchain.toml, so CI does not download it on every run.

## Comments
