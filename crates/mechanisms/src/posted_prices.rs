//! Hires labour and sells the good at prices the manifest posts.

use econlab_kernel::Tick;
use econlab_model::{Category, Module};

use crate::{
    Failure, OVERFLOW, active, check, commit, daily, integer, interface, set_whole,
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
            if money == "wanted" {
                return Err("parameter money names the property wanted".into());
            }
            let world = setup.world();
            check::entity_type(world, &household, &["wanted", &money], &[&money])?;
            check::entity_type(world, &producer, &[&money], &[&money])?;
            check::transferable(world, &labour)?;
            check::transferable(world, &good)?;
            check::different("type", ("household", &household), ("producer", &producer))?;
            check::different("resource", ("labour", &labour), ("good", &good))?;
            let hire = Market {
                buyers: producer.clone(),
                sellers: household.clone(),
                resource: labour,
                money: money.clone(),
                price: wage,
                wanted: None,
                kind: "hire",
            };
            let sell = Market {
                buyers: household,
                sellers: producer,
                resource: good,
                money,
                price,
                wanted: Some("wanted"),
                kind: "sell",
            };
            setup.add_process(daily("labour", "planning", move |tick| market(tick, &hire)));
            setup.add_process(daily("goods", "allocation", move |tick| {
                market(tick, &sell)
            }));
            Ok(())
        },
    }
}

/// What one of the two daily markets trades, and at what price.
struct Market {
    buyers: String,
    sellers: String,
    resource: String,
    money: String,
    price: i64,
    /// A property capping what each buyer demands, besides what it can afford.
    wanted: Option<&'static str>,
    /// The kind of event the market records.
    kind: &'static str,
}

/// One day's market: `sellers` offer all they hold of `resource`; `buyers` demand what they can
/// afford (and no more than their `wanted` property, if given). The smaller side trades in full,
/// the other is rationed by chance, and goods and money change hands in one transaction.
fn market(tick: &mut Tick<'_>, market: &Market) -> Result<(), Failure> {
    let Market {
        buyers: buyer_type,
        sellers: seller_type,
        resource,
        money,
        price,
        wanted,
        kind,
    } = market;
    let price = *price;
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

    // Both sides now trade everything left, at the same price.
    let mut tx = tick.begin(kind, None, &[], &[])?;
    for ((id, held), amount) in buyers.iter().zip(&cash).zip(&demands) {
        let cost = amount.checked_mul(price).ok_or(OVERFLOW)?;
        set_whole(&mut tx, *id, money, held.checked_sub(cost).ok_or(OVERFLOW)?)?;
    }
    for (id, amount) in sellers.iter().zip(&offers) {
        let income = amount.checked_mul(price).ok_or(OVERFLOW)?;
        let held = integer(&tx, *id, money)?;
        set_whole(
            &mut tx,
            *id,
            money,
            held.checked_add(income).ok_or(OVERFLOW)?,
        )?;
    }
    let (mut b, mut s) = (0, 0);
    while b < buyers.len() && s < sellers.len() {
        let amount = demands[b].min(offers[s]);
        if amount > 0 {
            tx.transfer(sellers[s], buyers[b], resource, amount)?;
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
    commit(tx)
}
