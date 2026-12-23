//! `maths`: whole-number maths for the docked model (fixed-point powers, steps, draws).

use econlab_kernel::Random;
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
/// within 2^-36 relative (the spec's bound, stricter than the ticket's 2^-34 oracle), for z from 1
/// to 2^20 goods.
#[test]
fn pow_ratio_q62_matches_floating_point_power() {
    let (lo, hi) = (1i128 << 32, 1i128 << 52);
    let mut zs = vec![
        lo,
        hi,
        lo + 1,
        hi - 1,
        (1 << 32) + 0x5555_5555,
        (3 << 40) + 12_345_677,
    ];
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
            assert!(
                rel <= 2f64.powi(-36),
                "z_q32={z} {num}/{den}: got {got}, want {want}, rel {rel}"
            );
        }
    }
}

/// `pow_ratio` is the q62 power scaled to 16 fraction bits in the caller's unit; bad input is an
/// error, never a panic or a wrapped value.
#[test]
fn pow_ratio_scales_to_the_unit_and_refuses_bad_input() {
    let one = 1i128 << 32;
    let goods = |n: i128| n << 32;

    // Exact cases.
    for (num, den) in [(9, 10), (1, 2), (1, 3), (1, 1)] {
        assert_eq!(maths::pow_ratio(one, num, den, 1000).unwrap(), 1000 << 16);
    }
    assert_eq!(
        maths::pow_ratio(goods(1 << 20), 1, 1, 1000).unwrap(),
        ((1i64 << 20) * 1000) << 16
    );
    for z in [goods(2), goods(7) + 12_345, goods(1000), goods(1 << 20)] {
        let q62 = maths::pow_ratio_q62(z, 9, 10).unwrap();
        let want = (q62 * 1000 * (1 << 16)) >> 62;
        assert_eq!(i128::from(maths::pow_ratio(z, 9, 10, 1000).unwrap()), want);
    }

    // Bad z.
    for z in [
        (1i128 << 32) - 1,
        (1 << 52) + 1,
        0,
        -1,
        -(1 << 40),
        i128::MAX,
    ] {
        assert!(maths::pow_ratio_q62(z, 1, 2).is_err(), "q62 z={z}");
        assert!(maths::pow_ratio(z, 1, 2, 1000).is_err(), "pow_ratio z={z}");
    }
    // Bad ratio.
    for (num, den) in [(0, 2), (-1, 2), (3, 2), (1, 0), (1, -2), (-1, -2), (0, 0)] {
        assert!(
            maths::pow_ratio_q62(goods(5), num, den).is_err(),
            "q62 {num}/{den}"
        );
        assert!(
            maths::pow_ratio(goods(5), num, den, 1000).is_err(),
            "pow_ratio {num}/{den}"
        );
    }
    // Largest ratio is still 1.
    assert_eq!(
        maths::pow_ratio_q62(one, i64::MAX, i64::MAX).unwrap(),
        1i128 << 62
    );
    assert!(maths::pow_ratio_q62(goods(5), i64::MAX, i64::MAX).is_ok());
    assert!(maths::pow_ratio(one, i64::MAX, i64::MAX, 1000).is_ok());
    // Bad unit.
    for unit in [0, -1, i64::MIN] {
        assert!(
            maths::pow_ratio(goods(5), 1, 2, unit).is_err(),
            "unit={unit}"
        );
    }
    // Result does not fit i64.
    assert!(maths::pow_ratio(goods(1 << 20), 1, 1, i64::MAX).is_err());
    assert!(maths::pow_ratio(one, 1, 1, i64::MAX).is_err());
}

/// `step` moves x up or down by floor(x * k / 10^6); the up and down moves are the same size.
#[test]
fn step_moves_by_a_floored_share_and_refuses_bad_input() {
    assert_eq!(
        maths::step(60_000_000_000, 19_000, true).unwrap(),
        61_140_000_000
    );
    assert_eq!(
        maths::step(60_000_000_000, 19_000, false).unwrap(),
        58_860_000_000
    );
    // A share that floors to zero leaves x unchanged both ways.
    assert_eq!(maths::step(999_999, 1, true).unwrap(), 999_999);
    assert_eq!(maths::step(999_999, 1, false).unwrap(), 999_999);
    assert_eq!(maths::step(1_000_000, 1, true).unwrap(), 1_000_001);
    assert_eq!(maths::step(1_000_000, 1_000_000, false).unwrap(), 0);

    // Symmetry.
    let xs = [
        0,
        1,
        999_999,
        1_000_000,
        60_000_000_000,
        i64::MAX / 2 - 1,
        i64::MAX / 2,
    ];
    for x in xs {
        for k in [0, 1, 19_000, 20_000, 999_999, 1_000_000] {
            let up = maths::step(x, k, true).unwrap();
            let down = maths::step(x, k, false).unwrap();
            assert_eq!(up - x, x - down, "x={x} k={k}");
        }
    }

    // Bad input is an error, never a panic.
    for up in [true, false] {
        assert!(maths::step(-1, 1000, up).is_err());
        assert!(maths::step(1000, -1, up).is_err());
        assert!(maths::step(1000, 1_000_001, up).is_err());
    }
    assert!(maths::step(i64::MAX, 1_000_000, true).is_err());
}

