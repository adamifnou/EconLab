//! Pure pattern measures (SRS 16.4, 17.3); worked examples in docs/patterns/pre-registration.md.

use econlab_experiment::{
    PatternRoles, Summary, band_log_ratios, baxter_king, change_share, lag1_autocorrelation,
    pattern_report, population_sd, price_dispersion, seed_measures, share_below_mean, top_share,
};
use serde_json::{Value, json};

#[test]
fn price_dispersion_is_population_sd_over_mean_and_none_without_a_usable_mean() {
    // [90, 100, 110]: mean 100, squared deviations 100, 0, 100, population variance 200/3,
    // sd 8.1650, so CV = 0.08165 (the pre-registration states 0.0816).
    let cv = price_dispersion(&[90, 100, 110]).expect("defined");
    assert!((cv - 0.0816).abs() < 1e-4, "got {cv}");
    // Identical prices have no spread.
    assert_eq!(price_dispersion(&[100, 100]), Some(0.0));
    // No sellers, or a zero mean, leave the ratio undefined.
    assert_eq!(price_dispersion(&[]), None);
    assert_eq!(price_dispersion(&[0, 0]), None);
}

#[test]
fn change_share_pools_transitions_over_sellers_and_is_none_without_any() {
    // [100,100,102,102,102,99]: 2 changes in 5 transitions = 0.4 (pre-registration example).
    assert_eq!(
        change_share(&[vec![100, 100, 102, 102, 102, 99]]),
        Some(0.4)
    );
    // Pooled, not averaged: that path plus [5, 6] (1 change in 1 transition) gives
    // (2 + 1) / (5 + 1) = 0.5; the mean of the per-seller shares would be 0.7.
    assert_eq!(
        change_share(&[vec![100, 100, 102, 102, 102, 99], vec![5, 6]]),
        Some(0.5)
    );
    // No transitions: no paths, or paths of length 0 or 1.
    assert_eq!(change_share(&[]), None);
    assert_eq!(change_share(&[vec![], vec![7]]), None);
}

#[test]
fn band_log_ratios_compare_cycle_band_power_with_the_low_and_high_bands() {
    // N = 8, short = 3, long = 6: j=1 (period 8) is low, j=2 (period 4) is cycle,
    // j=3 (period 2.67) and j=4 (period 2) are high.
    // x_t = 5 + 2cos(2pi*1t/8) + 4cos(2pi*2t/8) + 1cos(2pi*4t/8); the 5 is removed by demeaning.
    // I_j = (A*N/2)^2 for 0<j<N/2 and (A*N)^2 at j=N/2, and 0 where no cosine sits:
    //   I_1 = (2*4)^2 = 64, I_2 = (4*4)^2 = 256, I_3 = 0, I_4 = (1*8)^2 = 64.
    // Means: low 64, cycle 256, high (0 + 64) / 2 = 32.
    // Result: [ln(256/64), ln(256/32)] = [ln 4, ln 8].
    let x: Vec<f64> = (0..8)
        .map(|t| {
            let w = 2.0 * std::f64::consts::PI * t as f64 / 8.0;
            5.0 + 2.0 * w.cos() + 4.0 * (2.0 * w).cos() + (4.0 * w).cos()
        })
        .collect();
    let [low, high] = band_log_ratios(&x, 3.0, 6.0).expect("defined");
    assert!((low - 4f64.ln()).abs() < 1e-9, "got {low}");
    assert!((high - 8f64.ln()).abs() < 1e-9, "got {high}");
    // Empty cycle band: every period (8, 4, 2.67, 2) is below short = 9.
    assert_eq!(band_log_ratios(&x, 9.0, 20.0), None);
    // A constant series has zero power in every band.
    assert_eq!(band_log_ratios(&[3.0; 8], 3.0, 6.0), None);
}

