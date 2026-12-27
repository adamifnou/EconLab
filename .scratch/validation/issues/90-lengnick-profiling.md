# 90: Profile and speed up a Lengnick run

**Status:** needs-triage
**Level:** Standard (proposed: performance changes to production code, behaviour unchanged)
**Blocked by:** 87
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
