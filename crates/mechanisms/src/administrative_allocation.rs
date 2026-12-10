//! Assigns labour to producers and shares out the good, by rule instead of by price.

use std::cmp::Reverse;

use econlab_kernel::{EntityId, Tick};
use econlab_model::{Category, Module};

use crate::{
    Failure, OVERFLOW, active, check, commit, daily, integer, interface, text, text_parameter,
};

pub(crate) fn module() -> Module {
    Module {
        id: "administrative_allocation".to_string(),
        version: 1,
        categories: vec![Category::Allocation],
        provides: vec![interface("allocation")],
        requires: vec![interface("household_demand")],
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
            check::entity_type(world, &household, &["wanted"], &[])?;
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
    let mut plan = vec![];
    for (id, to) in active(tick, household)
        .into_iter()
        .zip(producers.iter().cycle())
    {
        let held = tick.stock(id, labour)?;
        if held > 0 {
            plan.push((id, *to, held));
        }
    }
    let mut tx = tick.begin("assign", None, &[], &[])?;
    for (from, to, amount) in plan {
        tx.transfer(from, to, labour, amount)?;
    }
    commit(tx)
}

/// Every household gets what it wants, taken from the producers in order.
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
    let mut wants: Vec<(EntityId, i64)> = vec![];
    let mut wanted: i64 = 0;
    for id in active(tick, household) {
        let want = integer(tick, id, "wanted")?;
        wanted = wanted.checked_add(want).ok_or(OVERFLOW)?;
        wants.push((id, want));
    }
    if available < wanted {
        let amounts: Vec<i64> = wants.iter().map(|(_, want)| *want).collect();
        let ties = tick.random("ties");
        let draws: Vec<u64> = wants
            .iter()
            .map(|(id, _)| ties.for_entity(*id).next_u64())
            .collect();
        for ((_, want), share) in wants.iter_mut().zip(split(&amounts, &draws, available)?) {
            *want = share;
        }
    }
    let mut plan = vec![];
    let mut next = 0;
    for (to, mut want) in wants {
        while want > 0 {
            let Some((from, left)) = stocks.get_mut(next) else {
                return Err("the producers ran out of the good".into());
            };
            let share = want.min(*left);
            if share > 0 {
                plan.push((*from, to, share));
                *left -= share;
                want -= share;
            }
            if *left == 0 {
                next += 1;
            }
        }
    }
    let mut tx = tick.begin("allocate", None, &[], &[])?;
    for (from, to, amount) in plan {
        tx.transfer(from, to, good, amount)?;
    }
    commit(tx)
}

/// Shares `available` in proportion to `wants` (whose sum exceeds it), rounded down. The units
/// left over go one each to the largest remainders, then the highest draw, then the earliest entry.
fn split(wants: &[i64], draws: &[u64], available: i64) -> Result<Vec<i64>, Failure> {
    let total: i128 = wants.iter().map(|w| i128::from(*w)).sum();
    let exact = |want: i64| i128::from(want) * i128::from(available);
    let mut shares: Vec<i64> = wants
        .iter()
        .map(|w| i64::try_from(exact(*w) / total))
        .collect::<Result<_, _>>()?;
    let given: i64 = shares.iter().sum();
    let mut order: Vec<usize> = (0..wants.len()).collect();
    order.sort_by_cached_key(|i| (Reverse(exact(wants[*i]) % total), Reverse(draws[*i]), *i));
    let leftover = usize::try_from(available - given)?;
    for i in order.into_iter().take(leftover) {
        shares[i] += 1;
    }
    Ok(shares)
}
