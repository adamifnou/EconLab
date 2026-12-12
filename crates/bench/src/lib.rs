//! Benchmark scaffolding for EconLab.

/// Nearest-rank percentile of whole microseconds: the element at 1-based rank
/// `ceil(p * n / 100)`, clamped to `1..=n`. An empty slice gives 0.
pub fn percentile(xs: &[u64], p: u64) -> u64 {
    let n = xs.len() as u64;
    if n == 0 {
        return 0;
    }
    let mut sorted = xs.to_vec();
    sorted.sort_unstable();
    let rank = p.checked_mul(n).map_or(n, |v| v.div_ceil(100)).clamp(1, n);
    sorted[(rank - 1) as usize]
}

/// Nearest-rank median: the 50th percentile (lower middle for even lengths).
pub fn median(xs: &[u64]) -> u64 {
    percentile(xs, 50)
}
