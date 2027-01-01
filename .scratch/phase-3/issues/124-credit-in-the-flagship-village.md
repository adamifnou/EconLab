# 124: Credit in the flagship village

**Status:** needs-triage
**Level:** Critical (changes the flagship manifest and a published comparison)
**Blocked by:** 109, 123, 110
**SRS:** 6.4, 17.1, 17.3
**Test seams:** to agree at triage

## Goal

- A `growth_village` and flagship variant with a bank. The bank's type is named `lender`, since `bank` is already the village's `issued_money` issuer (the user, 2027-01-01).
- An `econlab-bench --bank` budget.
- A pre-registered exploratory run on two measures:
  - hours hired over capacity, 78% without credit;
  - the persistence of the detrended series, from the flagship study §4.3.
- Direction only; no pattern is a pass condition.
- It also reports whether credit answers 122's stranded capital.

Split from 109 on the economist's triage, decided by the user (2027-01-01). It waits for 110 because, until then, closing an indebted bakery stops the run.

## Acceptance criteria

To write at triage, with the outcome registered before the first run.
