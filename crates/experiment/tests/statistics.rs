use econlab_experiment::gini;

#[test]
fn gini_of_one_holder_among_four_is_three_quarters_and_invalid_input_is_none() {
    let g = gini(&[0, 0, 0, 10]).expect("valid input");
    assert!((g - 0.75).abs() < 1e-12, "got {g}");
    assert_eq!(gini(&[1, -1, 10]), None);
    assert_eq!(gini(&[]), None);
    assert_eq!(gini(&[0, 0, 0]), None);
}
