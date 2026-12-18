//! Runs a manifest over many seeds and scenarios and summarises the results.

/// Gini coefficient via the sorted-rank form, with exact i128 sums.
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
    let weighted: i128 = sorted.iter().zip(1..).map(|(&v, i)| i128::from(v) * i).sum();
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
        let nearest_rank = |p: usize| sorted[(p * n).div_ceil(100).clamp(1, n) - 1];
        let total: i128 = sorted.iter().map(|&v| i128::from(v)).sum();
        let mean = total as f64 / n as f64;
        let var = sorted.iter().map(|&v| (v as f64 - mean).powi(2)).sum::<f64>() / n as f64;
        Some(Distribution {
            min: sorted[0],
            p10: nearest_rank(10),
            p25: nearest_rank(25),
            median: nearest_rank(50),
            p75: nearest_rank(75),
            p90: nearest_rank(90),
            max: sorted[n - 1],
            mean,
            sd: var.sqrt(),
            gini: gini(values),
        })
    }
}
