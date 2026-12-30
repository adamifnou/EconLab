# 51: Experiment scenarios override rules and starting groups

**Status:** resolved
**Level:** Critical (raised: it changes the manifest every scenario starts from, so a wrong override silently changes a published comparison)
**Blocked by:** 106 (48 resolved)
**SRS:** 17.3, 17.1, 11.2
**Test seams:** `Experiment::from_text`, `Experiment::manifest_for` and `run_in_order` in `crates/experiment/tests/`; the command-line tool for the flagship check (economist, 2026-12-20)
**Test command:** `cargo test`

## Goal

Split from ticket 48. Today a scenario can override module parameters only. The flagship study therefore needed a separate manifest and a separate experiment file for each rule scenario (`model-nohoard.json`, `model-minwage-10.json`, `model-minwage-40.json`; report §7.3), so the runner could not pair those scenarios with the baseline. SRS 17.3 asks for baseline and intervention scenarios, paired-seed comparisons and rule ablation in one experiment. A scenario should be able to switch a declarative rule on or off, change its numbers, add a rule, and change a starting group's count, values or stocks.

Design, settled. A scenario's `overrides` list takes these shapes. They are applied in listed order to a copy of the manifest:

| Shape | Effect |
|---|---|
| `{"module", "parameter", "value"}` | Unchanged. |
| `{"rule": id, "field": f, "value": v}` | Sets one field of the rule with that id. `f` is `active` (value `{"Boolean": …}`), `priority`, `when.value` or `then.value` (value `{"Integer": …}`). |
| `{"add_rule": {…}}` | Appends a rule, written as in manifest files, after the manifest's rules. Order matters: of two rules with equal priority on one property, the earlier one wins (`crates/model/src/rules.rs:164`). |
| `{"group": i, "entity_type": t, "count": n}` | Sets the count of `initial[i]` (0-based). |
| `{"group": i, "entity_type": t, "property": p, "value": v}` | Sets or adds a starting value, written as in manifest files (`{"Integer": 8}`, `{"Between": …}`, `{"Spread": …}`). |
| `{"group": i, "entity_type": t, "resource": r, "amount": n}` | Sets or adds a starting stock. |

Groups have no names, and one type can have several groups (the flagship has several `ages` groups), so a group is named by its index. `entity_type` must match that group's type, which catches an index that has drifted. Sweeps stay module-only.

## Acceptance criteria

- [x] Manifest equality. On `docs/research/2026-12-19-flagship/model.json`, `manifest_for(s, 1)` equals the separate manifest with seed 1 and its `name` set to `flagship village`, which is the only other difference. This holds for:
  - `nohoard`: rules `alarm` and `calm` with `active` false;
  - `minwage10`: `add_rule` with the `minimum-wage` rule of `model-minwage-10.json`;
  - `minwage40`: the same, with the rule from `model-minwage-40.json`.
- [x] Reference numbers. Run one experiment through the command-line tool with these settings:
  - scenarios `base`, `nohoard`, `minwage10` and `minwage40`;
  - seed 1, 360 days, `every` 30;
  - the 21 metrics of `tests/flagship-check.json`.

  Each override scenario's rows equal the probe's `results/nohoard.csv.gz`, `minwage10.csv.gz` and `minwage40.csv.gz` (seed 1, ticks 30–360) exactly, as ticket 48 did for `base`. Spot check, `money_hh` at day 360: nohoard 443127, minwage10 449478, minwage40 292096 (base 429416).
- [x] Hand table on `tests/trade-village.json`, `every` 3, 6 days:

| scenario | households (count) | bakery bread stock, row 3 / row 6 | labour added per window | bread made per window |
|---|---|---|---|---|
| no overrides | 2 | 6 / 12 | 48 | 24 |
| group 0 (household) count 3 | 3 | 9 / 18 | 72 | 36 |
| group 0 `hours` `{"Integer": 4}` | 2 | 0 / 0 | 24 | 12 |
| group 1 (bakery) bread stock 5 | 2 | 11 / 17 | 48 | 24 |

- [x] Each of the following is refused before any run, with an error that names the scenario and the target:
  - an unknown rule id;
  - a rule field other than the four allowed;
  - a value of the wrong type;
  - a group index out of range;
  - an `entity_type` that is not that group's type;
  - a property not declared on the group's type;
  - a resource not in the manifest;
  - an `add_rule` whose id already exists, or whose content the model refuses (through `Refused`).
- [x] The metadata echoes each scenario as written, with the hash of its own manifest. The hashes of `nohoard`, `minwage10` and `minwage40` differ from `base` and from each other.
- [x] Existing experiment files give identical output: rows, summaries and metadata. Output is deterministic and does not depend on run order.
- [x] Docking guard (economist, 2026-12-29): the manifest hashes pinned by ticket 106 (Lengnick `main/0`, `sens-S1/0`, `p6/0`, one `p8` sweep point, run L, the flagship check) are unchanged, and the output layout `tools/docking/lengnick/compare.ts` reads is unchanged.

## Decisions

1. Drafted by the Master on the economist's request during triage of ticket 48 (2026-12-19).
2. Triaged and approved by the economist on the user's delegation (2026-12-20). Reason: SRS 17.3 requires rule ablation and intervention scenarios paired with the baseline in one experiment, and without this the flagship needed four manifests and pairing done outside the runner.
3. A count override shifts the starting draws of later groups, because all groups draw from one `starting-groups` stream (`crates/model/src/model.rs:229`). Such a scenario therefore pairs less tightly with the baseline, as any change of ids does (ADR 0004). This is expected, not a defect.
4. Priority: after 42, and before the policy studies of 45–47 and any flagship rerun. Parameter overrides are enough for the docking path.
5. Review (2026-12-30): a stock override cannot remove a starting stock; an amount of 0 is refused by the model (`Refused`), as documented on `GroupStock`. A mistyped override key is refused as `Unreadable` (untagged enum), without naming the scenario. Both accepted as limits, not defects.

## Progress

- Step 1: `Override` is an untagged enum (module kind serializes as before); a rule override sets `active`. `nohoard` equals `model-nohoard.json`.
- Step 2: `add_rule` appends a rule. `minwage10` and `minwage40` equal their separate manifests.
- Step 3: rule overrides also set `priority`, `when.value` and `then.value`.
- Step 4: a group count override sets `initial[i].count` (hand table row 2).
- Step 5: a group property override sets or adds a starting value (hand table row 3).
- Step 6: a group stock override sets or adds a starting stock (hand table row 4).
- Step 7: refusals of a bad rule or group target name the scenario and target; a group whose `entity_type` differs is refused.
- Steps 8–11: add_rule refusals, metadata echo and distinct hashes, flagship rule scenarios equal the probe through the CLI, run-order independence: tests pass (behaviour already present). Existing experiment files (flagship check, plan village, p8, trimmed) give byte-identical output on develop and on this branch (Master, one-off).
