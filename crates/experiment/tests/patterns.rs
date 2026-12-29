//! Pure pattern measures (SRS 16.4, 17.3); worked examples in docs/patterns/pre-registration.md.

use econlab_experiment::price_dispersion;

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
