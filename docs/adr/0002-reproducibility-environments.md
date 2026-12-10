# Identical results on two pinned environments

SRS 17.1 forbids promising cross-platform identical results before tests prove them. We promise bit-identical repeat runs in each of two environments: native Rust on the user's Apple Silicon Mac, and WebAssembly in the Chromium build pinned by Playwright. Matching results between the two is a goal, not yet a promise. Other browsers may run EconLab without any promise.

## Consequences

- The Rust toolchain and Playwright versions are pinned. Chromium is used instead of installed Chrome because Chrome updates itself.
- Each environment has its own reproducibility test. GitHub's runners cover Chromium only if they use the same pinned build, and do not prove the Mac promise.
- Engine results must not depend on unordered map iteration, thread timing or the system clock.
