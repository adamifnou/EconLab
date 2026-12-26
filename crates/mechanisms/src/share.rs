//! Sharing an amount by chance, for the allocation modules (a shortage) and `issued_money`.

use econlab_kernel::{EntityId, Random, Tick, World};

use econlab_kernel::Value;
use econlab_model::Setup;

use crate::{Failure, OVERFLOW, integer};

pub(crate) fn sum(amounts: &[i64]) -> Result<i64, Failure> {
    amounts
        .iter()
        .try_fold(0i64, |total, a| total.checked_add(*a))
        .ok_or(OVERFLOW.into())
}

/// Shares `available` among `wants`, whose sum must not be 0: each gets its exact share rounded up
/// or down, with chance equal to its remainder, by one draw `u` below the sum of the wants. The
/// shares add up to `available`. When it is at most the sum, no share passes its want.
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

/// The stream of the `plan` draws for the period of `ticks` ticks that `tick` is in, keyed by its
/// first tick, so one draw is made per household per period.
pub(crate) fn plan_draws(tick: &Tick<'_>, ticks: u64) -> Random {
    tick.random_at("plan", tick.number() - (tick.number() - 1) % ticks)
}

/// The whole goods household `id` plans for tick `number` from the plan property `plan`, in
/// sub-units of `scale` per good, over a period of `ticks` ticks: day d of the period gets
/// floor((c(d+1)+u)/(T S)) - floor((cd+u)/(T S)) of the plan c, u drawn once a period.
pub(crate) fn planned_today(
    world: &World,
    draws: &Random,
    number: u64,
    id: EntityId,
    plan: &str,
    ticks: u64,
    scale: i64,
) -> Result<i64, Failure> {
    let day = (number - 1) % ticks;
    let width = i128::from(ticks) * i128::from(scale);
    let u = draws.for_entity(id).between(0, i64::try_from(width - 1)?)?;
    let (c, d, u) = (
        i128::from(integer(world, id, plan)?),
        i128::from(day),
        i128::from(u),
    );
    Ok(i64::try_from(
        ((c * (d + 1) + u) / width) - ((c * d + u) / width),
    )?)
}

/// A whole-number parameter, or `default` if it is null or not declared.
pub(crate) fn optional_whole(setup: &Setup<'_>, name: &str, default: i64) -> i64 {
    match setup.parameter(name) {
        Some(Value::Integer(value)) => *value,
        _ => default,
    }
}

/// The ticks in the plan period `every`, refused if it is not a unit or period of the calendar or
/// if the ticks times `scale` overflow.
pub(crate) fn plan_ticks(setup: &Setup<'_>, every: &str, scale: i64) -> Result<u64, Failure> {
    let ticks = setup
        .ticks(every)
        .filter(|ticks| *ticks > 0)
        .ok_or_else(|| {
            format!("parameter plan_period {every} is not a unit or period of the calendar")
        })?;
    ticks.checked_mul(u64::try_from(scale)?).ok_or(OVERFLOW)?;
    Ok(ticks)
}
