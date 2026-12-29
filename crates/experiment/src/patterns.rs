//! Pattern measures (SRS 16.4, 17.3); definitions in docs/patterns/pre-registration.md.

use std::collections::BTreeMap;

use serde::Deserialize;
use serde_json::Value;

use crate::statistics::{Summary, gini};

/// Population standard deviation over the mean of `prices`; `None` when there are
/// no prices or the mean is zero.
pub fn price_dispersion(prices: &[i64]) -> Option<f64> {
    let xs: Vec<f64> = prices.iter().map(|&p| p as f64).collect();
    let mean = xs.iter().sum::<f64>() / xs.len() as f64;
    (mean != 0.0).then(|| population_sd(&xs).map(|sd| sd / mean))?
}

/// Standard deviation of `xs` dividing by N; `None` when empty.
pub fn population_sd(xs: &[f64]) -> Option<f64> {
    let n = xs.len() as f64;
    let mean = xs.iter().sum::<f64>() / n;
    (!xs.is_empty()).then(|| (xs.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / n).sqrt())
}

/// Lag-1 autocorrelation: lagged deviation cross product over the sum of squared
/// deviations; `None` for fewer than two values or no variance.
pub fn lag1_autocorrelation(xs: &[f64]) -> Option<f64> {
    let mean = xs.iter().sum::<f64>() / xs.len() as f64;
    let denominator: f64 = xs.iter().map(|x| (x - mean).powi(2)).sum();
    let numerator: f64 = xs.windows(2).map(|w| (w[0] - mean) * (w[1] - mean)).sum();
    (xs.len() >= 2 && denominator != 0.0).then(|| numerator / denominator)
}

/// Share of consecutive price pairs that differ, pooled over all `paths`; `None`
/// when no path has two prices.
pub fn change_share(paths: &[Vec<i64>]) -> Option<f64> {
    let (changes, total) = paths
        .iter()
        .flat_map(|p| p.windows(2))
        .fold((0u64, 0u64), |(c, t), w| {
            (c + u64::from(w[0] != w[1]), t + 1)
        });
    (total > 0).then(|| changes as f64 / total as f64)
}

/// `[ln(cycle/low), ln(cycle/high)]` of mean periodogram power in the cycle band
/// (`short <= period <= long`), the low band (`period > long`) and the high band
/// (`period < short`); `None` when a band is empty or has zero mean power.
// shortcut: plain O(N^2) DFT, fine for N in the hundreds; upgrade to an FFT for long series.
pub fn band_log_ratios(series: &[f64], short: f64, long: f64) -> Option<[f64; 2]> {
    let n = series.len();
    let mean = series.iter().sum::<f64>() / n as f64;
    let (mut low, mut cycle, mut high) = ([0.0; 2], [0.0; 2], [0.0; 2]); // [sum, count]
    for j in 1..=n / 2 {
        let (re, im) = series
            .iter()
            .enumerate()
            .fold((0.0, 0.0), |(re, im), (t, x)| {
                let a = -2.0 * std::f64::consts::PI * (j * t) as f64 / n as f64;
                (re + (x - mean) * a.cos(), im + (x - mean) * a.sin())
            });
        let period = n as f64 / j as f64;
        let band = if period > long {
            &mut low
        } else if period < short {
            &mut high
        } else {
            &mut cycle
        };
        band[0] += re * re + im * im;
        band[1] += 1.0;
    }
    let mean_power = |b: [f64; 2]| (b[1] > 0.0 && b[0] != 0.0).then(|| b[0] / b[1]);
    let cycle = mean_power(cycle)?;
    Some([
        (cycle / mean_power(low)?).ln(),
        (cycle / mean_power(high)?).ln(),
    ])
}

