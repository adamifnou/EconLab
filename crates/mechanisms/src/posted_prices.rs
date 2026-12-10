//! Hires labour and sells the good at prices the manifest posts.

use econlab_kernel::{EntityId, Tick};
use econlab_model::{Category, Module};

use crate::{
    Failure, OVERFLOW, active, commit, daily, integer, interface, set_whole,
    share::{split, sum},
    text, text_parameter, whole, whole_parameter,
};

pub(crate) fn module() -> Module {
    Module {
        id: "posted_prices".to_string(),
        version: 1,
        categories: vec![Category::Allocation],
        provides: vec![interface("allocation", 1)],
        requires: vec![interface("household_demand", 2), interface("money", 1)],
        conflicts: vec!["administrative_allocation".to_string()],
        parameters: vec![
            text_parameter("household"),
            text_parameter("producer"),
            text_parameter("labour"),
            text_parameter("good"),
            text_parameter("money"),
            whole_parameter("wage", 1, None),
            whole_parameter("price", 1, None),
        ],
        install: |setup| {
            let household = text(setup, "household")?;
            let producer = text(setup, "producer")?;
            let labour = text(setup, "labour")?;
            let good = text(setup, "good")?;
            let money = text(setup, "money")?;
            let (wage, price) = (whole(setup, "wage")?, whole(setup, "price")?);
            let (h, p, m) = (household.clone(), producer.clone(), money.clone());
            setup.add_process(daily("labour", "planning", move |tick| {
                market(tick, &p, &h, &labour, &m, wage, None, "hire")
            }));
            setup.add_process(daily("goods", "allocation", move |tick| {
                market(
                    tick,
                    &household,
                    &producer,
                    &good,
                    &money,
                    price,
                    Some("wanted"),
                    "sell",
                )
            }));
            Ok(())
        },
    }
}

/// One day's market: `sellers` offer all they hold of `resource`; `buyers` demand what they can
/// afford (and no more than their `wanted` property, if given). The smaller side trades in full,
/// the other is rationed by chance, and goods and money change hands in one transaction.
#[allow(clippy::too_many_arguments)]
fn market(
    tick: &mut Tick<'_>,
    buyer_type: &str,
    seller_type: &str,
    resource: &str,
    money: &str,
    price: i64,
    wanted: Option<&str>,
    kind: &str,
) -> Result<(), Failure> {
    let (mut buyers, mut cash, mut demands) = (vec![], vec![], vec![]);
    for id in active(tick, buyer_type) {
        let held = integer(tick, id, money)?;
        let mut demand = held / price;
        if let Some(wanted) = wanted {
            demand = demand.min(integer(tick, id, wanted)?);
        }
        buyers.push(id);
        cash.push(held);
        demands.push(demand);
    }
    let (mut sellers, mut offers) = (vec![], vec![]);
    for id in active(tick, seller_type) {
        sellers.push(id);
        offers.push(tick.stock(id, resource)?);
    }
    let (demanded, offered) = (sum(&demands)?, sum(&offers)?);
    if demanded.min(offered) == 0 {
        return Ok(());
    }
    // Only the larger side is rationed, by one draw below its total.
    if demanded > offered {
        let u = tick.random("rationing").between(0, demanded - 1)?;
        demands = split(&demands, offered, u);
    } else if offered > demanded {
        let u = tick.random("rationing").between(0, offered - 1)?;
        offers = split(&offers, demanded, u);
    }

    let mut tx = tick.begin(kind, None, &[], &[])?;
    let mut paid: Vec<(EntityId, i64)> = vec![];
    let mut earned: Vec<(EntityId, i64)> = vec![];
    let (mut b, mut s) = (0, 0);
    while b < buyers.len() && s < sellers.len() {
        let amount = demands[b].min(offers[s]);
        if amount > 0 {
            tx.transfer(sellers[s], buyers[b], resource, amount)?;
            let value = amount.checked_mul(price).ok_or(OVERFLOW)?;
            add(&mut paid, buyers[b], value)?;
            add(&mut earned, sellers[s], value)?;
        }
        demands[b] -= amount;
        offers[s] -= amount;
        if demands[b] == 0 {
            b += 1;
        }
        if offers[s] == 0 {
            s += 1;
        }
    }
    // Each entity's money is set once, from its total.
    for (id, value) in paid {
        let at = buyers.binary_search(&id).expect("a buyer");
        set_whole(&mut tx, id, money, cash[at] - value)?;
    }
    for (id, value) in earned {
        let now = integer(&tx, id, money)?;
        set_whole(&mut tx, id, money, now.checked_add(value).ok_or(OVERFLOW)?)?;
    }
    commit(tx)
}

/// Adds to the last entry if it is for `id`: the walk visits each entity in one run.
fn add(totals: &mut Vec<(EntityId, i64)>, id: EntityId, value: i64) -> Result<(), Failure> {
    match totals.last_mut() {
        Some((last, total)) if *last == id => *total = total.checked_add(value).ok_or(OVERFLOW)?,
        _ => totals.push((id, value)),
    }
    Ok(())
}
