//! Assigns labour to producers and shares out the good, by rule instead of by price.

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
    let mut wants: Vec<(EntityId, i64, i64)> = vec![];
    let (mut wanted, mut urgent) = (0i64, 0i64);
    for id in active(tick, household) {
        let want = integer(tick, id, "wanted")?;
        let urgently = integer(tick, id, "urgent")?;
        wanted = wanted.checked_add(want).ok_or(OVERFLOW)?;
        urgent = urgent.checked_add(urgently).ok_or(OVERFLOW)?;
        wants.push((id, want, urgently));
    }
    // Meals first: a shortage of them is shared by urgent, otherwise what is left by the rest.
    let (claims, to_share): (Vec<i64>, i64) = if available < urgent {
        (wants.iter().map(|w| w.2).collect(), available)
    } else if available < wanted {
        (
            wants.iter().map(|w| w.1 - w.2).collect(),
            available - urgent,
        )
    } else {
        (vec![], 0)
    };
    let wants: Vec<(EntityId, i64)> = if claims.is_empty() {
        wants.iter().map(|w| (w.0, w.1)).collect()
    } else {
        let total: i64 = claims.iter().sum();
        let u = tick.random("rounding").between(0, total - 1)?;
        let shares = split(&claims, to_share, u);
        let meals = available >= urgent;
        wants
            .iter()
            .zip(shares)
            .map(|(w, share)| (w.0, share + if meals { w.2 } else { 0 }))
            .collect()
    };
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
