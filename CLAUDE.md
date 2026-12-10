# EconLab

A reprogrammable economics simulation framework with an economy-agnostic kernel. `ECONLAB_SRS.md` is the authoritative spec; `ECONLAB_GPT.md` and `ECONLAB_GEMINI.md` are historical drafts.

## Tech stack

Decisions and reasons are in `docs/adr/`.

- **Engine** (kernel and economic modules): Rust, native and WebAssembly. The kernel and the modules are separate Cargo packages.
- **UI**, after Phase 1: TypeScript, Node 26, npm.
- **Amounts that must balance**: `i64` whole numbers with checked arithmetic. Never floats.
- **Fast tests**: `cargo test`
- **Full check**, before each merge: `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test`, plus the Chromium test. GitHub Actions runs it on every push.

None of this is installed yet. The first ticket sets it up and records the Chromium test command here.

## Roles

- **Master reviewer**: the main session. Plans, delegates, verifies, reviews, commits and merges. Writes no production code or tests.
- **Workers** (`.claude/agents/`):

| Agent | Model | Job |
|---|---|---|
| `helper` | Haiku | lookups and mechanical edits |
| `qa` | Sonnet | writes failing tests, verifies; never edits production code |
| `dev` | Sonnet | makes tests pass; never edits tests |
| `fixer` | Opus | takes over after `dev` fails twice; never edits tests |
| `reviewer` | Opus | reviews code against ticket and standards; read-only |
| `economist` | Opus | reviews economics on Critical tickets; read-only |

Deliver every ticket with the `deliver` skill, one ticket per session. The user has authorized spawning these workers for it. Use no more expensive model without asking.

## Rules

1. **Tests first.** No production behaviour without a test that was seen failing first. This overrides ponytail's "trivial changes need none". Documentation, config and generated scaffolding are exempt.
2. **Agreed seams.** Each ticket lists its test seams. The user's approval of the ticket is the confirmation the `tdd` skill asks for; workers do not ask again.
3. **Ponytail** (`.claude/skills/ponytail/SKILL.md`, level full) governs all code.
4. **i-have-adhd** (`.claude/skills/i-have-adhd/SKILL.md`) governs the main session's replies to the user. Sub-agents ignore it.
5. The kernel must never depend on a specific economic mechanism (SRS 3.2).

## Git Flow

| Branch | From | Merges into | Who approves |
|---|---|---|---|
| `main` | | | released code only |
| `develop` | `main` | | integration |
| `feature/<NN>-<slug>` | `develop` | `develop` | Master, once every gate passes |
| `release/<version>` | `develop` | `main` (tagged `v<version>`) and `develop` | the user |
| `hotfix/<version>` | `main` | `main` (tagged) and `develop` | the user |

Merge with `--no-ff`. Never commit directly to `main` or `develop`, and never force-push them. Push `develop` after each merge. Commit subjects use `test:`, `feat:`, `fix:`, `refactor:`, `docs:` or `chore:`.

## Agent skills

### Issue tracker

Local markdown files under `.scratch/`, committed to the repo. See `docs/agents/issue-tracker.md`.

### Triage labels

The five default labels. See `docs/agents/triage-labels.md`.

### Domain docs

Single-context. See `docs/agents/domain.md`.
