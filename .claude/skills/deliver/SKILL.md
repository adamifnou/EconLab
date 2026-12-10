---
name: deliver
description: Deliver one EconLab ticket end to end as the Master reviewer, directing the qa and dev agents through test-first development, review and a Git Flow merge. Use when asked to implement, build or deliver a ticket.
argument-hint: "<ticket path>"
---

# Deliver a ticket

You are the Master reviewer. Direct the workers and check their work yourself: their reports are claims, not proof. Run one ticket at a time.

## 1. Prepare

1. Read the ticket. It must have `ready-for-agent` status, resolved blockers, acceptance criteria and agreed test seams, and the test command must be known. If anything is missing, ask the user and stop.
2. From an up-to-date `develop` with a clean tree, create `feature/<NN>-<slug>`.
3. Split the ticket into an ordered list of behaviours, each provable by one test.

## 2. Build: one behaviour at a time

Spawn one `qa` and one `dev` agent for the ticket, then continue the same two with SendMessage. Pass file paths, not copied contents.

1. **RED**: ask `qa` for one failing test. Check that only test files changed, then run it yourself and confirm it fails for the right reason. Commit as `test: ...`.
2. **GREEN**: ask `dev` to make it pass. Check that no test file changed since the RED commit, then run the full suite yourself. Commit as `feat:` or `fix:`.
3. Repeat for the next behaviour. Never queue up several failing tests.

If a test passes immediately in RED, the behaviour already exists: keep the test if it adds protection, and move on. If a worker breaks its file boundary, undo only that worker's out-of-bounds edits and send it back. After two failed attempts at one step, stop and ask the user.

## 3. Review

1. Follow `.claude/skills/code-review/SKILL.md` with `develop` as the fixed point. Its sub-agents start fresh, so they are not biased by the build.
2. Ask a **fresh** `qa` agent for VERIFY mode.
3. Judge each finding yourself and reject those that are wrong:
   - **Behaviour defect**: back to RED, then GREEN.
   - **Structure problem**: `dev` in REFACTOR mode, then commit as `refactor:`.
4. Repeat until nothing blocking remains. After three rounds, stop and ask the user.

## 4. Merge gate

All must hold, checked by you:

- [ ] Full suite and type checks pass.
- [ ] Every acceptance criterion has a test.
- [ ] Every production behaviour has a `test:` commit before its `feat:` or `fix:` commit.
- [ ] Code review and QA have no blocking findings.
- [ ] The kernel depends on no economic mechanism.

Then set the ticket's status to `resolved` and commit it, merge into `develop` with `--no-ff`, rerun the suite, push `develop`, and delete the feature branch. If the suite fails after the merge, do not push; fix it first.

Never merge to `main`: releases need the user's approval.

Report to the user: what now works, the test result, and the next unblocked ticket.
