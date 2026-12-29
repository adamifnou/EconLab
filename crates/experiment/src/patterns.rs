//! Pure pattern measures (SRS 16.4, 17.3); definitions in docs/patterns/pre-registration.md.

/// Population standard deviation over the mean of `prices`; `None` when there are
/// no prices or the mean is zero.
pub fn price_dispersion(prices: &[i64]) -> Option<f64> {
    let n = prices.len() as f64;
    let mean = prices.iter().map(|&p| p as f64).sum::<f64>() / n;
    if prices.is_empty() || mean == 0.0 {
        return None;
    }
    let variance = prices.iter().map(|&p| (p as f64 - mean).powi(2)).sum::<f64>() / n;
    Some(variance.sqrt() / mean)
}