#[test]
fn baxter_king_applies_zero_sum_symmetric_weights_and_drops_k_at_each_end() {
    // k = 1, long = 4, short = 2: a = pi/2, b = pi.
    // B_0 = (pi - pi/2) / pi = 1/2; B_1 = (sin pi - sin(pi/2)) / (pi * 1) = -1/pi.
    // theta = -(B_0 + 2 B_1) / 3 = -(1/2 - 2/pi) / 3.
    // Adjusted: w_1 = -1/pi + theta = -(1/pi + 1/2) / 3 = -0.27277, and since the three weights
    // sum to 0, w_0 = -2 w_1 = 0.54554.
    // x = [1, 2, 4, 8]: y_1 = w_1 (1 + 4) + w_0 * 2 = 5 w_1 - 4 w_1 = w_1,
    //                   y_2 = w_1 (2 + 8) + w_0 * 4 = 10 w_1 - 8 w_1 = 2 w_1.
    let w1 = -(1.0 / std::f64::consts::PI + 0.5) / 3.0;
    let y = baxter_king(&[1.0, 2.0, 4.0, 8.0], 2.0, 4.0, 1);
    assert_eq!(y.len(), 2);
    assert!((y[0] - w1).abs() < 1e-9, "got {y:?}");
    assert!((y[1] - 2.0 * w1).abs() < 1e-9, "got {y:?}");

    // Zero-sum symmetric weights remove a constant and a linear trend (k = 2, N = 10).
    let constant = baxter_king(&[7.0; 10], 18.0, 96.0, 2);
    let trend: Vec<f64> = (0..10).map(|t| 3.0 + 0.5 * t as f64).collect();
    let line = baxter_king(&trend, 18.0, 96.0, 2);
    assert_eq!(constant.len(), 6);
    assert_eq!(line.len(), 6);
    assert!(
        constant.iter().chain(&line).all(|v| v.abs() < 1e-9),
        "{constant:?} {line:?}"
    );

    // N <= 2k leaves nothing.
    assert!(baxter_king(&[1.0, 2.0, 3.0, 4.0], 2.0, 4.0, 2).is_empty());
    assert!(baxter_king(&[], 2.0, 4.0, 1).is_empty());
}

#[test]
fn lag1_autocorrelation_is_the_lagged_cross_product_over_the_variance_sum() {
    // [1, 2, 3, 4]: mean 2.5, deviations -1.5, -0.5, 0.5, 1.5.
    // Numerator (-1.5)(-0.5) + (-0.5)(0.5) + (0.5)(1.5) = 0.75 - 0.25 + 0.75 = 1.25.
    // Denominator 2.25 + 0.25 + 0.25 + 2.25 = 5, so rho = 0.25.
    let r = lag1_autocorrelation(&[1.0, 2.0, 3.0, 4.0]).expect("defined");
    assert!((r - 0.25).abs() < 1e-9, "got {r}");
    // [1, -1, 1, -1]: mean 0. Numerator -1 - 1 - 1 = -3, denominator 4, so rho = -0.75.
    let r = lag1_autocorrelation(&[1.0, -1.0, 1.0, -1.0]).expect("defined");
    assert!((r + 0.75).abs() < 1e-9, "got {r}");
    // Too short, or no variance.
    assert_eq!(lag1_autocorrelation(&[]), None);
    assert_eq!(lag1_autocorrelation(&[5.0]), None);
    assert_eq!(lag1_autocorrelation(&[2.0, 2.0, 2.0]), None);
}

#[test]
fn population_sd_divides_by_n_and_is_none_when_empty() {
    // [1, 2, 3, 4]: sum of squared deviations 5, divided by N = 4 gives 1.25, sd = 1.118034.
    let sd = population_sd(&[1.0, 2.0, 3.0, 4.0]).expect("defined");
    assert!((sd - 1.25f64.sqrt()).abs() < 1e-9, "got {sd}");
    // [1, -1, 1, -1]: mean 0, variance 4 / 4 = 1, sd = 1.
    let sd = population_sd(&[1.0, -1.0, 1.0, -1.0]).expect("defined");
    assert!((sd - 1.0).abs() < 1e-9, "got {sd}");
    // A single value has sd 0; no values have none.
    assert_eq!(population_sd(&[7.0]), Some(0.0));
    assert_eq!(population_sd(&[]), None);
}

#[test]
fn share_below_mean_counts_values_strictly_below_the_mean() {
    // [1, 1, 2, 8]: mean 12 / 4 = 3; 1, 1 and 2 are below it, 8 is not: 3 / 4.
    assert_eq!(share_below_mean(&[1, 1, 2, 8]), Some(0.75));
    // [5, 5, 5]: every value equals the mean, none is strictly below.
    assert_eq!(share_below_mean(&[5, 5, 5]), Some(0.0));
    assert_eq!(share_below_mean(&[]), None);
}

#[test]
fn top_share_sums_the_largest_ceil_n_times_fraction_values_over_the_total() {
    // [1, 1, 2, 8], total 12, fraction 0.25: ceil(4 * 0.25) = 1 value, 8 / 12.
    let s = top_share(&[1, 1, 2, 8], 0.25).expect("defined");
    assert!((s - 8.0 / 12.0).abs() < 1e-9, "got {s}");
    // 1..=12, total 78, fraction 0.1: n * fraction = 1.2, ceil gives 2 values, (12 + 11) / 78.
    let sizes: Vec<i64> = (1..=12).collect();
    let s = top_share(&sizes, 0.1).expect("defined");
    assert!((s - 23.0 / 78.0).abs() < 1e-9, "got {s}");
    // Any positive fraction takes at least one value: ceil(4 * 0.01) = 1, so 8 / 12.
    let s = top_share(&[1, 1, 2, 8], 0.01).expect("defined");
    assert!((s - 8.0 / 12.0).abs() < 1e-9, "got {s}");
    // The whole population holds everything.
    assert_eq!(top_share(&[1, 1, 2, 8], 1.0), Some(1.0));
    // No values, or a zero total.
    assert_eq!(top_share(&[], 0.1), None);
    assert_eq!(top_share(&[0, 0], 0.5), None);
}