/// Interleaved draws: `draw_ppm` and `chance` consume the kernel stream exactly as
/// `between` does, are repeatable per seed and stream, and refuse bad bounds.
#[test]
fn draws_follow_the_kernel_stream_and_refuse_bad_bounds() {
    // (a) Same seed and stream repeat; another stream differs.
    let run = |stream: &str| {
        let mut random = Random::new(42, stream);
        (0..300)
            .map(|i| {
                if i % 2 == 0 {
                    maths::draw_ppm(&mut random, 20_000).unwrap()
                } else {
                    i64::from(maths::chance(&mut random, 1, 4).unwrap())
                }
            })
            .collect::<Vec<_>>()
    };
    assert_eq!(run("x"), run("x"));
    assert_ne!(run("x"), run("y"));

    // (b) Draw for draw equal to a twin calling `between`.
    for max_ppm in [19_000, 20_000] {
        let (mut random, mut twin) = (Random::new(7, "x"), Random::new(7, "x"));
        for _ in 0..300 {
            let drawn = maths::draw_ppm(&mut random, max_ppm).unwrap();
            assert!((0..=max_ppm).contains(&drawn));
            assert_eq!(drawn, twin.between(0, max_ppm).unwrap());
        }
    }
    for (num, den) in [(1, 4), (3, 4), (1, 10)] {
        let (mut random, mut twin) = (Random::new(7, "x"), Random::new(7, "x"));
        for _ in 0..300 {
            let hit = maths::chance(&mut random, num, den).unwrap();
            assert_eq!(hit, twin.between(0, den - 1).unwrap() < num);
        }
    }
    let mut random = Random::new(7, "x");
    for _ in 0..300 {
        assert!(!maths::chance(&mut random, 0, 5).unwrap());
        assert!(maths::chance(&mut random, 5, 5).unwrap());
    }

    // (c) Bad bounds are errors, never panics.
    assert!(maths::draw_ppm(&mut random, -1).is_err());
    assert!(maths::chance(&mut random, 1, 0).is_err());
    assert!(maths::chance(&mut random, 1, -3).is_err());
}

/// survival_q62(w, k) is q^k with 62 fraction bits, q = 1 - w/100_000: never rises with k, and
/// within 2*ceil(log2 n)*2^-62 (relative) of the exact value for k <= 7.
#[test]
fn survival_q62_never_rises_and_is_near_exact_for_small_k() {
    const WEARS: [i64; 5] = [1, 50, 999, 50_000, 99_999];
    for w in WEARS {
        assert_eq!(maths::survival_q62(w, 0), 1i128 << 62);

        let mut ks: Vec<u64> = (0..=5000).collect();
        for p in 0..=23u32 {
            let c = 1u64 << p;
            ks.extend(c.saturating_sub(3)..=c + 3);
        }
        ks.sort();
        ks.dedup();
        for pair in ks.windows(2).filter(|p| p[1] == p[0] + 1) {
            let (a, b) = (
                maths::survival_q62(w, pair[0]),
                maths::survival_q62(w, pair[1]),
            );
            assert!(
                b <= a,
                "wear {w}: q^{} = {b} > q^{} = {a}",
                pair[1],
                pair[0]
            );
        }

        for k in 0..=7u32 {
            let (num, den) = ((100_000 - w) as u128, 100_000u128);
            let (num, den) = (num.pow(k), den.pow(k));
            let (mut exact, mut rem) = (num / den, num % den);
            for _ in 0..62 {
                rem *= 2;
                exact *= 2;
                if rem >= den {
                    rem -= den;
                    exact += 1;
                }
            }
            let got = maths::survival_q62(w, k as u64) as u128;
            let n = u64::from(k.max(2));
            let ceil_log2 = u64::BITS - (n - 1).leading_zeros();
            assert!(
                got.abs_diff(exact) << 62 <= 2 * u128::from(ceil_log2) * exact,
                "wear {w}, k {k}: got {got}, exact {exact}"
            );
        }
    }
}

