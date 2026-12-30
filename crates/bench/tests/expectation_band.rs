//! `expectation_in_band`: the median positive expectation lies within half to twice the median
//! price of the bakeries that sold. Medians use the crate's convention: the lower middle for
//! an even count.

use econlab_bench::expectation_in_band;

#[test]
fn the_median_expectation_must_be_within_half_to_twice_the_market_median_inclusive() {
    // Inside, and both edges inclusive.
    assert!(expectation_in_band(&[100], &[100]));
    assert!(expectation_in_band(&[50], &[100]));
    assert!(expectation_in_band(&[200], &[100]));
    // Just outside on each side.
    assert!(!expectation_in_band(&[49], &[100]));
    assert!(!expectation_in_band(&[201], &[100]));
    // Zeros are ignored: the positives are [100]; counting them the median would be 0.
    assert!(expectation_in_band(&[0, 0, 0, 100], &[100]));
    // Lower middle: the expectation median of [40, 90] is 40, and 2 * 40 < 100.
    assert!(!expectation_in_band(&[40, 90], &[100]));
    // Lower middle: the market median of [150, 300] is 150, so 100 is inside (200 >= 150).
    assert!(expectation_in_band(&[100], &[300, 150]));
    // No positive expectation, or no seller.
    assert!(!expectation_in_band(&[], &[100]));
    assert!(!expectation_in_band(&[0, 0], &[100]));
    assert!(!expectation_in_band(&[100], &[]));
}
