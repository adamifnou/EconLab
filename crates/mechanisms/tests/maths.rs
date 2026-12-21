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

/// z^(num/den) with 62 fraction bits agrees with the floating-point power (test oracle only)
/// within 2^-34 relative, for z from 1 to 2^20 goods.
#[test]
fn pow_ratio_q62_matches_floating_point_power() {
    let (lo, hi) = (1i128 << 32, 1i128 << 52);
    let mut zs = vec![lo, hi, lo + 1, hi - 1, (1 << 32) + 0x5555_5555, (3 << 40) + 12_345_677];
    zs.extend((0..=20).map(|p| 1i128 << (32 + p)));
    zs.extend((0..300).map(|i| {
        let z = (2f64.powf(32.0 + 20.0 * f64::from(i) / 299.0)) as i128;
        (z | 1).clamp(lo, hi)
    }));
    for (num, den) in [(9, 10), (1, 2), (1, 3), (1, 1)] {
        for &z in &zs {
            let r = maths::pow_ratio_q62(z, num, den).unwrap();
            let got = r as f64 / 2f64.powi(62);
            let want = (z as f64 / 2f64.powi(32)).powf(num as f64 / den as f64);
            let rel = ((got - want) / want).abs();
            assert!(rel <= 2f64.powi(-34), "z_q32={z} {num}/{den}: got {got}, want {want}, rel {rel}");
        }
    }
}
