//! Gode and Sunder's zero-intelligence double auction: one trading period per tick.
//!
//! Each trader keeps its values or costs in an immutable text property (ADR 0014), checked at
//! install and parsed at each period open, so traders created later trade too. Every tick units
//! are dealt to the sellers, traders are drawn at random to submit random orders until no trade is
//! feasible (or the cap is hit), and leftover units are removed.

use econlab_kernel::{EntityId, Tick, Value, ValueType};
use econlab_model::{Category, Concept, Description, Module, Parameter};

use crate::{
    Failure, OVERFLOW, active, check, commit, daily, integer, interface, set_whole, text,
    text_parameter, whole, whole_parameter,
};

const CONSTRAINED: &str = "zi_constrained";
const IGNORE: &str = "zi_constrained_ignore";
const UNCONSTRAINED: &str = "zi_unconstrained";

/// How orders are drawn.
#[derive(Clone, Copy, PartialEq)]
enum Rule {
    /// Orders are drawn up to the trader's limit.
    Constrained,
    /// Orders are drawn over the whole range; one beyond the trader's limit is ignored.
    Ignore,
    /// Orders are drawn over the whole range and every one counts.
    Unconstrained,
}

impl Rule {
    fn named(name: &str) -> Option<Rule> {
        match name {
            CONSTRAINED => Some(Rule::Constrained),
            IGNORE => Some(Rule::Ignore),
            UNCONSTRAINED => Some(Rule::Unconstrained),
            _ => None,
        }
    }

    /// Limits lie within the price bounds and no trade is at a loss.
    fn no_loss(self) -> bool {
        self != Rule::Unconstrained
    }
}

/// What the manifest set.
struct Auction {
    buyer: String,
    seller: String,
    units: String,
    money: String,
    surplus: String,
    rule: Rule,
    lowest: i64,
    highest: i64,
    cap: i64,
}

/// One trader in a period: its limits in trading order, and how many it has traded.
struct Trader {
    id: EntityId,
    limits: Vec<i64>,
    done: usize,
}

impl Trader {
    fn next(&self) -> Option<i64> {
        self.limits.get(self.done).copied()
    }
}