fn roles() -> PatternRoles {
    PatternRoles {
        after_tick: 10,
        prices: "price".into(),
        output: "out".into(),
        employment: "emp".into(),
        wealth: "wealth".into(),
        income: "inc".into(),
        sizes: "size".into(),
        short: 2.5,
        long: 4.0,
        k: 1,
        top: 0.25,
    }
}

fn row(seed: u64, tick: u64, metric: &str, value: Value, ids: Option<Value>) -> Value {
    let mut r =
        json!({"scenario": "base", "seed": seed, "tick": tick, "metric": metric, "value": value});
    if let Some(ids) = ids {
        r["ids"] = ids;
    }
    r
}

/// Seed 1 is the one under test. Its rows at ticks 5 and 10 are burn-in (after_tick is 10) and
/// seed 2 holds different values everywhere; neither may reach the measures.
fn rows() -> Vec<Value> {
    // Prices: three ids; at tick 30 the ids come in a different order.
    let mut rows = vec![row(
        1,
        20,
        "price",
        json!([100, 100, 100]),
        Some(json!([1, 2, 3])),
    )];
    rows.push(row(
        1,
        30,
        "price",
        json!([102, 100, 100]),
        Some(json!([3, 1, 2])),
    ));
    rows.push(row(
        1,
        40,
        "price",
        json!([100, 100, 102]),
        Some(json!([1, 2, 3])),
    ));
    rows.push(row(
        1,
        10,
        "price",
        json!([1, 50, 90]),
        Some(json!([1, 2, 3])),
    ));
    rows.push(row(
        2,
        20,
        "price",
        json!([5, 50, 500]),
        Some(json!([1, 2, 3])),
    ));
    // Output and employment: six months from tick 20, output rows out of tick order.
    for (tick, v) in [(70, 6), (20, 3), (30, 5), (40, 4), (60, 2), (50, 8)] {
        rows.push(row(1, tick, "out", json!(v), None));
    }
    for (tick, v) in [(20, 10), (30, 12), (40, 9), (50, 13), (60, 11), (70, 15)] {
        rows.push(row(1, tick, "emp", json!(v), None));
    }
    rows.push(row(1, 5, "out", json!(1000), None));
    rows.push(row(1, 10, "emp", json!(-7), None));
    rows.push(row(2, 20, "out", json!(77), None));
    rows.push(row(2, 30, "emp", json!(-3), None));
    // Wealth and income at two years (ticks 30 and 60).
    rows.push(row(1, 30, "wealth", json!([1, 3]), Some(json!([1, 2]))));
    rows.push(row(1, 60, "wealth", json!([0, 4]), Some(json!([1, 2]))));
    rows.push(row(1, 30, "inc", json!([2, 2]), Some(json!([1, 2]))));
    rows.push(row(1, 60, "inc", json!([3, 1]), Some(json!([2, 1]))));
    rows.push(row(1, 10, "wealth", json!([0, 9]), Some(json!([1, 2]))));
    rows.push(row(2, 30, "inc", json!([0, 9]), Some(json!([1, 2]))));
    // Firm sizes.
    rows.push(row(1, 20, "size", json!([1, 1, 2, 8]), None));
    rows.push(row(1, 30, "size", json!([5, 5, 5, 5]), None));
    rows.push(row(1, 10, "size", json!([0, 0, 0, 9]), None));
    rows.push(row(2, 20, "size", json!([1, 2, 3, 9]), None));
    rows
}

