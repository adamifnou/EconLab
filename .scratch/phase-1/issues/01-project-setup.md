# 01: Set up the Rust and Node project

**Status:** ready-for-agent
**Level:** Standard
**Blocked by:** none
**SRS:** 3.2, 15.1 (engine version), 18.1
**ADRs:** 0001, 0002
**Test seams:**

1. `engine_version()` in the kernel package's public interface, called natively.
2. The same function, called from JavaScript in Chromium through the WebAssembly package.

**Test command:** `cargo test` (seam 1), `npm run test:browser` (seam 2)

## Goal

One command checks the whole project, locally and on GitHub, and proves that the same Rust code runs on the Mac and in the browser.

`engine_version()` returns the kernel package's Cargo version. It exists because the Model Manifest must declare an engine version, and it is the smallest real behaviour that can prove the setup.

## Scope

### 1. Install on the user's Mac

- Rust through Homebrew's `rustup`, adding it to the PATH in `~/.zshrc`.
- Node 26 through Homebrew. Check which formula provides the current Node 22 first. This changes the default Node for every project on this Mac.
- `wasm-pack`, the tool that builds the WebAssembly package.
- Playwright's Chromium build.

### 2. Project files

- A Cargo workspace whose root is not itself a package, so `cargo test` covers every package:
  - `crates/kernel` (`econlab-kernel`): no dependencies.
  - `crates/wasm` (`econlab-wasm`): browser bindings. May use `wasm-bindgen`; contains no engine logic.
- `rust-toolchain.toml` pinning Rust 1.100.1 with `rustfmt`, `clippy` and the `wasm32-unknown-unknown` target.
- Release builds with `overflow-checks = true` (ADR 0003).
- `clippy.toml` disallowing `HashMap`, `HashSet`, `Instant` and `SystemTime` (ADR 0002).
- Root `package.json` requiring Node 26, with an exact Playwright version. Commit both lockfiles.
- `.gitignore` entries for generated files.

### 3. Commands

- `npm run test:browser`: builds the WebAssembly package and runs the Chromium test.
- `npm run check`: format check, Clippy with warnings as errors, `cargo test`, the kernel dependency check, then the Chromium test. Stops at the first failure.
- Kernel dependency check: fails if `econlab-kernel` depends on any other package in this workspace, including for tests or builds.

### 4. GitHub and docs

- A GitHub Actions workflow running `npm run check` on every push, with the same pinned versions.
- `CLAUDE.md`: replace the full check with `npm run check`, add `npm run test:browser`, and remove the "None of this is installed yet" paragraph.

## Out of scope

Any other engine behaviour, economic module packages, the UI, Vitest, Biome, benchmarks and reproducibility tests.

## Acceptance criteria

- [x] `cargo test` passes and checks that `engine_version()` matches the kernel's Cargo version.
- [x] `npm run test:browser` passes and checks that Chromium returns that same version.
- [x] On a fresh clone with the tools installed, `npm ci && npm run check` passes.
- [x] `npm run check` was seen to fail for each of these, with every deliberate break undone afterwards:
  - badly formatted code
  - a `HashMap` in the kernel
  - a failing Rust test
  - a failing Chromium test
  - a throwaway workspace package added as a kernel dependency
- [ ] The GitHub Actions run passes on the pushed feature branch.
- [x] `CLAUDE.md` lists the working commands.

## Delivery notes

- Order: the Master installs the tools, `dev` builds the scaffolding with no `engine_version()`, then RED and GREEN for each seam in turn. Scaffolding is exempt from tests-first.
- Approving this ticket authorizes the Mac installs above and pushing this feature branch to GitHub before merge, which the Actions criterion needs.
- If GitHub rejects the workflow push for missing permission, or the run's result cannot be read, stop and ask the user.

## Progress

- Tools installed on the Mac.
- Scaffolding built; no `engine_version()` yet.
- Seam 1: `engine_version()` works natively.
- Seam 2: `engine_version()` works in Chromium.
- Deliberate breaks, fresh clone and review all done; no blocking findings.
- Remaining: confirm the GitHub Actions run passed, then merge.