pub(crate) fn module() -> Module {
    Module {
        id: "double_auction".to_string(),
        version: 1,
        categories: vec![Category::Allocation],
        provides: vec![interface("allocation", 1)],
        requires: vec![interface("money", 1)],
        conflicts: vec![],
        parameters: vec![
            text_parameter("buyer"),
            text_parameter("seller"),
            text_parameter("units"),
            text_parameter("money"),
            text_parameter("limits"),
            text_parameter("surplus"),
            Parameter {
                name: "rule".to_string(),
                value_type: ValueType::Enumeration {
                    allowed: vec![
                        CONSTRAINED.to_string(),
                        IGNORE.to_string(),
                        UNCONSTRAINED.to_string(),
                    ],
                },
                default: None,
                unit: None,
                per_agent: false,
            },
            whole_parameter("lowest", 0, Some(1)),
            whole_parameter("highest", 0, Some(200)),
            whole_parameter("cap", 1, Some(100_000)),
        ],
        description: Description {
            inputs: "Each trader's limits text (whole numbers separated by spaces, in trading order: a buyer's values, a seller's costs) and its money; the units resource; the rule and the price bounds.".to_string(),
            outputs: "Units moving from sellers to buyers and money the other way, one `trade` event per unit; each trader's realised surplus for the period; `open` and `close` (or `cap`) events that deal and remove units.".to_string(),
            constraints: "Units and money are conserved by every trade. Every order lies within the rule's range. Under zi_constrained and zi_constrained_ignore no trade is at a loss. A trader trades its units in the order of its limits. Under zi_constrained and zi_constrained_ignore every limit lies within the price bounds.".to_string(),
            information: "Each trader uses only its own next limit; it observes nothing and does not learn. The market ignores orders that do not improve the standing bid or ask.".to_string(),
            randomness: "Uses two streams: `arrival` draws which trader with units left submits next, and `orders` draws the order's price.".to_string(),
            failure: "Refuses to install if the types are the same or lack a property, the units are not transferable, the limits are not valid whole numbers (or, under zi_constrained and zi_constrained_ignore, not within the price bounds), lowest is above highest, or the cap is below 1. Stops the run with an error if a buyer cannot pay, an amount overflows, or a trader created after install has limits that are not valid whole numbers (or, under zi_constrained and zi_constrained_ignore, not within the price bounds), naming the entity. The `cap` event reports a period ended by the cap.".to_string(),
            rule: "Each tick is one period. Sellers get one unit per cost. A random trader with units left submits a random order: under zi_constrained a buyer bids from the lowest bound to its value and a seller asks from its cost to the highest bound, under zi_constrained_ignore and zi_unconstrained both draw over the whole range, but under zi_constrained_ignore a bid above the unit's value or an ask below its cost is ignored. An order that does not improve the standing bid or ask is ignored; one that crosses trades at the standing order's price, and both standing orders are cleared. The period ends when no feasible trade remains or at the cap, and leftover units are removed.".to_string(),
            source: "Gode & Sunder 1993, Allocative efficiency of markets with zero-intelligence traders, Journal of Political Economy 101(1); gaps filled in docs/docking/gode-sunder-1993.md.".to_string(),
            concepts: vec![
                (Concept::Interaction, "Buyers and sellers trade through standing bids and asks.".to_string()),
                (Concept::Stochasticity, "Who submits and at what price are random draws.".to_string()),
                (Concept::Heterogeneity, "Each trader has its own list of limits.".to_string()),
                (Concept::Observation, "Each trader's realised surplus is a property, and each trade an event.".to_string()),
            ],
        },
        repeatable: false,
        install: |setup| {
            setup.declare_events(&["open", "close", "cap", "trade"]);
            let rule = match setup.parameter("rule") {
                Some(Value::Enumeration(name)) => Rule::named(name),
                _ => None,
            }
            .ok_or("parameter rule must be an enumeration")?;
            let auction = Auction {
                buyer: text(setup, "buyer")?,
                seller: text(setup, "seller")?,
                units: text(setup, "units")?,
                money: text(setup, "money")?,
                surplus: text(setup, "surplus")?,
                rule,
                lowest: whole(setup, "lowest")?,
                highest: whole(setup, "highest")?,
                cap: whole(setup, "cap")?,
            };
            let limits = text(setup, "limits")?;
            if auction.lowest > auction.highest {
                return Err("parameter lowest is above highest".into());
            }
            check::different("type", ("buyer", &auction.buyer), ("seller", &auction.seller))?;
            let world = setup.world();
            check::transferable(world, &auction.units)?;
            for name in [&auction.buyer, &auction.seller] {
                check::entity_type(world, name, &[&auction.money], &[&auction.money])?;
                check::unbounded_whole(world, name, &auction.surplus)?;
                check::fixed_text(world, name, &limits)?;
                for id in active(world, name) {
                    parse(world.property(id, &limits)?, &auction)?;
                }
            }
            setup.add_process(daily("period", "allocation", move |tick| {
                period(tick, &auction, &limits)
            }));
            Ok(())
        },
    }
}

/// A trader's limits: whole numbers separated by single spaces. Under zi_constrained and zi_constrained_ignore each must lie
/// within the price bounds, or a trader's order range could be empty; zi_unconstrained never reads them.
fn parse(limits: Value, auction: &Auction) -> Result<Vec<i64>, Failure> {
    let Value::String(limits) = limits else {
        return Err("limits must be text".into());
    };
    if limits.is_empty() {
        return Ok(vec![]);
    }
    limits
        .split(' ')
        .map(|number| {
            let digits = !number.is_empty() && number.bytes().all(|b| b.is_ascii_digit());
            let value = number.parse::<i64>().ok().filter(|_| digits);
            match value {
                Some(v)
                    if !auction.rule.no_loss()
                        || (auction.lowest..=auction.highest).contains(&v) =>
                {
                    Ok(v)
                }
                Some(v) => Err(format!("limit {v} is outside the price bounds").into()),
                None => Err(
                    format!("limits {limits:?} is not whole numbers separated by spaces").into(),
                ),
            }
        })
        .collect()
}

/// The active traders of a type, with limits parsed now so entities created after install trade too.
fn traders(
    tick: &Tick<'_>,
    type_name: &str,
    limits: &str,
    auction: &Auction,
) -> Result<Vec<Trader>, Failure> {
    active(tick, type_name)
        .into_iter()
        .map(|id| {
            let parsed = parse(tick.property(id, limits)?, auction)
                .map_err(|error| format!("entity {id:?}: {error}"))?;
            Ok(Trader {
                id,
                limits: parsed,
                done: 0,
            })
        })
        .collect()
}

/// Can a trade still happen?
fn feasible(auction: &Auction, buyers: &[Trader], sellers: &[Trader]) -> bool {
    let values = buyers.iter().filter_map(Trader::next);
    let costs = sellers.iter().filter_map(Trader::next);
    if auction.rule.no_loss() {
        values.max().zip(costs.min()).is_some_and(|(v, c)| v >= c)
    } else {
        values.count() > 0 && costs.count() > 0
    }
}