#[test]
fn seed_measures_for_prices_inequality_and_sizes_use_only_the_seed_after_burn_in() {
    let m = seed_measures(&rows(), 1, &roles()).expect("measures");
    let close = |got: Option<f64>, want: f64, what: &str| {
        let got = got.unwrap_or_else(|| panic!("{what} is None"));
        assert!((got - want).abs() < 1e-9, "{what}: got {got}, want {want}");
    };
    // Mean CV over the three price rows: 0, cv([102,100,100]), cv([100,100,102]).
    // The last two are the same multiset, about 0.009366, so the mean is about 0.006244.
    let cv = price_dispersion(&[102, 100, 100]).unwrap();
    close(m.price_cv, 2.0 * cv / 3.0, "price_cv");
    // Paths by id: 1 -> 100,100,100; 2 -> 100,100,100; 3 -> 100,102,102.
    // One change in 6 transitions. Reading the ids by position would give 3/6.
    close(m.price_change_share, 1.0 / 6.0, "price_change_share");
    // Gini of two values [a, b] is |a - b| / (2 (a + b)): wealth [1,3] 0.25 and [0,4] 0.5;
    // income [2,2] 0 and [3,1] 0.25. Means 0.375 and 0.125, gap mean(0.25, 0.25) = 0.25, ratio 3.
    close(m.wealth_gini, 0.375, "wealth_gini");
    close(m.income_gini, 0.125, "income_gini");
    close(m.gini_gap, 0.25, "gini_gap");
    close(m.gini_ratio, 3.0, "gini_ratio");
    // Sizes [1,1,2,8] and [5,5,5,5], top fraction 0.25.
    // Below mean: 3/4 and 0 -> 0.375. Gini: 11/24 (sum of pairwise gaps 44 / 16 / (2 * 3)) and 0
    // -> 11/48. Top share: 8/12 and 5/20 -> (2/3 + 1/4) / 2 = 11/24.
    close(m.size_share_below_mean, 0.375, "size_share_below_mean");
    close(m.size_gini, 11.0 / 48.0, "size_gini");
    close(m.size_top_share, 11.0 / 24.0, "size_top_share");
}

#[test]
fn seed_measures_for_output_and_employment_filter_the_tick_ordered_series() {
    let m = seed_measures(&rows(), 1, &roles()).expect("measures");
    // Output by tick 20..70 is [3, 5, 4, 8, 2, 6]; employment is [10, 12, 9, 13, 11, 15].
    // Periodogram powers (N = 6, j = 1..3, periods 6, 3, 2): output 7, 13, 100; employment
    // 19, 1, 100. With short 2.5 and long 4 the bands are low j=1, cycle j=2, high j=3.
    let bands = |got: Option<[f64; 2]>, series: &[f64]| {
        let want = band_log_ratios(series, 2.5, 4.0).expect("bands");
        let got = got.expect("bands");
        assert!((got[0] - want[0]).abs() < 1e-9 && (got[1] - want[1]).abs() < 1e-9);
    };
    bands(m.output_bands, &[3.0, 5.0, 4.0, 8.0, 2.0, 6.0]);
    bands(m.employment_bands, &[10.0, 12.0, 9.0, 13.0, 11.0, 15.0]);
    // Baxter-King with k = 1 leaves 4 values; the report holds their sd and lag-1 autocorrelation.
    let out = baxter_king(&[3.0, 5.0, 4.0, 8.0, 2.0, 6.0], 2.5, 4.0, 1);
    let emp = baxter_king(&[10.0, 12.0, 9.0, 13.0, 11.0, 15.0], 2.5, 4.0, 1);
    for (got, want) in [
        (m.output_bk_sd, population_sd(&out)),
        (m.output_bk_lag1, lag1_autocorrelation(&out)),
        (m.employment_bk_sd, population_sd(&emp)),
        (m.employment_bk_lag1, lag1_autocorrelation(&emp)),
    ] {
        let (got, want) = (got.expect("measure"), want.expect("defined"));
        assert!((got - want).abs() < 1e-9, "got {got}, want {want}");
    }
}

#[test]
fn seed_measures_name_a_metric_with_no_rows_after_burn_in() {
    // No such metric at all.
    let mut missing = roles();
    missing.output = "missing".into();
    let err = seed_measures(&rows(), 1, &missing).expect_err("no rows");
    assert!(err.contains("missing"), "{err}");
    // A metric whose only rows sit at or before after_tick counts as having none, while every
    // other metric still has rows, so only this one can be named.
    let mut with_early = rows();
    with_early.push(row(1, 10, "early", json!(1), None));
    let mut early = roles();
    early.output = "early".into();
    let err = seed_measures(&with_early, 1, &early).expect_err("burn-in only");
    assert!(err.contains("early"), "{err}");
    // A seed with no rows at all.
    assert!(seed_measures(&rows(), 3, &roles()).is_err());
}

