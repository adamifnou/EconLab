/// Nearest-rank percentile `p` (1..=100) of a non-empty ascending slice.
fn nearest_rank<T: Copy>(sorted: &[T], p: usize) -> T {
    let n = sorted.len();
    sorted[(p * n).div_ceil(100).clamp(1, n) - 1]
}

/// Gini coefficient via the sorted-rank form, with exact i128 sums.
/// This is the uncorrected form, bounded above by (n-1)/n, so populations of different size
/// compare imperfectly.
/// None for empty input, any negative value, or a zero total.
pub fn gini(values: &[i64]) -> Option<f64> {
    if values.is_empty() || values.iter().any(|&v| v < 0) {
        return None;
    }
    let mut sorted = values.to_vec();
    sorted.sort_unstable();
    let n = sorted.len() as i128;
    let total: i128 = sorted.iter().map(|&v| i128::from(v)).sum();
    if total == 0 {
        return None;
    }
    let weighted: i128 = sorted
        .iter()
        .zip(1..)
        .map(|(&v, i)| i128::from(v) * i)
        .sum();
    Some((2 * weighted - (n + 1) * total) as f64 / (n * total) as f64)
}

/// Summary of one integer sample: nearest-rank percentiles, moments and Gini.
#[derive(Debug, Clone, PartialEq)]
pub struct Distribution {
    pub min: i64,
    pub p10: i64,
    pub p25: i64,
    pub median: i64,
    pub p75: i64,
    pub p90: i64,
    pub max: i64,
    pub mean: f64,
    /// Population standard deviation.
    pub sd: f64,
    pub gini: Option<f64>,
}

impl Distribution {
    /// None for an empty sample.
    pub fn of(values: &[i64]) -> Option<Distribution> {
        if values.is_empty() {
            return None;
        }
        let mut sorted = values.to_vec();
        sorted.sort_unstable();
        let n = sorted.len();
        let total: i128 = sorted.iter().map(|&v| i128::from(v)).sum();
        let mean = total as f64 / n as f64;
        let var = sorted
            .iter()
            .map(|&v| (v as f64 - mean).powi(2))
            .sum::<f64>()
            / n as f64;
        Some(Distribution {
            min: sorted[0],
            p10: nearest_rank(&sorted, 10),
            p25: nearest_rank(&sorted, 25),
            median: nearest_rank(&sorted, 50),
            p75: nearest_rank(&sorted, 75),
            p90: nearest_rank(&sorted, 90),
            max: sorted[n - 1],
            mean,
            sd: var.sqrt(),
            gini: gini(values),
        })
    }
}

/// Two-sided 95% Student t quantiles (0.975) for df 1..=30.
const T975: [f64; 30] = [
    12.7062, 4.3027, 3.1824, 2.7764, 2.5706, 2.4469, 2.3646, 2.3060, 2.2622, 2.2281, 2.2010,
    2.1788, 2.1604, 2.1448, 2.1314, 2.1199, 2.1098, 2.1009, 2.0930, 2.0860, 2.0796, 2.0739, 2.0687,
    2.0639, 2.0595, 2.0555, 2.0518, 2.0484, 2.0452, 2.0423,
];

/// t(0.975, df): table for df <= 30, else the Cornish-Fisher expansion about z = 1.96
/// (error below 1e-4 for df > 30).
fn t975(df: usize) -> f64 {
    if df <= 30 {
        return T975[df - 1];
    }
    let (z, d) = (1.959_964_f64, df as f64);
    z + (z.powi(3) + z) / (4.0 * d)
        + (5.0 * z.powi(5) + 16.0 * z.powi(3) + 3.0 * z) / (96.0 * d * d)
}

/// Summary of a float sample (derived statistics only, ADR 0013).
#[derive(Debug, Clone, PartialEq)]
pub struct Summary {
    pub mean: f64,
    pub median: f64,
    /// Sample standard deviation (n - 1); 0 for a single value.
    pub sd: f64,
    pub p10: f64,
    pub p25: f64,
    pub p75: f64,
    pub p90: f64,
    /// Mean +/- t(0.975, n-1) * sd / sqrt(n); None when n < 2.
    pub ci95: Option<(f64, f64)>,
}

impl Summary {
    /// None for an empty sample.
    pub fn of(values: &[f64]) -> Option<Summary> {
        if values.is_empty() {
            return None;
        }
        let mut sorted = values.to_vec();
        sorted.sort_unstable_by(f64::total_cmp);
        let n = sorted.len();
        let mean = sorted.iter().sum::<f64>() / n as f64;
        let sd = if n < 2 {
            0.0
        } else {
            (sorted.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / (n - 1) as f64).sqrt()
        };
        let ci95 = (n >= 2).then(|| {
            let half = t975(n - 1) * sd / (n as f64).sqrt();
            (mean - half, mean + half)
        });
        Some(Summary {
            mean,
            median: nearest_rank(&sorted, 50),
            sd,
            p10: nearest_rank(&sorted, 10),
            p25: nearest_rank(&sorted, 25),
            p75: nearest_rank(&sorted, 75),
            p90: nearest_rank(&sorted, 90),
            ci95,
        })
    }
}

/// Summary of `scenario[i] - baseline[i]`; None on length mismatch or empty input.
pub fn paired_differences(scenario: &[f64], baseline: &[f64]) -> Option<Summary> {
    if scenario.len() != baseline.len() {
        return None;
    }
    let diffs: Vec<f64> = scenario.iter().zip(baseline).map(|(s, b)| s - b).collect();
    Summary::of(&diffs)
}
