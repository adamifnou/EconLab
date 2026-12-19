# Floats appear only in derived statistics

The experiment runner computes means, standard deviations, Gini coefficients, confidence intervals and paired differences as `f64`. Floats appear only in these derived statistics. They never appear in simulation state, in amounts, or in anything fed back into a run. ADR 0003 still governs every amount that must balance.

Percentiles, minimum and maximum of whole-number values stay whole numbers, using nearest rank as the benchmark does. Their results are exact values from the run, so they need no float.

These statistics are reported summaries of finished runs. They cannot unbalance accounts, because no closing stock or transfer is computed from them. Whole-number fractions would make means and confidence intervals hard to read, so `f64` is the practical choice here.

Output stays byte-identical for the same inputs because the same `f64` operations run in the same order on one platform.

## Consequences

- Reproducibility of experiment output holds bit-for-bit within a declared environment (ADR 0002). It is not promised across platforms.
- Code that reads a statistic back into a run, or stores one in simulation state, breaks this ADR and needs a new decision.
- Summation order is part of the output. The runner must iterate seeds and scenarios in a fixed order, never in unordered map order (ADR 0002).