/// One seed of a tiny run: two price rows (the second is `p2`), three months of output and
/// employment (too short for any band, and Baxter-King with k = 1 leaves one value), one year of
/// wealth and income (Gini gap 0.25 - 0 = 0.25) and one size row (share below the mean 0.75).
fn seed_rows(seed: u64, p2: [i64; 2]) -> Vec<Value> {
    let ids = || Some(json!([1, 2]));
    let mut rows = vec![
        row(seed, 1, "price", json!([100, 100]), ids()),
        row(seed, 2, "price", json!(p2), ids()),
        row(seed, 2, "wealth", json!([1, 3]), ids()),
        row(seed, 2, "inc", json!([2, 2]), ids()),
        row(seed, 2, "size", json!([1, 1, 2, 8]), None),
    ];
    for (tick, out, emp) in [(1, 3, 10), (2, 5, 12), (3, 4, 9)] {
        rows.push(row(seed, tick, "out", json!(out), None));
        rows.push(row(seed, tick, "emp", json!(emp), None));
    }
    rows
}

fn run_output(seeds: &[u64]) -> Value {
    let mut rows = seed_rows(1, [100, 100]);
    rows.extend(seed_rows(2, [100, 150]));
    rows.extend(seed_rows(3, [100, 300]));
    json!({"metadata": {"seeds": seeds}, "rows": rows})
}

fn bounds(entry: &Value) -> (f64, f64) {
    let ci = entry["ci95"].as_array().expect("ci95 is [lo, hi]");
    (ci[0].as_f64().unwrap(), ci[1].as_f64().unwrap())
}

#[test]
fn pattern_report_summarises_each_measure_over_seeds_and_gives_a_verdict_per_pattern() {
    let mut roles = roles();
    roles.after_tick = 0;
    let report = pattern_report(&run_output(&[1, 2, 3]), &roles).expect("report");
    // Shape: {"seeds": n, "measures": {name: {"n", "mean", "ci95": [lo, hi]}},
    //         "patterns": {name: verdict}, "spell_length": x}; ci95 and mean are null when absent.
    assert_eq!(report["seeds"], 3);
    let m = &report["measures"];

    // Price CV per seed: prices [100, p] have CV |p - 100| / (p + 100), averaged with the
    // first row's 0: seed 1 gives 0, seed 2 (0 + 50/250) / 2 = 0.1, seed 3 (0 + 200/400) / 2
    // = 0.25. Their mean is 0.35 / 3 and the interval is the t-interval of Summary.
    assert_eq!(m["price_cv"]["n"], 3);
    assert!((m["price_cv"]["mean"].as_f64().unwrap() - 0.35 / 3.0).abs() < 1e-9);
    let (lo, hi) = Summary::of(&[0.0, 0.1, 0.25]).unwrap().ci95.unwrap();
    let (got_lo, got_hi) = bounds(&m["price_cv"]);
    assert!((got_lo - lo).abs() < 1e-9 && (got_hi - hi).abs() < 1e-9);

    // Change share per seed: 0 of 2, 1 of 2, 1 of 2 transitions: 0, 0.5, 0.5, mean 1/3,
    // so the mean spell length is 1 / (1/3) = 3.
    assert!((m["price_change_share"]["mean"].as_f64().unwrap() - 1.0 / 3.0).abs() < 1e-9);
    assert!((report["spell_length"].as_f64().unwrap() - 3.0).abs() < 1e-9);

    // The same in every seed: gap 0.25 (so the interval is [0.25, 0.25]), share below mean 0.75.
    assert!((m["gini_gap"]["mean"].as_f64().unwrap() - 0.25).abs() < 1e-9);
    let (lo, hi) = bounds(&m["gini_gap"]);
    assert!((lo - 0.25).abs() < 1e-9 && (hi - 0.25).abs() < 1e-9);
    assert!((m["size_share_below_mean"]["mean"].as_f64().unwrap() - 0.75).abs() < 1e-9);

    // Three months are too few for any band: the four band measures have no seed values.
    for name in [
        "output_cycle_vs_low",
        "output_cycle_vs_high",
        "employment_cycle_vs_low",
        "employment_cycle_vs_high",
    ] {
        assert_eq!(m[name]["n"], 0, "{name}");
        assert!(m[name]["ci95"].is_null(), "{name}");
    }

    // Verdicts: the CV interval reaches below 0.01, the change-share interval reaches below 0,
    // the bands are unmeasurable, and the gap and the below-mean share are clear of 0 and 0.5.
    let p = &report["patterns"];
    assert_eq!(p["prices_dispersion"], "not observed");
    assert_eq!(p["prices_steps"], "not observed");
    assert_eq!(p["cycles"], "not measurable");
    assert_eq!(p["inequality"], "observed");
    assert_eq!(p["firm_sizes"], "observed");
}

#[test]
fn pattern_report_fails_when_a_listed_seed_has_no_rows() {
    let mut roles = roles();
    roles.after_tick = 0;
    assert!(pattern_report(&run_output(&[1, 2, 3, 4]), &roles).is_err());
}

