# Identical results on two pinned environments

SRS 17.1 forbids promising cross-platform identical results before tests prove them. We promise bit-identical repeat runs in each of two environments: native Rust on the user's Apple Silicon Mac, and WebAssembly in the Chromium build pinned by Playwright. Matching results between the two is a goal, not yet a promise. Other browsers may run EconLab without any promise.

## Consequences

- The Rust toolchain and Playwright versions are pinned. Chromium is used instead of installed Chrome because Chrome updates itself.
- Each environment has its own reproducibility test. GitHub's runners cover Chromium only if they use the same pinned build, and do not prove the Mac promise.
- Engine results must not depend on unordered map iteration, thread timing or the system clock.

## Amendment (2026-12-20, ticket 36)

Native Rust now also promises bit-identical results on Linux x86_64 (GitHub Actions `ubuntu-24.04`), for the runs a committed fingerprint covers. The Gode and Sunder docking's five primary runs gave the same fingerprint on Apple Silicon and on CI (runs 50662422560 and 50664469645), and `npm run check` compares it on every push, so a change that breaks the match fails CI. Runs no fingerprint covers carry no cross-platform promise. Matching results between native Rust and WebAssembly in Chromium is still a goal, not a promise.