/// Baxter-King band-pass filter keeping periods `short..=long`, with `k` lags
/// each side; the result drops `k` points at each end (empty when `len <= 2k`).
pub fn baxter_king(series: &[f64], short: f64, long: f64, k: usize) -> Vec<f64> {
    use std::f64::consts::PI;
    let (a, b) = (2.0 * PI / long, 2.0 * PI / short);
    let mut w: Vec<f64> = (0..=k)
        .map(|j| {
            if j == 0 {
                (b - a) / PI
            } else {
                let j = j as f64;
                ((j * b).sin() - (j * a).sin()) / (PI * j)
            }
        })
        .collect();
    // Shift every weight so the 2k+1 weights sum to zero.
    let theta = -(w[0] + 2.0 * w[1..].iter().sum::<f64>()) / (2 * k + 1) as f64;
    w.iter_mut().for_each(|v| *v += theta);
    series
        .windows(2 * k + 1)
        .map(|win| {
            win.iter()
                .enumerate()
                .map(|(i, x)| w[i.abs_diff(k)] * x)
                .sum()
        })
        .collect()
}

/// Share of values strictly below the mean; `None` when empty.
pub fn share_below_mean(xs: &[i64]) -> Option<f64> {
    let n = xs.len() as i128;
    let sum: i128 = xs.iter().map(|&v| i128::from(v)).sum();
    // v < sum / n, compared as v * n < sum so no float error enters.
    let below = xs.iter().filter(|&&v| i128::from(v) * n < sum).count();
    (n > 0).then(|| below as f64 / n as f64)
}

/// Share of the total held by the largest `ceil(n * fraction)` values (at least one);
/// `None` when empty or the total is zero.
pub fn top_share(xs: &[i64], fraction: f64) -> Option<f64> {
    let total: i128 = xs.iter().map(|&v| i128::from(v)).sum();
    if total == 0 {
        return None;
    }
    let count = ((xs.len() as f64 * fraction).ceil() as usize).clamp(1, xs.len());
    let mut sorted = xs.to_vec();
    sorted.sort_unstable_by(|a, b| b.cmp(a));
    let top: i128 = sorted[..count].iter().map(|&v| i128::from(v)).sum();
    Some(top as f64 / total as f64)
}

/// Which metric name plays which role in a run's rows, and the pattern parameters.
#[derive(Debug, Clone, Deserialize)]
pub struct PatternRoles {
    /// Rows at or before this tick are burn-in and ignored.
    pub after_tick: u64,
    pub prices: String,
    pub output: String,
    pub employment: String,
    pub wealth: String,
    pub income: String,
    pub sizes: String,
    pub short: f64,
    pub long: f64,
    pub k: usize,
    pub top: f64,
}

/// One seed's pattern measures; a field is `None` when its measure is undefined.
#[derive(Debug, Clone, PartialEq)]
pub struct SeedMeasures {
    pub price_cv: Option<f64>,
    pub price_change_share: Option<f64>,
    pub wealth_gini: Option<f64>,
    pub income_gini: Option<f64>,
    pub gini_gap: Option<f64>,
    pub gini_ratio: Option<f64>,
    pub size_share_below_mean: Option<f64>,
    pub size_gini: Option<f64>,
    pub size_top_share: Option<f64>,
    pub output_bands: Option<[f64; 2]>,
    pub employment_bands: Option<[f64; 2]>,
    pub output_bk_sd: Option<f64>,
    pub output_bk_lag1: Option<f64>,
    pub employment_bk_sd: Option<f64>,
    pub employment_bk_lag1: Option<f64>,
}

fn tick(row: &Value) -> u64 {
    row["tick"].as_u64().unwrap_or(0)
}

fn ints(v: &Value) -> Vec<i64> {
    v.as_array()
        .map_or_else(Vec::new, |a| a.iter().filter_map(Value::as_i64).collect())
}

/// Mean of the defined values; `None` when there are none.
fn mean_of(values: impl IntoIterator<Item = Option<f64>>) -> Option<f64> {
    let v: Vec<f64> = values.into_iter().flatten().collect();
    (!v.is_empty()).then(|| v.iter().sum::<f64>() / v.len() as f64)
}

/// A scalar metric's values in tick order, with the filter and bands applied.
fn series_measures(
    values: &[f64],
    r: &PatternRoles,
) -> (Option<[f64; 2]>, Option<f64>, Option<f64>) {
    let filtered = baxter_king(values, r.short, r.long, r.k);
    (
        band_log_ratios(values, r.short, r.long),
        population_sd(&filtered),
        lag1_autocorrelation(&filtered),
    )
}