#[test]
fn band_log_ratios_put_periods_equal_to_short_or_long_in_the_cycle_band() {
    // N = 8, long = 4, short = 8 / 3: j = 2 has period exactly 4 and j = 3 exactly 8 / 3, so
    // both sit on a band edge and belong to the cycle band; j = 1 (period 8) is low and
    // j = 4 (period 2) is high.
    // x_t = 3 + 1cos(w t) + 4cos(2w t) + 2cos(3w t) + 1cos(4w t), w = 2pi/8.
    // I_j = (A N / 2)^2 for j < 4 and (A N)^2 at j = 4:
    //   I_1 = 16, I_2 = 256, I_3 = 64, I_4 = 64.
    // Cycle mean (256 + 64) / 2 = 160, low 16, high 64: [ln 10, ln 2.5].
    // An exclusive edge would move j = 2 or j = 3 out of the cycle band and change both.
    let x = cos_series([1.0, 4.0, 2.0, 1.0]);
    let [low, high] = band_log_ratios(&x, 8.0 / 3.0, 4.0).expect("defined");
    assert!((low - 10f64.ln()).abs() < 1e-9, "got {low}");
    assert!((high - 2.5f64.ln()).abs() < 1e-9, "got {high}");
}

/// `3 + sum_j a[j-1] cos(2 pi j t / 8)` for t = 0..8; the series has power only at j = 1..=4.
fn cos_series(a: [f64; 4]) -> Vec<f64> {
    (0..8)
        .map(|t| {
            let w = 2.0 * std::f64::consts::PI * t as f64 / 8.0;
            3.0 + a[0] * w.cos()
                + a[1] * (2.0 * w).cos()
                + a[2] * (3.0 * w).cos()
                + a[3] * (4.0 * w).cos()
        })
        .collect()
}

/// Roles for the 8-month fixtures below: periods 8 (low), 4 (cycle), 2.67 and 2 (high).
fn lab_roles() -> PatternRoles {
    let mut r = roles();
    r.after_tick = 0;
    r.short = 3.0;
    r.long = 6.0;
    r
}

/// One seed: the given price rows (ids 1..), 8 months of output and employment built from
/// `cos_series`, and one year of wealth `[1, 1 + 2s]`, income `[2, 2 + s]` and sizes `[1, 1, 2, 8 + s]`.
fn lab_seed(seed: u64, prices: &[Vec<i64>], out: [f64; 4], emp: [f64; 4], s: i64) -> Vec<Value> {
    let mut rows = vec![];
    for (i, p) in prices.iter().enumerate() {
        let ids: Vec<usize> = (1..=p.len()).collect();
        rows.push(row(seed, i as u64 + 1, "price", json!(p), Some(json!(ids))));
    }
    for (t, (o, e)) in cos_series(out).into_iter().zip(cos_series(emp)).enumerate() {
        rows.push(row(seed, t as u64 + 1, "out", json!(o), None));
        rows.push(row(seed, t as u64 + 1, "emp", json!(e), None));
    }
    rows.push(row(
        seed,
        1,
        "wealth",
        json!([1, 1 + 2 * s]),
        Some(json!([1, 2])),
    ));
    rows.push(row(seed, 1, "inc", json!([2, 2 + s]), Some(json!([1, 2]))));
    rows.push(row(seed, 1, "size", json!([1, 1, 2, 8 + s]), None));
    rows
}

fn lab_report(seeds: &[Vec<Value>]) -> Value {
    let rows: Vec<Value> = seeds.iter().flatten().cloned().collect();
    let ids: Vec<usize> = (1..=seeds.len()).collect();
    let output = json!({"metadata": {"seeds": ids}, "rows": rows});
    pattern_report(&output, &lab_roles()).expect("report")
}

fn ci(report: &Value, measure: &str) -> (f64, f64) {
    bounds(&report["measures"][measure])
}

fn flat() -> Vec<Vec<i64>> {
    vec![vec![100, 100]]
}

#[test]
fn pattern_report_observes_dispersion_only_when_the_ci_lower_bound_exceeds_0_01() {
    // One price row [1000, 1000 + d] has CV d / (2000 + d).
    let cv_report = |ds: [i64; 3]| {
        let seeds: Vec<Vec<Value>> = ds
            .iter()
            .enumerate()
            .map(|(i, &d)| {
                let prices = vec![vec![1000, 1000 + d]];
                lab_seed(i as u64 + 1, &prices, [1.0; 4], [1.0; 4], 1)
            })
            .collect();
        lab_report(&seeds)
    };
    // d = 29, 41, 54: CVs 0.0143, 0.0201, 0.0263, mean 0.0202, interval about (0.0053, 0.0351).
    // The lower bound is above 0 but below 0.01.
    let wide = cv_report([29, 41, 54]);
    let (lo, _) = ci(&wide, "price_cv");
    assert!(lo > 0.0 && lo < 0.01, "lower bound {lo}");
    assert_eq!(wide["patterns"]["prices_dispersion"], "not observed");
    // d = 40, 41, 39: CVs 0.0196, 0.0201, 0.0191, interval about (0.0184, 0.0208), above 0.01.
    let tight = cv_report([40, 41, 39]);
    let (lo, _) = ci(&tight, "price_cv");
    assert!(lo > 0.01, "lower bound {lo}");
    assert_eq!(tight["patterns"]["prices_dispersion"], "observed");
}

