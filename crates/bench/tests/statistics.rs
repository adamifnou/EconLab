//! Nearest-rank statistics on whole microseconds.
//!
//! Conventions: `percentile(xs, p)` sorts a copy, then returns the element at
//! rank `ceil(p * n / 100)` (1-based), with rank clamped to at least 1. So
//! p = 0 is the smallest element and p = 100 the largest. An empty slice gives 0.
//! `median(xs)` is the nearest-rank 50th percentile, so an even-length slice
//! gives the lower middle element, not the average of the two middles.

use econlab_bench::{median, percentile};

#[test]
fn nearest_rank_median_and_percentiles() {
    // Empty gives 0.
    assert_eq!(median(&[]), 0);
    assert_eq!(percentile(&[], 95), 0);

    // One element: every percentile is that element.
    for p in [0, 50, 95, 100] {
        assert_eq!(percentile(&[7], p), 7);
    }
    assert_eq!(median(&[7]), 7);

    // Unsorted, odd length (sorted: 10 20 30 40 50).
    let odd = [50, 10, 40, 20, 30];
    assert_eq!(percentile(&odd, 0), 10);
    assert_eq!(percentile(&odd, 50), 30); // rank ceil(2.5) = 3
    assert_eq!(percentile(&odd, 95), 50); // rank ceil(4.75) = 5
    assert_eq!(percentile(&odd, 100), 50);
    assert_eq!(median(&odd), 30);

    // Unsorted, even length (sorted: 10 20 30 40): lower middle.
    let even = [40, 10, 30, 20];
    assert_eq!(median(&even), 20);
    assert_eq!(percentile(&even, 95), 40); // rank ceil(3.8) = 4

    // Descending 100..=1: value equals its rank.
    let desc: Vec<u64> = (1..=100).rev().collect();
    assert_eq!(percentile(&desc, 0), 1);
    assert_eq!(percentile(&desc, 50), 50);
    assert_eq!(percentile(&desc, 95), 95);
    assert_eq!(percentile(&desc, 100), 100);
    assert_eq!(median(&desc), 50);
}
