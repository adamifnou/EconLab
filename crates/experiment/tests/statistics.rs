use econlab_experiment::{Distribution, Summary, gini, paired_differences};

#[test]
fn gini_of_one_holder_among_four_is_three_quarters_and_invalid_input_is_none() {
    let g = gini(&[0, 0, 0, 10]).expect("valid input");
    assert!((g - 0.75).abs() < 1e-12, "got {g}");
    assert_eq!(gini(&[1, -1, 10]), None);
    assert_eq!(gini(&[]), None);
    assert_eq!(gini(&[0, 0, 0]), None);
}

#[test]
fn distribution_of_one_to_ten_uses_nearest_rank_and_handles_empty_and_negative() {
    let values: Vec<i64> = (1..=10).collect();
    let d = Distribution::of(&values).expect("non-empty");
    assert_eq!(
        (d.min, d.p10, d.p25, d.median, d.p75, d.p90, d.max),
        (1, 1, 3, 5, 8, 9, 10)
    );
    assert!((d.mean - 5.5).abs() < 1e-12, "mean {}", d.mean);
    assert!((d.sd - 8.25_f64.sqrt()).abs() < 1e-12, "sd {}", d.sd);
    let g = d.gini.expect("gini defined");
    assert!((g - 0.3).abs() < 1e-12, "gini {g}");
    assert_eq!(d.gini, gini(&values));

    assert!(Distribution::of(&[]).is_none());

    let n = Distribution::of(&[-5, 1, 2]).expect("non-empty");
    assert_eq!((n.min, n.median, n.max), (-5, 1, 2));
    assert_eq!(n.gini, None);
}

#[test]
fn summary_of_one_to_five_has_student_t_interval_and_degenerate_inputs() {
    let s = Summary::of(&[1.0, 2.0, 3.0, 4.0, 5.0]).expect("non-empty");
    assert_eq!((s.mean, s.median), (3.0, 3.0));
    assert_eq!((s.p10, s.p25, s.p75, s.p90), (1.0, 2.0, 4.0, 5.0));
    assert!((s.sd - 1.5811).abs() < 1e-4, "sd {}", s.sd);
    let (lo, hi) = s.ci95.expect("n >= 2");
    assert!((lo - 1.037).abs() < 1e-3, "lo {lo}");
    assert!((hi - 4.963).abs() < 1e-3, "hi {hi}");

    assert_eq!(Summary::of(&[7.0]).expect("one value").ci95, None);
    assert!(Summary::of(&[]).is_none());
}

#[test]
fn paired_differences_of_identical_runs_is_exactly_zero_and_length_mismatch_is_none() {
    let d = paired_differences(&[1.0, 5.0, 9.0], &[1.0, 5.0, 9.0]).expect("same length");
    assert_eq!(d.mean, 0.0);
    assert_eq!(d.sd, 0.0);
    assert_eq!(d.ci95, Some((0.0, 0.0)));

    assert!(paired_differences(&[1.0, 2.0], &[1.0]).is_none());
}

#[test]
fn summary_interval_for_forty_values_uses_the_student_t_for_39_degrees_of_freedom() {
    let values: Vec<f64> = (1..=40).map(f64::from).collect();
    let s = Summary::of(&values).expect("non-empty");
    let (lo, hi) = s.ci95.expect("n >= 2");
    let half = 2.0227 * s.sd / 40f64.sqrt();
    assert!((s.mean - lo - half).abs() < 1e-3, "lo {lo} half {half}");
    assert!((hi - s.mean - half).abs() < 1e-3, "hi {hi} half {half}");
}