#[test]
fn pattern_report_observes_steps_only_when_the_whole_ci_lies_inside_0_and_0_5() {
    // Ten firms, two months; the first `changed` firms raise their price: share = changed / 10.
    let steps_report = |changed: [usize; 3]| {
        let seeds: Vec<Vec<Value>> = changed
            .iter()
            .enumerate()
            .map(|(i, &m)| {
                let after: Vec<i64> = (0..10).map(|f| if f < m { 101 } else { 100 }).collect();
                lab_seed(i as u64 + 1, &[vec![100; 10], after], [1.0; 4], [1.0; 4], 1)
            })
            .collect();
        lab_report(&seeds)
    };
    // Shares 0.4, 0.5, 0.6: interval about (0.252, 0.748). Above 0 but reaching past 0.5.
    let high = steps_report([4, 5, 6]);
    let (lo, hi) = ci(&high, "price_change_share");
    assert!(lo > 0.0 && hi >= 0.5, "interval ({lo}, {hi})");
    assert_eq!(high["patterns"]["prices_steps"], "not observed");
    // Shares 0.3, 0.3, 0.4: interval about (0.190, 0.477), inside (0, 0.5).
    let inside = steps_report([3, 3, 4]);
    let (lo, hi) = ci(&inside, "price_change_share");
    assert!(lo > 0.0 && hi < 0.5, "interval ({lo}, {hi})");
    assert_eq!(inside["patterns"]["prices_steps"], "observed");
}

#[test]
fn pattern_report_observes_cycles_only_when_all_four_band_intervals_are_above_0() {
    // Per seed the cycle amplitude A2 is 4, 5, 6 (seeds 1..3) and the other amplitudes are 1,
    // so I_1 = 16, I_2 = 16 A2^2, I_3 = 16, I_4 = 64: low mean 16, cycle mean 16 A2^2,
    // high mean (16 + 64) / 2 = 40. Hence cycle-vs-low = ln(A2^2) = 2 ln A2 and
    // cycle-vs-high = ln(16 A2^2 / 40) = ln(0.4 A2^2), which are different numbers.
    let amps = [4.0_f64, 5.0, 6.0];
    let run = |out_a4: f64| {
        let seeds: Vec<Vec<Value>> = amps
            .iter()
            .enumerate()
            .map(|(i, &a)| {
                lab_seed(
                    i as u64 + 1,
                    &flat(),
                    [1.0, a, 1.0, out_a4],
                    [1.0, a, 1.0, 1.0],
                    1,
                )
            })
            .collect();
        lab_report(&seeds)
    };
    let mean = |f: fn(f64) -> f64| amps.iter().map(|&a| f(a)).sum::<f64>() / 3.0;
    let low = mean(|a| 2.0 * a.ln());
    let high = mean(|a| (0.4 * a * a).ln());
    let near = |report: &Value, name: &str, want: f64| {
        let got = report["measures"][name]["mean"].as_f64().unwrap();
        assert!((got - want).abs() < 1e-9, "{name}: got {got}, want {want}");
    };

    // All four intervals are above 0 (about (2.18, 4.20) and (1.27, 3.28)).
    let all = run(1.0);
    near(&all, "output_cycle_vs_low", low);
    near(&all, "output_cycle_vs_high", high);
    near(&all, "employment_cycle_vs_low", low);
    near(&all, "employment_cycle_vs_high", high);
    for name in [
        "output_cycle_vs_low",
        "output_cycle_vs_high",
        "employment_cycle_vs_low",
        "employment_cycle_vs_high",
    ] {
        assert!(ci(&all, name).0 > 0.0, "{name}");
    }
    assert_eq!(all["patterns"]["cycles"], "observed");

    // Output's high band gets I_4 = (8 * 8)^2 = 4096, high mean (16 + 4096) / 2 = 2056, so only
    // output cycle-vs-high turns negative (about (-2.67, -0.66)); the other three stay above 0.
    let one = run(8.0);
    near(&one, "output_cycle_vs_low", low);
    assert!(ci(&one, "output_cycle_vs_high").0 <= 0.0);
    assert!(ci(&one, "output_cycle_vs_low").0 > 0.0);
    assert!(ci(&one, "employment_cycle_vs_low").0 > 0.0);
    assert!(ci(&one, "employment_cycle_vs_high").0 > 0.0);
    assert_eq!(one["patterns"]["cycles"], "not observed");
}

