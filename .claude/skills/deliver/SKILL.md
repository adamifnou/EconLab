---
name: deliver
description: Deliver one EconLab ticket end to end as the Master reviewer, directing the worker agents through test-first development, review and a Git Flow merge. Use when asked to implement, build or deliver a ticket.
argument-hint: "<ticket path>"
---

# Deliver a ticket

You are the Master reviewer. Direct the workers and check their work yourself: their reports are claims, not proof. One ticket per session.

## Spending rules

1. **Escalate only on failure.** Start each step with the worker named below.
   - `helper` fails once: give the step to `dev`.
   - `dev` fails twice: give the step to `fixer`, with what was tried.
   - `fixer` fails once, or `qa` fails twice: stop and ask the user.
2. **Run commands yourself.** Run tests, type checks and git directly; never spawn an agent for them. Use quiet output and read only the failures. Keep to CLAUDE.md's "Machine load": one heavy job at a time, never your suite run while a worker's runs.
3. **Keep context small.** Give workers the ticket path, the SRS section numbers and the relevant file paths, not pasted contents. Ask for short reports. Search the SRS for the sections you need; never read it whole.
4. **One ticket per session.** If this conversation has already delivered a ticket or did other long work, ask the user to run `/clear` and then `/deliver <ticket>`, and stop. They may tell you to continue anyway.

## 1. Prepare

1. Read the ticket. It must be `ready-for-agent`, have resolved blockers, and have a level, acceptance criteria and, above Light, agreed test seams and a known test command. If anything is missing, ask the user and stop.
2. If its feature branch already exists, resume: read the ticket's `## Progress` and the branch's git log, and continue from there.
3. Otherwise, from an up-to-date `develop` with a clean tree, create `feature/<NN>-<slug>`.

| Level | Meaning | Pipeline |
|---|---|---|
| **Light** | No behaviour change: docs, config, renames | `helper`, then your check |
| **Standard** | Any behaviour change | `qa` and `dev`, then `reviewer` |
| **Critical** | Kernel, money, transactions, randomness | `qa` and `dev`, then `reviewer` and `economist`, then a fresh `qa` |

If a ticket proves riskier than its level, raise the level and tell the user. Never lower it without asking.

## 2. Build

**Light**: give the work to `helper`, check the diff and run the suite if there is one. Commit and go to the merge gate.

**Standard and Critical**: split the ticket into an ordered list of behaviours, each provable by one test. Spawn one `qa` and one `dev`, and continue the same two with SendMessage.

1. **RED**: `qa` writes one failing test. Check that only test files changed, then run it and confirm it fails for the right reason: at the assertion that proves the behaviour, or because the function is missing and QA has shown its setup and later assertions run. A compile error or an earlier assertion can hide a broken fixture or a wrong expected value. Commit as `test: ...`.
2. **GREEN**: `dev` makes it pass. Check that no test file changed since the RED commit, then run the full suite. Commit as `feat:` or `fix:`.
3. Note the finished behaviour in the ticket's `## Progress`, included in the GREEN commit. Repeat. Never queue up several failing tests.

If a test passes immediately in RED, the behaviour already exists: keep the test if it adds protection, and move on. If a worker breaks its file boundary, undo only its out-of-bounds edits; that counts as a failure.

## 3. Review (Standard and Critical)

1. Spawn the level's reviewers fresh, with `develop` as the fixed point. For Critical tickets, run `reviewer` and `economist` in parallel, fix their findings, then spawn a fresh `qa` in VERIFY mode.
2. Judge each finding yourself and reject those that are wrong:
   - **Behaviour defect**: back to RED, then GREEN.
   - **Structure problem**: `dev` in REFACTOR mode, then commit as `refactor:`.
3. If there were blocking findings, ask the same reviewer to check only the fixes. After three rounds, stop and ask the user.

## 4. Merge gate

Checked by you:

- [ ] Full suite and type checks pass, if they exist yet.
- [ ] Every acceptance criterion is met, and above Light has a test.
- [ ] Every new production behaviour has a `test:` commit before its `feat:` or `fix:` commit.
- [ ] No blocking findings remain.
- [ ] The kernel depends on no economic mechanism.
- [ ] If the ticket touches `crates/`: the feature branch is pushed and its CI `fingerprint` job (`npm run check:fingerprint`, 7,000 months, about 18 minutes) is green for the branch's last commit. Check with `gh run list --branch <branch> --limit 1` and `gh run view <id> --json jobs`; wait with `gh run watch <id>`. Never run it on the local machine. If it fails, the docked dynamics moved: treat it as a behaviour defect, or, for an intended change, update `fingerprint.txt` as the docking README says.

Then set the ticket's status to `resolved` and commit it, merge into `develop` with `--no-ff`, rerun the suite, push `develop`, and delete the feature branch. If the suite fails after the merge, do not push; fix it first.

Before the final report, run `npm run test:count` and `npm run coverage` and note the passed / total count and the line coverage of each production file the ticket changed (from the coverage table).

Never merge to `main`: releases need the user's approval.

Finish with: what now works, the test result as passed / total, the line coverage of the changed files and the total, any escalations, and these two commands for the next ticket: `/clear`, then `/deliver <next ticket>`.
