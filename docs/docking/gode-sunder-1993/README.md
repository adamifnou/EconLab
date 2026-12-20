# Gode and Sunder (1993) engine inputs

Inputs for the docking run of ticket 36, built from `docs/docking/gode-sunder-1993.md` (protocol 3.2, 5, 7 and 10). Buyers' money is 200 x their units x 3,000 and sellers' is 0, so no run in this folder can run short. Every experiment uses seed 1, no metrics (the output is the `events` records), and lists the `trade` and `cap` events. Run one with `cargo run --release -q -p econlab-experiment -- <file>`.

| File | What it is |
|---|---|
| `market-1.json` to `market-5.json` | The five markets of protocol 3.2. Rule `zi_constrained`, bounds 1 to 200, cap 100,000. |
| `market-N.experiment.json` | Main run: 2,000 periods, scenarios `zi_c` and `zi_u`. |
| `market-N.sensitivity.json` | 1,000 periods: `zi_c_ignore` (R2), and caps 100, 300, 1,000, 3,000 under ZI-C (`zi_c_cap*`) and ZI-U (`zi_u_cap*`) (R3). |
| `market-1-step-split.json` | R1: market 1 with one whole step per trader. |
| `market-5-split-2-4.json`, `market-5-split-4-2.json` | R1: market 5 with two or four buyers and sellers on the sloping units. |
| `market-1-d2.json` | R4 and deviation D2: market 1 with steps 4 to 6 as 87, 83, 78 (values) and 70, 83, 95 (costs); equilibrium 83. |
| `<variant>.experiment.json` | 1,000 periods of `zi_c` for each variant above. |
