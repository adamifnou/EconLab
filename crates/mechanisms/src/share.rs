//! Sharing a shortage by chance, used by both allocation modules.

use crate::{Failure, OVERFLOW};

pub(crate) fn sum(amounts: &[i64]) -> Result<i64, Failure> {
    amounts
        .iter()
        .try_fold(0i64, |total, a| total.checked_add(*a))
        .ok_or(OVERFLOW.into())
}

/// Shares `available` among `wants` (whose sum exceeds it): each gets its exact share rounded up or
/// down, with chance equal to its remainder, by one draw `u` below the sum of the wants. The wants
/// need not exceed `available`: a share may then pass its want, but never `available`.
pub(crate) fn split(wants: &[i64], available: i64, u: i64) -> Vec<i64> {
    let total: i128 = wants.iter().map(|w| i128::from(*w)).sum();
    let mut claimed: i128 = 0;
    wants
        .iter()
        .map(|want| {
            let before = (claimed * i128::from(available) + i128::from(u)) / total;
            claimed += i128::from(*want);
            let after = (claimed * i128::from(available) + i128::from(u)) / total;
            i64::try_from(after - before).expect("a share is at most `available`")
        })
        .collect()
}
