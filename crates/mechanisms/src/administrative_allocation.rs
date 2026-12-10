//! Assigns labour to producers and shares out the good, by rule instead of by price.

use econlab_kernel::Tick;
use econlab_model::{Category, Module};

use crate::{
    Failure, OVERFLOW, active, check, commit, daily, integer, interface, text, text_parameter,
};

pub(crate) fn module() -> Module {
    Module {
        id: "administrative_allocation".to_string(),
        version: 2,
        categories: vec![Category::Allocation],
        provides: vec![interface("allocation", 1)],
        requires: vec![interface("household_demand", 2)],
        conflicts: vec![],
        parameters: vec![
            text_parameter("household"),
            text_parameter("producer"),
            text_parameter("labour"),
            text_parameter("good"),
        ],
        install: |setup| {
            let household = text(setup, "household")?;
            let producer = text(setup, "producer")?;
            let labour = text(setup, "labour")?;
            let good = text(setup, "good")?;
            let world = setup.world();
            check::entity_type(world, &household, &["wanted", "urgent"], &[])?;
            check::entity_type(world, &producer, &[], &[])?;
            check::transferable(world, &labour)?;
            check::transferable(world, &good)?;
            check::different("type", ("household", &household), ("producer", &producer))?;
            check::different("resource", ("labour", &labour), ("good", &good))?;
            let (h, p) = (household.clone(), producer.clone());
            setup.add_process(daily("labour", "planning", move |tick| {
                assign(tick, &h, &p, &labour)
            }));
            setup.add_process(daily("goods", "allocation", move |tick| {
                allocate(tick, &household, &producer, &good)
            }));
            Ok(())
        },
    }
}

/// Households, in order, give all their labour to the producers in turn.
fn assign(
    tick: &mut Tick<'_>,
    household: &str,
    producer: &str,
    labour: &str,
) -> Result<(), Failure> {
    let producers = active(tick, producer);
    let mut tx = tick.begin("assign", None, &[], &[])?;
    for (id, to) in active(&tx, household)
        .into_iter()
        .zip(producers.iter().cycle())
    {
        let held = tx.stock(id, labour)?;
        if held > 0 {
            tx.transfer(id, *to, labour, held)?;
        }
    }
    commit(tx)
}

/// Shares the good out: households get what they want, or their share of the shortage, taken from
/// the producers in order.
fn allocate(
    tick: &mut Tick<'_>,
    household: &str,
    producer: &str,
    good: &str,
) -> Result<(), Failure> {
    let mut stocks = vec![];
    let mut available: i64 = 0;
    for id in active(tick, producer) {
        let held = tick.stock(id, good)?;
        available = available.checked_add(held).ok_or(OVERFLOW)?;
        stocks.push((id, held));
    }
    let mut ids = vec![];
    let (mut wanted, mut urgent) = (vec![], vec![]);
    for id in active(tick, household) {
        let (want, urgently) = (integer(tick, id, "wanted")?, integer(tick, id, "urgent")?);
        if urgently > want {
            return Err("a household's urgent is above its wanted".into());
        }
        ids.push(id);
        wanted.push(want);
        urgent.push(urgently);
    }
    let wants = ids
        .into_iter()
        .zip(grants(tick, &wanted, &urgent, available)?);
    let mut tx = tick.begin("allocate", None, &[], &[])?;
    let mut next = 0;
    for (to, mut want) in wants {
        while want > 0 {
            let Some((from, left)) = stocks.get_mut(next) else {
                return Err("the producers ran out of the good".into());
            };
            let share = want.min(*left);
            if share > 0 {
                tx.transfer(*from, to, good, share)?;
                *left -= share;
                want -= share;
            }
            if *left == 0 {
                next += 1;
            }
        }
    }
    commit(tx)
}

/// What each household gets: all it wants, or else its urgent first and then a chance-weighted
/// share of what is left over its other wants. A shortage of urgent is shared by urgent.
fn grants(
    tick: &Tick<'_>,
    wanted: &[i64],
    urgent: &[i64],
    available: i64,
) -> Result<Vec<i64>, Failure> {
    let (wanted_sum, urgent_sum) = (sum(wanted)?, sum(urgent)?);
    // Each case gives what is certain, the claims on the rest, and how much is left to share.
    let (given, claims, left) = if available >= wanted_sum {
        (wanted.to_vec(), vec![0; wanted.len()], 0)
    } else if available >= urgent_sum {
        let rest = wanted.iter().zip(urgent).map(|(w, u)| w - u).collect();
        (urgent.to_vec(), rest, available - urgent_sum)
    } else {
        (vec![0; wanted.len()], urgent.to_vec(), available)
    };
    if left == 0 {
        return Ok(given);
    }
    let u = tick.random("rounding").between(0, sum(&claims)? - 1)?;
    Ok(given
        .iter()
        .zip(split(&claims, left, u))
        .map(|(given, share)| given + share)
        .collect())
}

fn sum(amounts: &[i64]) -> Result<i64, Failure> {
    amounts
        .iter()
        .try_fold(0i64, |total, a| total.checked_add(*a))
        .ok_or(OVERFLOW.into())
}

/// Shares `available` among `wants` (whose sum exceeds it): each gets its exact share rounded up or
/// down, with chance equal to its remainder, by one draw `u` below the sum of the wants.
fn split(wants: &[i64], available: i64, u: i64) -> Vec<i64> {
    let total: i128 = wants.iter().map(|w| i128::from(*w)).sum();
    let mut claimed: i128 = 0;
    wants
        .iter()
        .map(|want| {
            let before = (claimed * i128::from(available) + i128::from(u)) / total;
            claimed += i128::from(*want);
            let after = (claimed * i128::from(available) + i128::from(u)) / total;
            i64::try_from(after - before).expect("a share is at most its want")
        })
        .collect()
}
