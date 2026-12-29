//! Pure pattern measures (SRS 16.4, 17.3); definitions in docs/patterns/pre-registration.md.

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