/// One whole period.
fn period(tick: &mut Tick<'_>, auction: &Auction, limits: &str) -> Result<(), Failure> {
    let mut buyers = traders(tick, &auction.buyer, limits, auction)?;
    let mut sellers = traders(tick, &auction.seller, limits, auction)?;
    let mut tx = tick.begin("open", None, &[], &[])?;
    for seller in &sellers {
        if !seller.limits.is_empty() {
            tx.add(
                seller.id,
                &auction.units,
                i64::try_from(seller.limits.len())?,
            )?;
        }
    }
    for trader in buyers.iter().chain(&sellers) {
        set_whole(&mut tx, trader.id, &auction.surplus, 0)?;
    }
    commit(tx)?;

    let (mut arrival, mut orders) = (tick.random("arrival"), tick.random("orders"));
    // Standing best bid and ask: (index of the trader on its side, price).
    let mut bid: Option<(usize, i64)> = None;
    let mut ask: Option<(usize, i64)> = None;
    let (mut kind, mut submissions) = ("close", 0);
    while feasible(auction, &buyers, &sellers) {
        if submissions == auction.cap {
            kind = "cap";
            break;
        }
        submissions += 1;
        let with_units = |side: &[Trader]| -> Vec<usize> {
            (0..side.len())
                .filter(|i| side[*i].next().is_some())
                .collect()
        };
        let live: Vec<(bool, usize)> = with_units(&buyers)
            .into_iter()
            .map(|i| (true, i))
            .chain(with_units(&sellers).into_iter().map(|i| (false, i)))
            .collect();
        let (is_buyer, i) = live[arrival.between(0, i64::try_from(live.len())? - 1)? as usize];
        let (lowest, highest) = (auction.lowest, auction.highest);
        let matched = if is_buyer {
            let value = buyers[i].limits[buyers[i].done];
            let order = orders.between(
                lowest,
                if auction.rule == Rule::Constrained {
                    value
                } else {
                    highest
                },
            )?;
            match (ask, bid) {
                _ if auction.rule == Rule::Ignore && order > value => None,
                (Some((j, price)), _) if order >= price => Some((i, j, price)),
                (_, held) if held.is_none_or(|(_, price)| order > price) => {
                    bid = Some((i, order));
                    None
                }
                _ => None,
            }
        } else {
            let cost = sellers[i].limits[sellers[i].done];
            let order = orders.between(
                if auction.rule == Rule::Constrained {
                    cost
                } else {
                    lowest
                },
                highest,
            )?;
            match (bid, ask) {
                _ if auction.rule == Rule::Ignore && order < cost => None,
                (Some((j, price)), _) if order <= price => Some((j, i, price)),
                (_, held) if held.is_none_or(|(_, price)| order < price) => {
                    ask = Some((i, order));
                    None
                }
                _ => None,
            }
        };
        if let Some((b, s, price)) = matched {
            trade(tick, auction, &buyers[b], &sellers[s], price)?;
            buyers[b].done += 1;
            sellers[s].done += 1;
            (bid, ask) = (None, None);
        }
    }

    let mut tx = tick.begin(kind, None, &[], &[])?;
    for trader in buyers.iter().chain(&sellers) {
        let held = tx.stock(trader.id, &auction.units)?;
        if held > 0 {
            tx.remove(trader.id, &auction.units, held)?;
        }
    }
    commit(tx)
}

/// One unit to the buyer at `price`, which both traders' surplus reflects.
fn trade(
    tick: &mut Tick<'_>,
    auction: &Auction,
    buyer: &Trader,
    seller: &Trader,
    price: i64,
) -> Result<(), Failure> {
    let (value, cost) = (buyer.limits[buyer.done], seller.limits[seller.done]);
    let mut tx = tick.begin("trade", None, &[buyer.id, seller.id], &[])?;
    tx.transfer(seller.id, buyer.id, &auction.units, 1)?;
    for (id, money_change, gain) in [
        (buyer.id, price.checked_neg(), value.checked_sub(price)),
        (seller.id, Some(price), price.checked_sub(cost)),
    ] {
        let money = integer(&tx, id, &auction.money)?;
        let money = money
            .checked_add(money_change.ok_or(OVERFLOW)?)
            .ok_or(OVERFLOW)?;
        set_whole(&mut tx, id, &auction.money, money)?;
        let surplus = integer(&tx, id, &auction.surplus)?;
        let surplus = surplus.checked_add(gain.ok_or(OVERFLOW)?).ok_or(OVERFLOW)?;
        set_whole(&mut tx, id, &auction.surplus, surplus)?;
    }
    commit(tx)
}