/// Measures for one seed from run rows (`seed`, `tick`, `metric`, `value`, optional `ids`),
/// using only rows after the burn-in. `Err` names every role whose metric has no such rows.
pub fn seed_measures(rows: &[Value], seed: u64, r: &PatternRoles) -> Result<SeedMeasures, String> {
    let own: Vec<&Value> = rows
        .iter()
        .filter(|row| row["seed"].as_u64() == Some(seed))
        .collect();
    measures(&own, r)
}

/// `seed_measures` for rows already known to belong to one seed.
fn measures(rows: &[&Value], r: &PatternRoles) -> Result<SeedMeasures, String> {
    let roles = [
        &r.prices,
        &r.output,
        &r.employment,
        &r.wealth,
        &r.income,
        &r.sizes,
    ];
    // Rows of metrics with no role are not examined.
    let role_rows = rows
        .iter()
        .copied()
        .filter(|row| roles.iter().any(|name| row["metric"] == name.as_str()));
    let mut mine: Vec<&Value> = vec![];
    for row in role_rows {
        let t = row["tick"]
            .as_u64()
            .ok_or_else(|| format!("{} row has no numeric tick: {row}", row["metric"]))?;
        if t > r.after_tick {
            mine.push(row);
        }
    }
    mine.sort_by_key(|row| tick(row));
    let of = |name: &str| -> Vec<&Value> {
        mine.iter()
            .copied()
            .filter(|row| row["metric"] == name)
            .collect()
    };
    let (prices, output, employment) = (of(&r.prices), of(&r.output), of(&r.employment));
    let (wealth, income, sizes) = (of(&r.wealth), of(&r.income), of(&r.sizes));
    let missing: Vec<&str> = [
        (&prices, &r.prices),
        (&output, &r.output),
        (&employment, &r.employment),
        (&wealth, &r.wealth),
        (&income, &r.income),
        (&sizes, &r.sizes),
    ]
    .into_iter()
    .filter(|(found, _)| found.is_empty())
    .map(|(_, name)| name.as_str())
    .collect();
    if !missing.is_empty() {
        return Err(format!(
            "no rows after tick {} for metrics {missing:?}",
            r.after_tick
        ));
    }

    for (rows, name) in [(&output, &r.output), (&employment, &r.employment)] {
        if rows.iter().any(|row| row["value"].as_f64().is_none()) {
            return Err(format!("{name} has a row whose value is not a number"));
        }
    }
    if prices
        .iter()
        .any(|row| ints(&row["ids"]).len() != ints(&row["value"]).len())
    {
        return Err(format!(
            "{} has a row whose ids and values differ in length",
            r.prices
        ));
    }
    // The gap needs wealth and income of the same year.
    for (rows, other, name, other_name) in [
        (&wealth, &income, &r.wealth, &r.income),
        (&income, &wealth, &r.income, &r.wealth),
    ] {
        if rows
            .iter()
            .any(|a| other.iter().all(|b| tick(b) != tick(a)))
        {
            return Err(format!(
                "{name} has a row at a tick with no {other_name} row"
            ));
        }
    }

    let mut paths: BTreeMap<i64, Vec<i64>> = BTreeMap::new();
    for row in &prices {
        for (id, price) in ints(&row["ids"]).into_iter().zip(ints(&row["value"])) {
            paths.entry(id).or_default().push(price);
        }
    }
    let paths: Vec<Vec<i64>> = paths.into_values().collect();

    let gini_at = |row: &Value| gini(&ints(&row["value"]));
    let wealth_gini = mean_of(wealth.iter().map(|row| gini_at(row)));
    let income_gini = mean_of(income.iter().map(|row| gini_at(row)));
    // The gap pairs wealth and income of the same year (same tick).
    let gini_gap = mean_of(wealth.iter().map(|w| {
        let i = income.iter().find(|i| tick(i) == tick(w))?;
        Some(gini_at(w)? - gini_at(i)?)
    }));
    let gini_ratio = wealth_gini
        .zip(income_gini)
        .and_then(|(w, i)| (i != 0.0).then(|| w / i));

    let scalars = |rows: &[&Value]| -> Vec<f64> {
        rows.iter()
            .filter_map(|row| row["value"].as_f64())
            .collect()
    };
    let (output_bands, output_bk_sd, output_bk_lag1) = series_measures(&scalars(&output), r);
    let (employment_bands, employment_bk_sd, employment_bk_lag1) =
        series_measures(&scalars(&employment), r);

    Ok(SeedMeasures {
        price_cv: mean_of(
            prices
                .iter()
                .map(|row| price_dispersion(&ints(&row["value"]))),
        ),
        price_change_share: change_share(&paths),
        wealth_gini,
        income_gini,
        gini_gap,
        gini_ratio,
        size_share_below_mean: mean_of(
            sizes
                .iter()
                .map(|row| share_below_mean(&ints(&row["value"]))),
        ),
        size_gini: mean_of(sizes.iter().map(|row| gini_at(row))),
        size_top_share: mean_of(
            sizes
                .iter()
                .map(|row| top_share(&ints(&row["value"]), r.top)),
        ),
        output_bands,
        employment_bands,
        output_bk_sd,
        output_bk_lag1,
        employment_bk_sd,
        employment_bk_lag1,
    })
}