/// worn_skipping counts worn units out of n, each worn with chance wear/100_000: Binomial(n, p).
#[test]
fn worn_skipping_is_binomial_deterministic_and_in_range() {
    let (n, wear, seeds) = (1_000_000i64, 50i64, 10_000u64);
    let (mut sum, mut sum_sq) = (0i128, 0i128);
    for seed in 0..seeds {
        let got = maths::worn_skipping(&mut Random::new(seed, "wear"), n, wear).unwrap();
        assert!((0..=n).contains(&got), "seed {seed}: {got}");
        let again = maths::worn_skipping(&mut Random::new(seed, "wear"), n, wear).unwrap();
        assert_eq!(got, again, "seed {seed} is not repeatable");
        sum += i128::from(got);
        sum_sq += i128::from(got) * i128::from(got);
    }

    let count = seeds as f64;
    let mean = sum as f64 / count;
    let variance = (sum_sq - sum * sum / seeds as i128) as f64 / (count - 1.0);

    let (nf, p) = (n as f64, wear as f64 / 100_000.0);
    let pq = p * (1.0 - p);
    let (true_mean, true_var) = (nf * p, nf * pq);
    let mu4 = true_var * (1.0 + 3.0 * (nf - 2.0) * pq);
    let se_mean = (true_var / count).sqrt();
    let se_var = ((mu4 - true_var * true_var) / count).sqrt();
    assert!(
        (mean - true_mean).abs() <= 4.0 * se_mean,
        "mean {mean}, want {true_mean} +- {}",
        4.0 * se_mean
    );
    assert!(
        (variance - true_var).abs() <= 4.0 * se_var,
        "variance {variance}, want {true_var} +- {}",
        4.0 * se_var
    );

    assert_eq!(
        maths::worn_skipping(&mut Random::new(1, "wear"), 0, wear),
        Ok(0)
    );
}

/// worn_each is the per-unit loop; worn uses it up to WEAR_LOOP_MAX units and skipping above.
#[test]
fn worn_each_is_the_unit_loop_and_worn_switches_to_skipping_above_the_limit() {
    assert_eq!(maths::WEAR_LOOP_MAX, 10_000);

    for (seed, n, wear) in [
        (1, 0, 50),
        (2, 1, 50),
        (3, 500, 50),
        (4, 2_000, 30_000),
        (5, 10_000, 99_999),
    ] {
        let mut counted = Random::new(seed, "wear");
        let mut expected = 0;
        for _ in 0..n {
            expected += i64::from(counted.between(0, 99_999).unwrap() < wear);
        }
        let got = maths::worn_each(&mut Random::new(seed, "wear"), n, wear).unwrap();
        assert_eq!(got, expected, "worn_each seed {seed} n {n} wear {wear}");
    }

    for (n, wear) in [
        (0, 50),
        (7, 50),
        (9_999, 50),
        (10_000, 50),
        (10_000, 70_000),
    ] {
        let got = maths::worn(&mut Random::new(9, "wear"), n, wear).unwrap();
        let each = maths::worn_each(&mut Random::new(9, "wear"), n, wear).unwrap();
        assert_eq!(got, each, "worn n {n} wear {wear} should loop");
    }
    for (n, wear) in [(10_001, 50), (10_001, 70_000), (1_000_000, 50)] {
        let got = maths::worn(&mut Random::new(9, "wear"), n, wear).unwrap();
        let skip = maths::worn_skipping(&mut Random::new(9, "wear"), n, wear).unwrap();
        assert_eq!(got, skip, "worn n {n} wear {wear} should skip");
    }

    for n in [0, 5, 10_000, 10_001, 1_000_000] {
        let mut random = Random::new(3, "wear");
        assert_eq!(maths::worn(&mut random, n, 100_000).unwrap(), n);
        assert_eq!(maths::worn(&mut random, n, 250_000).unwrap(), n);
        assert_eq!(maths::worn(&mut random, n, 0).unwrap(), 0);
    }
}

