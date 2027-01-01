# 125: `fixed_money` checks the supply level, not only its changes

**Status:** needs-triage
**Level:** Standard
**Blocked by:** none
**SRS:** 6.2, 16.1, 18.3
**Test seams:** to agree at triage

## Goal

An edited checkpoint holding more money than the fixed supply is refused, naming `money`. Today `fixed_money` checks only changes, and the `accounting` money row is exempt under it. From 44's review (Master, 2027-01-01); kept out of 109 by the user (2027-01-01).

## Acceptance criteria

To write at triage. At least: AC-13 byte for byte.
