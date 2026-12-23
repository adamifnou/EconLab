//! Whole-number maths for the docked model: fixed-point powers, steps and draws.

use econlab_kernel::{Random, RandomError};

/// 2^(2^-k) for k = 0..=40, with 62 fraction bits.
pub const EXP2_TABLE: [i128; 41] = [
    9223372036854775808,
    6521908912666391106,
    5484249825272419511,
    5029079263719320435,
    4815862801830788490,
    4712668792719003883,
    4661903986662671289,
    4636727017470743989,
    4624189567668517719,
    4617933561212708775,
    4614808732577250067,
    4613247111281068007,
    4612466498810092973,
    4612076242109103706,
    4611881126141011235,
    4611783571252412753,
    4611734794581956352,
    4611710406440186475,
    4611698212417665818,
    4611692115418496523,
    4611689066921934629,
    4611687542674409370,
    4611686780550835663,
    4611686399489096040,
    4611686208958238036,
    4611686113692811986,
    4611686066060099699,
    4611686042243743740,
    4611686030335565806,
    4611686024381476851,
    4611686021404432376,
    4611686019915910139,
    4611686019171649021,
    4611686018799518462,
    4611686018613453182,
    4611686018520420542,
    4611686018473904222,
    4611686018450646062,
    4611686018439016982,
    4611686018433202442,
    4611686018430295172,
];

/// An input outside the domain of a function in this module.
#[derive(Debug)]
pub struct OutOfDomain(pub &'static str);

impl std::fmt::Display for OutOfDomain {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.0)
    }
}

impl std::error::Error for OutOfDomain {}

/// z^(num/den) with 62 fraction bits, for z = `z_q32` / 2^32 between 1 and 2^20 and 0 < num <= den.
/// Whole-number steps 2 to 4 of the docking spec 8.2: a 40-bit log2, a scale, then exp2 from the table.
pub fn pow_ratio_q62(z_q32: i128, num: i64, den: i64) -> Result<i128, OutOfDomain> {
    if !(1 << 32..=1 << 52).contains(&z_q32) || num <= 0 || num > den {
        return Err(OutOfDomain("power outside its domain"));
    }
    let top = 127 - z_q32.leading_zeros();
    // Bounds: top is 32..=52, so x < 2^63 and x * x < 2^126; r < 2^63 and t < 2^63 likewise; n <= 20.
    let mut x = z_q32 << (62 - top);
    let mut fraction = 0i128;
    for _ in 0..40 {
        x = (x * x) >> 62;
        fraction <<= 1;
        if x >= 1 << 63 {
            x >>= 1;
            fraction |= 1;
        }
    }
    let log = (i128::from(top - 32) << 40) | fraction;
    let y = i128::from(num)
        .checked_mul(log)
        .ok_or(OutOfDomain("power outside its domain"))?
        / i128::from(den);
    let mut r = 1i128 << 62;
    for (k, t) in EXP2_TABLE.iter().enumerate().skip(1) {
        if y >> (40 - k) & 1 == 1 {
            r = (r * t) >> 62;
        }
    }
    Ok(r << (y >> 40))
}

/// z^(num/den) with 16 fraction bits in `unit`s (1000 for milli-goods): spec 8.2 step 5.
pub fn pow_ratio(z_q32: i128, num: i64, den: i64, unit: i64) -> Result<i64, OutOfDomain> {
    const TOO_BIG: OutOfDomain = OutOfDomain("power too large for its unit");
    if unit <= 0 {
        return Err(OutOfDomain("unit must be positive"));
    }
    let scaled = pow_ratio_q62(z_q32, num, den)?
        .checked_mul(i128::from(unit) << 16)
        .ok_or(TOO_BIG)?;
    i64::try_from(scaled >> 62).map_err(|_| TOO_BIG)
}

/// `x` moved up or down by the floor of x * k / 10^6, k in parts per million (spec 8.4).
pub fn step(x: i64, k_ppm: i64, up: bool) -> Result<i64, OutOfDomain> {
    if x < 0 || !(0..=1_000_000).contains(&k_ppm) {
        return Err(OutOfDomain("step outside its domain"));
    }
    // Below x, so it fits i64; the i128 product cannot overflow.
    let share = (i128::from(x) * i128::from(k_ppm) / 1_000_000) as i64;
    let moved = if up {
        x.checked_add(share)
    } else {
        x.checked_sub(share)
    };
    moved.ok_or(OutOfDomain("step too large"))
}

/// A draw from 0 to `max_ppm` on a 10^-6 grid (spec 8.4).
pub fn draw_ppm(random: &mut Random, max_ppm: i64) -> Result<i64, RandomError> {
    random.between(0, max_ppm)
}

/// True with probability `num` / `den`, by one draw below `den` (spec 8.1).
pub fn chance(random: &mut Random, num: i64, den: i64) -> Result<bool, RandomError> {
    // Saturating keeps i64::MIN an empty range, not an overflow.
    Ok(random.between(0, den.saturating_sub(1))? < num)
}

/// q^(2^j) for j = 0..64, with 64 fraction bits, q = 1 - wear/100_000, each square truncated.
fn squares_q64(wear: i64) -> [u128; 64] {
    let mut squares = [0u128; 64];
    squares[0] = (u128::from((100_000 - wear) as u64) << 64) / 100_000;
    for j in 1..64 {
        squares[j] = mul_q64(squares[j - 1], squares[j - 1]);
    }
    squares
}