/// (a * b) >> 120 for a, b <= 2^120, truncated: the 240-bit product by 64-bit limbs.
fn mul_q120(a: u128, b: u128) -> u128 {
    let (a0, a1) = (a & u128::from(u64::MAX), a >> 64);
    let (b0, b1) = (b & u128::from(u64::MAX), b >> 64);
    let (ll, lh, hl, hh) = (a0 * b0, a0 * b1, a1 * b0, a1 * b1);
    let mid = (ll >> 64) + (lh & u128::from(u64::MAX)) + (hl & u128::from(u64::MAX));
    let lo = (ll & u128::from(u64::MAX)) | (mid << 64);
    let hi = hh + (lh >> 64) + (hl >> 64) + (mid >> 64);
    (hi << 8) | (lo >> 120)
}

/// floor-ish q^k * 2^63, q = 1 - wear/100_000, by repeated squaring at 120 fraction bits. Each
/// truncation costs 2^-120; squaring doubles an error but also scales it by the value, so the
/// error in q^(2^j) is under 2^j * 2^-120 and only j up to ~22 matter before the value is below
/// 2^-64. Total error is under 2^-90, about 2^-27 of one unit at 63 bits. The result is
/// truncated again, so it is within 1 of the true value.
fn reference_q63(wear: i64, k: u64) -> u128 {
    // (100_000 - wear) * 2^120 / 100_000 by long division, a bit at a time (the product overflows).
    let (mut square, mut rem) = (0u128, (100_000 - wear) as u128);
    for _ in 0..120 {
        rem *= 2;
        square *= 2;
        if rem >= 100_000 {
            rem -= 100_000;
            square += 1;
        }
    }
    let mut result = 1u128 << 120;
    for bit in 0..64 {
        if k >> bit & 1 == 1 {
            result = mul_q120(result, square);
        }
        square = mul_q120(square, square);
    }
    result >> 57
}

/// tail_q63 (the sampler's own product H) stays within 100_000/wear + 128 ulps (2^-63) of the
/// true q^k, from k = 0 to past where q^k * 2^63 < 1. The reference can be 1 off, so 1 more.
#[test]
fn tail_q63_stays_within_its_bound_of_exact_powers() {
    for wear in [1i64, 50, 999, 50_000, 99_999] {
        assert_eq!(maths::tail_q63(wear, 0), 1u64 << 63);
        let bound = (100_000 / wear + 128 + 1) as u128;
        let per_wear = 100_000 / wear as u64;
        // Past this k, q^k * 2^63 is below 1.
        let end = (4_367 * 100_000 / 100 / wear as u64 + 1) * 11 / 10 + 10;

        let mut ks: Vec<u64> = (0..=3_000).chain(end.saturating_sub(3_000)..=end).collect();
        for p in 0..=40u32 {
            let c = 1u64 << p;
            if c <= end * 2 {
                ks.extend(c.saturating_sub(3)..=c + 3);
            }
        }
        for m in 0..=60 {
            let c = m * per_wear;
            ks.extend(c.saturating_sub(3)..=c + 3);
        }
        ks.retain(|&k| k <= end * 2);
        ks.sort();
        ks.dedup();
        assert!(
            reference_q63(wear, end) == 0,
            "wear {wear}: end {end} too small"
        );

        for k in ks {
            let got = u128::from(maths::tail_q63(wear, k));
            let exact = reference_q63(wear, k);
            assert!(
                got.abs_diff(exact) <= bound,
                "wear {wear}, k {k}: got {got}, exact {exact}, bound {bound}"
            );
        }
    }
}

/// worn_skipping's count equals a test-side search over `tail_q63` on the same draws: the
/// uniform is (next_u64() >> 1) + 1, the gap is the largest g below 2^bitlen(left) with
/// tail_q63(wear, g) >= u, found by greedy descending bits.
#[test]
fn worn_skipping_matches_a_search_over_tail_q63() {
    for (seed, n, wear) in [
        (1u64, 50_000i64, 50i64),
        (2, 20_000, 999),
        (3, 30_000, 50_000),
        (4, 1_000_000, 1),
        (5, 15_000, 99_999),
    ] {
        let mut random = Random::new(seed, "wear");
        let (mut worn, mut position) = (0i64, 0u64);
        loop {
            let u = (random.next_u64() >> 1) + 1;
            let left = n as u64 - position;
            let mut gap = 0u64;
            for bit in (0..u64::BITS - left.leading_zeros()).rev() {
                if maths::tail_q63(wear, gap + (1 << bit)) >= u {
                    gap += 1 << bit;
                }
            }
            position += gap + 1;
            if position > n as u64 {
                break;
            }
            worn += 1;
        }
        let got = maths::worn_skipping(&mut Random::new(seed, "wear"), n, wear).unwrap();
        assert_eq!(got, worn, "seed {seed}, n {n}, wear {wear}");
    }
}