/// Per-seed measures summarised over the seeds listed in `output.metadata.seeds`, with a
/// verdict per pattern (pre-registration criteria). `Err` when a listed seed has no usable rows.
pub fn pattern_report(output: &Value, roles: &PatternRoles) -> Result<Value, String> {
    let seeds: Vec<u64> = output["metadata"]["seeds"]
        .as_array()
        .ok_or("output has no metadata.seeds")?
        .iter()
        .filter_map(Value::as_u64)
        .collect();
    let mut by_seed: BTreeMap<u64, Vec<&Value>> = BTreeMap::new();
    for row in output["rows"].as_array().map_or(&[][..], Vec::as_slice) {
        if let Some(seed) = row["seed"].as_u64() {
            by_seed.entry(seed).or_default().push(row);
        }
    }
    let per_seed = seeds
        .iter()
        .map(|seed| {
            let rows = by_seed.get(seed).map_or(&[][..], Vec::as_slice);
            measures(rows, roles).map_err(|e| format!("seed {seed}: {e}"))
        })
        .collect::<Result<Vec<_>, _>>()?;

    type Pick = fn(&SeedMeasures) -> Option<f64>;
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
    let mut measures = serde_json::Map::new();
    let mut ci: BTreeMap<&str, Option<(f64, f64)>> = BTreeMap::new();
    let mut means: BTreeMap<&str, f64> = BTreeMap::new();
    for (name, pick) in picks {
        let values: Vec<f64> = per_seed.iter().filter_map(pick).collect();
        let summary = Summary::of(&values);
        ci.insert(name, summary.as_ref().and_then(|s| s.ci95));
        if let Some(s) = &summary {
            means.insert(name, s.mean);
        }
        measures.insert(
            name.into(),
            serde_json::json!({
                "n": values.len(),
                "mean": summary.as_ref().map(|s| s.mean),
                "ci95": summary.as_ref().and_then(|s| s.ci95).map(|(lo, hi)| [lo, hi]),
            }),
        );
    }

    // Observed / not observed from the interval, or not measurable without one.
    let verdict = |names: &[&str], observed: fn((f64, f64)) -> bool| {
        let intervals: Option<Vec<(f64, f64)>> = names.iter().map(|n| ci[n]).collect();
        match intervals {
            None => "not measurable",
            Some(v) if v.iter().all(|&i| observed(i)) => "observed",
            Some(_) => "not observed",
        }
    };
    let patterns = serde_json::json!({
        "prices_dispersion": verdict(&["price_cv"], |(lo, _)| lo > 0.01),
        "prices_steps": verdict(&["price_change_share"], |(lo, hi)| lo > 0.0 && hi < 0.5),
        "cycles": verdict(
            &[
                "output_cycle_vs_low",
                "output_cycle_vs_high",
                "employment_cycle_vs_low",
                "employment_cycle_vs_high",
            ],
            |(lo, _)| lo > 0.0,
        ),
        "inequality": verdict(&["gini_gap"], |(lo, _)| lo > 0.0),
        "firm_sizes": verdict(&["size_share_below_mean"], |(lo, _)| lo > 0.5),
    });
    Ok(serde_json::json!({
        "seeds": seeds.len(),
        "measures": measures,
        "patterns": patterns,
        "spell_length": means.get("price_change_share").map(|s| 1.0 / s),
    }))
}
