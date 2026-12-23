//! Wear is fast: at 10^7 units of capital and wear 50, one business wear step takes at most
//! a hundredth of the time of the per-unit loop (`maths::worn_each`).

#[test]
fn a_business_wear_step_over_ten_million_units_is_at_least_100_times_faster_than_the_unit_loop() {
    let (loop_micros, step_micros) = econlab_bench::wear_speedup();
    assert!(
        loop_micros >= 100 * step_micros,
        "unit loop {loop_micros} us, business wear step {step_micros} us"
    );
}
