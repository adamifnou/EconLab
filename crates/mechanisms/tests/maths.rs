//! `maths`: whole-number maths for the docked model (fixed-point powers, steps, draws).

use econlab_mechanisms::maths;

/// 2^(2^-k) with 62 fraction bits, rebuilt by repeated integer square roots: T_0 = 2^63,
/// T_k = isqrt(T_{k-1} << 62).
#[test]
fn exp2_table_is_the_integer_square_root_chain() {
    let mut expected = [0i128; 41];
    expected[0] = 1 << 63;
    for k in 1..41 {
        expected[k] = (expected[k - 1] << 62).isqrt();
    }
    assert_eq!(maths::EXP2_TABLE, expected);
}