/// q^k with 62 fraction bits, q = 1 - wear/100_000, for 0 < wear < 100_000: the chance that
/// k units in a row all escape wear. Works with 64 fraction bits and drops two at the end. For
/// k <= 7 it is within 2*ceil(log2 k)*2^-62 (relative) of exact; beyond that no bound is claimed.
/// Factors go from the lowest bit up: the other order lets q^k rise with k at tiny values.
pub fn survival_q62(wear: i64, k: u64) -> i128 {
    let squares = squares_q64(wear);
    let mut result = 1u128 << 64;
    for (bit, square) in squares.iter().enumerate() {
        if k >> bit & 1 == 1 {
            result = mul_q64(result, *square);
        }
    }
    (result >> 2) as i128
}

/// a * b for two values in [0, 1] with 63 fraction bits (1.0 = 2^63), truncated.
fn mul_q63(a: u64, b: u64) -> u64 {
    ((u128::from(a) * u128::from(b)) >> 63) as u64
}

/// q^(2^j) for j = 0..64, with 63 fraction bits, q = 1 - wear/100_000, each square truncated.
fn squares_q63(wear: i64) -> [u64; 64] {
    let mut squares = [0u64; 64];
    squares[0] = ((u128::from((100_000 - wear) as u64) << 63) / 100_000) as u64;
    for j in 1..64 {
        squares[j] = mul_q63(squares[j - 1], squares[j - 1]);
    }
    squares
}

/// H(k), the sampler's own estimate of q^k with 63 fraction bits (1.0 = 2^63), where
/// q = 1 - wear/100_000, for 0 < wear < 100_000: the product of q^(2^bit) over the set bits of k, highest bit first,
/// each product truncated. `worn_skipping` compares its draws against exactly these products.
/// |H(k) - q^k| <= (100_000/wear + 128) * 2^-63. H need not fall as k grows.
pub fn tail_q63(wear: i64, k: u64) -> u64 {
    let squares = squares_q63(wear);
    (0..64)
        .rev()
        .filter(|bit| k >> bit & 1 == 1)
        .fold(1u64 << 63, |result, bit| mul_q63(result, squares[bit]))
}

/// How many of `n` units wear, each with chance `wear` / 100_000: Binomial(n, p), found by
/// skipping to each worn unit. The gap G of unworn units before the next worn one has
/// P(G >= k) = q^k, so one uniform u in (1..=2^63) / 2^63 gives G = the largest k with
/// H(k) >= u, searched bit by bit from the top over the table of q^(2^j), up to the bit length
/// of the units left (a longer gap ends the count anyway). The cost grows with the units worn,
/// not with `n`.
///
/// Error: with d the largest |H(j) - q^j| over j, d <= (100_000/wear + 128) * 2^-63 (see
/// `tail_q63`). The search always returns a real random variable, so each draw's survival is
/// off by at most d + 2^-63, and the count is within (worn + 1)(d + 2^-63) of Binomial(n, p) in
/// total variation. The bias is toward slightly more wear.
pub fn worn_skipping(random: &mut Random, n: i64, wear: i64) -> Result<i64, RandomError> {
    if n <= 0 || wear <= 0 {
        return Ok(0);
    }
    if wear >= 100_000 {
        return Ok(n);
    }
    let squares = squares_q63(wear);
    let (mut worn, mut position) = (0i64, 0u64);
    loop {
        // Uniform on 1..=2^63: `between` cannot reach 2^63, a whole i64 range ends below it.
        let u = (random.next_u64() >> 1) + 1;
        let left = n as u64 - position;
        let (mut gap, mut survival) = (0u64, 1u64 << 63);
        for bit in (0..u64::BITS - left.leading_zeros()).rev() {
            let next = mul_q63(survival, squares[bit as usize]);
            if next >= u {
                survival = next;
                gap += 1 << bit;
            }
        }
        position = position.saturating_add(gap).saturating_add(1);
        if position > n as u64 {
            return Ok(worn);
        }
        worn += 1;
    }
}

/// a * b for two values in [0, 1] with 64 fraction bits, truncated. The product is below 2^128.
fn mul_q64(a: u128, b: u128) -> u128 {
    let (hi, lo) = (a >> 32, a & 0xFFFF_FFFF);
    // a = hi*2^32 + lo, so a*b>>64 = (hi*b >> 32) + (lo*b >> 64) without overflow (b <= 2^64).
    ((hi * b) >> 32) + ((lo * b) >> 64)
}

/// Up to this many units, `worn` draws once per unit; above it, it skips ahead.
pub const WEAR_LOOP_MAX: i64 = 10_000;

/// How many of `n` units wear, one draw per unit, each worn with chance `wear` / 100_000.
pub fn worn_each(random: &mut Random, n: i64, wear: i64) -> Result<i64, RandomError> {
    let mut worn = 0;
    for _ in 0..n {
        worn += i64::from(random.between(0, 99_999)? < wear);
    }
    Ok(worn)
}

/// How many of `n` units wear, each with chance `wear` / 100_000: the unit loop for small `n`,
/// skipping ahead for large.
pub fn worn(random: &mut Random, n: i64, wear: i64) -> Result<i64, RandomError> {
    if wear <= 0 {
        return Ok(0);
    }
    if wear >= 100_000 {
        return Ok(n);
    }
    if n <= WEAR_LOOP_MAX {
        worn_each(random, n, wear)
    } else {
        worn_skipping(random, n, wear)
    }
}
