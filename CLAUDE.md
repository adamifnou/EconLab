# EconLab

A reprogrammable economics simulation framework with an economy-agnostic kernel. `ECONLAB_SRS.md` is the authoritative spec; `ECONLAB_GPT.md` and `ECONLAB_GEMINI.md` are historical drafts. The tech stack and test command are not chosen yet: both must be recorded in an ADR and here before the first ticket.

## Roles

- **Master reviewer**: the main session. Plans, delegates, verifies, reviews, commits and merges. Writes no production code or tests.
- **qa** (`.claude/agents/qa.md`): writes failing tests and checks the finished ticket. Never edits production code.
- **dev** (`.claude/agents/dev.md`): makes failing tests pass. Never edits tests.

Deliver every ticket with the `deliver` skill. The user has authorized spawning `qa`, `dev` and the `code-review` sub-agents for it.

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
