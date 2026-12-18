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