#[test]
fn pattern_report_means_equal_the_means_of_the_per_seed_measures() {
    let amps = [4.0_f64, 5.0, 6.0];
    let seeds: Vec<Vec<Value>> = amps
        .iter()
        .enumerate()
        .map(|(i, &a)| {
            let s = i as i64 + 1;
            let prices = vec![vec![100 + 3 * s, 100], vec![100, 100 + s]];
            lab_seed(s as u64, &prices, [1.0, a, 1.0, 1.0], [2.0, a, 1.0, 1.0], s)
        })
        .collect();
    let report = lab_report(&seeds);
    let rows: Vec<Value> = seeds.iter().flatten().cloned().collect();
    let per_seed: Vec<_> = (1..=3)
        .map(|seed| seed_measures(&rows, seed, &lab_roles()).expect("measures"))
        .collect();
    type Pick = fn(&econlab_experiment::SeedMeasures) -> Option<f64>;
    let picks: [(&str, Pick); 17] = [
        ("price_cv", |m| m.price_cv),
        ("price_change_share", |m| m.price_change_share),
        ("wealth_gini", |m| m.wealth_gini),
        ("income_gini", |m| m.income_gini),
        ("gini_gap", |m| m.gini_gap),
        ("gini_ratio", |m| m.gini_ratio),
        ("size_share_below_mean", |m| m.size_share_below_mean),
        ("size_gini", |m| m.size_gini),
        ("size_top_share", |m| m.size_top_share),
        ("output_cycle_vs_low", |m| m.output_bands.map(|b| b[0])),
        ("output_cycle_vs_high", |m| m.output_bands.map(|b| b[1])),
        ("employment_cycle_vs_low", |m| {
            m.employment_bands.map(|b| b[0])
        }),
        ("employment_cycle_vs_high", |m| {
            m.employment_bands.map(|b| b[1])
        }),
        ("output_bk_sd", |m| m.output_bk_sd),
        ("output_bk_lag1", |m| m.output_bk_lag1),
        ("employment_bk_sd", |m| m.employment_bk_sd),
        ("employment_bk_lag1", |m| m.employment_bk_lag1),
    ];
    for (name, pick) in picks {
        let values: Vec<f64> = per_seed.iter().map(|m| pick(m).expect(name)).collect();
        let want = values.iter().sum::<f64>() / 3.0;
        let entry = &report["measures"][name];
        assert_eq!(entry["n"], 3, "{name}");
        let got = entry["mean"].as_f64().unwrap();
        assert!((got - want).abs() < 1e-9, "{name}: got {got}, want {want}");
    }
}

fn err_naming(extra: Value, metric: &str) {
    let mut rows = rows();
    rows.push(extra);
    let err = seed_measures(&rows, 1, &roles()).expect_err("malformed row");
    assert!(err.contains(metric), "{err}");
}

#[test]
fn seed_measures_refuse_a_role_row_without_a_numeric_tick() {
    let no_tick = json!({"scenario": "base", "seed": 1, "metric": "size", "value": [1, 2]});
    err_naming(no_tick, "size");
    let text_tick =
        json!({"scenario": "base", "seed": 1, "tick": "x", "metric": "out", "value": 4});
    err_naming(text_tick, "out");
    // A row of a metric that plays no role is not examined.
    let mut with_other = rows();
    with_other.push(json!({"scenario": "base", "seed": 1, "metric": "other", "value": 1}));
    assert!(seed_measures(&with_other, 1, &roles()).is_ok());
}

#[test]
fn seed_measures_refuse_a_scalar_row_whose_value_is_not_a_number() {
    err_naming(row(1, 25, "out", json!("x"), None), "out");
    err_naming(row(1, 25, "emp", json!([1, 2]), None), "emp");
}

#[test]
fn seed_measures_refuse_a_price_row_whose_ids_and_values_differ_in_length() {
    err_naming(
        row(1, 25, "price", json!([100, 100, 100]), Some(json!([1, 2]))),
        "price",
    );
}

#[test]
fn seed_measures_refuse_a_wealth_row_without_income_at_its_tick_and_the_reverse() {
    // rows() holds wealth and income at ticks 30 and 60 only.
    err_naming(
        row(1, 45, "wealth", json!([1, 3]), Some(json!([1, 2]))),
        "wealth",
    );
    err_naming(row(1, 46, "inc", json!([2, 2]), Some(json!([1, 2]))), "inc");
}
