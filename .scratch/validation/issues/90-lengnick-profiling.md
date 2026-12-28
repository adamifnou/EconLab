# 90: Profile and speed up a Lengnick run

**Status:** ready-for-agent (rules final after 92; the `main/0` fingerprint is unchanged)
**Level:** Standard (Critical if the kernel's transaction or event path changes)
**Blocked by:** 88, 89
**SRS:** 17.3
**Test seams:** the fingerprint of `main/0` (`tools/docking/lengnick/fingerprint.ts`, `npm run check:lengnick` and `npm run check:fingerprint`) must stay bit-identical; existing tests stay green
**Test command:** `npm run check`

## Goal

Recommended in ticket 81's triage, raised by the economist's audit (2026-12-27). The full design is about 147 core-hours, about 6 days in series on this machine. The economist expects 3–5× from profiling. Do it before ticket 81's runs, and only after the pilot (87) shows the runs are worth doing.

## Acceptance criteria

- [ ] The months-per-second of `main/0` is measured before and after on the same machine, and the hot spots are written down in the ticket.
- [ ] Changes keep every result bit-identical: the `main/0` fingerprint at 120 and 7,000 months is unchanged.
- [ ] The measured speed-up and the new estimate of the full design's cost are recorded in ticket 81.
- [ ] Profiling runs respect the machine-load rules: one heavy job at a time, half the cores.

## Comments

**Economist triage (2026-12-27, on the user's request):** Needs-info until 87 says "settles". Standard; Critical if the kernel's transaction or event path changes. Target ≥ 3×: main/0 at ≤ 0.047 s a month, down from 0.141. Measure the wall time of main/0 over 300 months, median of 3 runs, release build, nothing else running; also `p8` at k = 3 and θ = 0.10 (low k and θ may cost more a month). Profile with macOS `/usr/bin/sample` (no install). Likely hot spots: `links_of` rebuilds a 7,000-entry BTreeMap twice a tick; `sellers.contains` and `mine.iter().any` scans inside the buyer loops; property lookups by string name; event recording, and the runner scanning every event each tick for its flow metrics. Guardrails: the 120- and 7,000-month fingerprints unchanged; the order of draws, iteration and keys unchanged; no f64 in state and no threads within a run (seeds go to separate processes); no Lengnick-specific shortcut in the kernel; one heavy job at a time, `CARGO_BUILD_JOBS=4`. Order: after 88 (so the bit-identity guard covers the new columns) and 89 (so profiling includes low k).
