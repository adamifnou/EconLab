# 90: Profile and speed up a Lengnick run

**Status:** ready-for-agent (rules final after 92; the `main/0` fingerprint is unchanged)
**Level:** Standard (raised to Critical for a kernel attempt on 2026-12-28, set back with the user when that attempt was reverted; the kernel is unchanged)
**Blocked by:** 88, 89
**SRS:** 17.3
**Test seams:** the fingerprint of `main/0` (`tools/docking/lengnick/fingerprint.ts`, `npm run check:lengnick` and `npm run check:fingerprint`) must stay bit-identical; existing tests stay green
**Test command:** `npm run check`

## Goal

Recommended in ticket 81's triage, raised by the economist's audit (2026-12-27). The full design is about 147 core-hours, about 6 days in series on this machine. The economist expects 3–5× from profiling. Do it before ticket 81's runs, and only after the pilot (87) shows the runs are worth doing.

## Acceptance criteria

- [x] The months-per-second of `main/0` is measured before and after on the same machine, and the hot spots are written down in the ticket.
- [x] Changes keep every result bit-identical: the `main/0` fingerprint at 120 and 7,000 months is unchanged.
- [x] The measured speed-up and the new estimate of the full design's cost are recorded in ticket 81.
- [x] Profiling runs respect the machine-load rules: one heavy job at a time, half the cores.

## Progress

**Baseline (2026-12-28, Apple M2, release build at `55be1f4`, nothing else running, 300 months = 6,300 days, seed 0, three runs, median in bold):**

| Run | Wall time (s) | s a month |
|---|---|---|
| main/0 | 43.75, 43.61, **43.67** | 0.146 |
| p8 k = 3 | 34.76, **34.90**, 35.01 | 0.116 |
| p8 θ = 0.10 | 44.75, **44.83**, 44.89 | 0.149 |

**Hot spots** (`/usr/bin/sample`, 20 s of main/0, line-table symbols, share of all samples):

- `market::search_links` → `find_sellers`: 52%. Of it, `Random::shuffle` about 27% of the whole run: every buyer shuffles all its unknown sellers (about 93) each tick, even when it wants no new link, so the draws are thrown away. `Random::between` and `sip` are most of that.
- `links_of`: about 9%, called from `find_sellers` and `market` each tick, rebuilding the buyer → links map from about 7,000 link entities by property name.
- `market::market`: 7% self, plus its `sellers.contains` filters.
- `filter` + `mine.iter().any` and `sellers.contains` scans in the buyer loops: about 5%.
- Allocation (`malloc`, `realloc`, `free`): about 8% across all of the above.
- Event and change handling in the runner (`observe`): about 3%.

**Mechanism-only steps** (main/0, 300 months, median of 3; fingerprint at 120 months unchanged after each):

| Step | Change | s | Speed-up |
|---|---|---|---|
| 1 | skip the discarded shuffle when a buyer wants no new link | 33.78 | 1.29× |
| 2 | sorted lookups in place of linear seller and link scans | 28.44 | 1.54× |
| 3 | plan stream once a tick; link lists sized once | 24.59 | 1.78× |

After step 3: kernel property lookup by name (`column_of`, `memcmp`, `Table::get`, `property`) about 21% of samples, allocation about 22%. The 3× target needs the kernel; the user chose Critical and to start with the property lookup.

**Kernel attempt (reverted, 2026-12-28):** a per-type name → column index (first a `BTreeMap`, then an FNV-1a hash table; `HashMap` is barred by ADR 0002), with `Transaction::set_property` resolving the column once. Both kept the fingerprint but were slower, timed back to back: step 3 23.15 s, `BTreeMap` 24.20 s, hash 24.63 s. The sampler's share for the name lookup was not time a faster lookup could recover (likely memory access in `Table::get`). Reverted with the user; the kernel is unchanged on this branch.

**Final (2026-12-29, same machine, baseline and final binaries back to back, median of 3, 300 months):**

| Run | Before (s) | After (s) | Speed-up | s a month after |
|---|---|---|---|---|
| main/0 | 45.37 | 23.15 | 1.96× | 0.077 |
| p8 k = 3 | 34.74 | 17.53 | 1.98× | 0.058 |
| p8 θ = 0.10 | 44.57 | 23.76 | 1.88× | 0.079 |

**Bit-identity:** `npm run check:lengnick` (120 months, after each step) and `npm run check:fingerprint` (7,000 months, final) both match `fingerprint.txt`.

Short of the 3× target (≤ 0.047 s a month). Further speed needs a kernel redesign of property storage or change recording: a new ticket if wanted.

## Comments

**Economist triage (2026-12-27, on the user's request):** Needs-info until 87 says "settles". Standard; Critical if the kernel's transaction or event path changes. Target ≥ 3×: main/0 at ≤ 0.047 s a month, down from 0.141. Measure the wall time of main/0 over 300 months, median of 3 runs, release build, nothing else running; also `p8` at k = 3 and θ = 0.10 (low k and θ may cost more a month). Profile with macOS `/usr/bin/sample` (no install). Likely hot spots: `links_of` rebuilds a 7,000-entry BTreeMap twice a tick; `sellers.contains` and `mine.iter().any` scans inside the buyer loops; property lookups by string name; event recording, and the runner scanning every event each tick for its flow metrics. Guardrails: the 120- and 7,000-month fingerprints unchanged; the order of draws, iteration and keys unchanged; no f64 in state and no threads within a run (seeds go to separate processes); no Lengnick-specific shortcut in the kernel; one heavy job at a time, `CARGO_BUILD_JOBS=4`. Order: after 88 (so the bit-identity guard covers the new columns) and 89 (so profiling includes low k).
