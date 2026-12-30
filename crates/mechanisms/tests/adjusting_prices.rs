//! The two markets of `adjusting_prices`: each seller's own price.

use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;

use econlab_kernel::{Change, EntityId, StepError, Value};
use econlab_model::{Model, Setup};

mod common;
use common::{
    Day, Installed, Random, adjusting_manifest, daily, deactivating, finish, kinds, market_modules,
    module, money_of, run, transfers, uses,
};

const MAX: i64 = i64::MAX;

#[test]
fn buyers_buy_from_the_cheapest_shop_first_and_nobody_changes_a_price_at_zero_percent() {
    // Households 1 and 2; the shop at 3 is created before the shop at 2, 4 loaves each.
    let households = [(3, 20, 0, 1), (3, 6, 0, 1)];
    let shops = [(0, 4, 3), (0, 4, 2)];
    for seed in 0..8 {
        let manifest = adjusting_manifest((0, 0), seed, &households, &shops);
        let mut model = Model::start(manifest, &market_modules()).unwrap();
        let ids: Vec<_> = model.world().entity_ids().collect();
        model.step().unwrap();
        let events = model.take_events();
        let (h1, h2, dear, cheap) = (ids[0], ids[1], ids[2], ids[3]);
        let bought = |from, to| {
            transfers(&events, 1, "sell")
                .iter()
                .filter(|t| t.0 == from && t.1 == to)
                .map(|t| t.3)
                .sum::<i64>()
        };
        assert_eq!(bought(cheap, h1), 2, "seed {seed}");
        assert_eq!(bought(cheap, h2), 2, "seed {seed}");
        assert_eq!(bought(dear, h1), 1, "seed {seed}");
        assert_eq!(bought(dear, h2), 0, "seed {seed}");
        let world = model.world();
        assert_eq!([money_of(world, h1), money_of(world, h2)], [13, 2]);
        assert_eq!([money_of(world, cheap), money_of(world, dear)], [8, 3]);
        assert_eq!(world.stock(cheap, "bread"), Ok(0));
        assert_eq!(world.stock(dear, "bread"), Ok(3));
        assert_eq!(
            kinds(&events, 1).iter().filter(|k| **k == "sell").count(),
            1
        );
        assert!(!kinds(&events, 1).contains(&"reprice"));
        assert_eq!(world.property(dear, "price"), Ok(Value::Integer(3)));
        assert_eq!(world.property(cheap, "price"), Ok(Value::Integer(2)));
        assert_eq!(world.property(h1, "wage"), Ok(Value::Integer(1)));
    }
}

// ---- Repricing ----

type Households = Vec<(i64, i64, i64, i64)>;
type Producers = Vec<(i64, i64, i64)>;

struct Case {
    name: String,
    households: Households,
    producers: Producers,
    change: i64,
    /// The `hire`, `sell` and `reprice` events of day 1, in order.
    kinds: Vec<&'static str>,
    /// Each household's wage, then each producer's price, after day 1.
    after: Vec<i64>,
}

fn case(
    name: &str,
    households: Households,
    producers: Producers,
    change: i64,
    kinds: &[&'static str],
    after: &[i64],
) -> Case {
    Case {
        name: name.to_string(),
        households,
        producers,
        change,
        kinds: kinds.to_vec(),
        after: after.to_vec(),
    }
}

/// Scope 2's two tables, in each market, for selling out and for keeping some.
fn step_cases() -> Vec<Case> {
    let mut cases = vec![];
    for (price, change, rises_to, falls_to) in [
        (150, 5, 157, 143),
        (3, 10, 3, 3),
        (1, 5, 1, 1),
        (3, 100, 6, 1),
        (150, 0, 150, 150),
    ] {
        let kinds = |after: i64, market: &'static str| {
            if after == price {
                vec![market]
            } else {
                vec![market, "reprice"]
            }
        };
        let name = |what: &str| format!("{what} at {price}, {change}%");
        // Goods: the buyer wants 1 and can pay; the shop holds 1 (sells out) or 2 (keeps 1).
        for (what, bread, to) in [("goods rise", 1, rises_to), ("goods fall", 2, falls_to)] {
            let mut each = case(
                &name(what),
                vec![(1, 100_000, 0, 1)],
                vec![(0, bread, price)],
                change,
                &[],
                &[1, to],
            );
            each.kinds = kinds(to, "sell");
            cases.push(each);
        }
        // Labour: the household offers 1 hour; the producer can pay (sells out) or has nothing.
        for (what, money, to) in [
            ("labour rise", 100_000, rises_to),
            ("labour fall", 0, falls_to),
        ] {
            let mut each = case(
                &name(what),
                vec![(0, 0, 1, price)],
                vec![(money, 0, 1)],
                change,
                &[],
                &[to, 1],
            );
            each.kinds = if money > 0 {
                kinds(to, "hire")
            } else {
                kinds(to, "x")
            };
            each.kinds.retain(|kind| *kind != "x");
            cases.push(each);
        }
    }
    cases
}

fn special_cases() -> Vec<Case> {
    vec![
        case(
            "a market with no trade still lowers the price",
            vec![(0, 0, 0, 1)],
            vec![(0, 2, 150)],
            5,
            &["reprice"],
            &[1, 143],
        ),
        case(
            "a seller with nothing to offer keeps its price",
            vec![(1, 1000, 0, 80)],
            vec![(0, 0, 150)],
            5,
            &[],
            &[80, 150],
        ),
        case(
            "both markets reprice, each in its own event after its trade",
            vec![(1, 1000, 4, 100)],
            vec![(1000, 3, 200)],
            10,
            &["hire", "reprice", "sell", "reprice"],
            &[110, 180],
        ),
        case(
            "two sellers end the day at different prices, the cheaper one having sold",
            vec![(1, 1000, 0, 1)],
            vec![(0, 1, 10), (0, 1, 20)],
            10,
            &["sell", "reprice"],
            // One loaf wanted: the shop at 10 sells out and rises to 11, the one at 20 falls to 18.
            &[1, 11, 18],
        ),
    ]
}

fn run_case(case: &Case, seed: u64) {
    let manifest = adjusting_manifest(
        (case.change, case.change),
        seed,
        &case.households,
        &case.producers,
    );
    let mut model = Model::start(manifest, &market_modules()).unwrap();
    let ids: Vec<_> = model.world().entity_ids().collect();
    model.step().unwrap();
    let events = model.take_events();
    let what = format!("{} (seed {seed})", case.name);
    let seen: Vec<&str> = kinds(&events, 1)
        .into_iter()
        .filter(|kind| ["hire", "sell", "reprice"].contains(kind))
        .collect();
    let start: Vec<i64> = case
        .households
        .iter()
        .map(|h| h.3)
        .chain(case.producers.iter().map(|p| p.2))
        .collect();
    // A seller offering something whose step is below 1 moves by 0 or 1, so whether a reprice
    // event happens is up to the draw.
    let offers = case
        .households
        .iter()
        .map(|h| h.2)
        .chain(case.producers.iter().map(|p| p.1));
    let may_stay = start.iter().zip(offers).any(|(price, offer)| {
        let product = price * case.change;
        offer > 0 && product < 100 && product % 100 != 0
    });
    let without_reprice = |kinds: &[&str]| -> Vec<String> {
        kinds
            .iter()
            .filter(|kind| !may_stay || **kind != "reprice")
            .map(|kind| kind.to_string())
            .collect()
    };
    assert_eq!(
        without_reprice(&seen),
        without_reprice(&case.kinds),
        "{what}"
    );
    let mut changes = vec![];
    for event in events.iter().filter(|e| e.info.kind == "reprice") {
        assert_eq!(event.info.source, None, "{what}");
        for change in &event.changes {
            let Change::Property {
                entity,
                name,
                before,
                after,
            } = change
            else {
                panic!("{what}: unexpected change {change:?}");
            };
            let at = ids.iter().position(|id| id == entity).unwrap();
            let (Value::Integer(before), Value::Integer(after)) = (before, after) else {
                panic!("{what}: not whole numbers");
            };
            changes.push((at, name.clone(), *before, *after));
        }
    }
    changes.sort();
    let mut expected = vec![];
    for (at, id) in ids.iter().enumerate() {
        let name = if at < case.households.len() {
            "wage"
        } else {
            "price"
        };
        let now = match model.world().property(*id, name) {
            Ok(Value::Integer(n)) => n,
            other => panic!("{what}: {other:?}"),
        };
        {
            // Where price * percent / 100 is not whole, the step may be one more.
            let product = start[at] * case.change;
            let slack = i64::from(product % 100 != 0);
            // A rise may go one higher, a fall one lower.
            let rose = case.after[at] > start[at] || case.name.contains("rise");
            let (low, high) = if rose {
                (case.after[at], case.after[at] + slack)
            } else {
                ((case.after[at] - slack).max(1), case.after[at])
            };
            assert!(
                (low..=high).contains(&now),
                "{what}: entity {at} is {now}, expected {low}..={high}"
            );
            if now != start[at] {
                expected.push((at, name.to_string(), start[at], now));
            }
        }
    }
    assert_eq!(changes, expected, "{what}");
}

#[test]
fn each_seller_moves_its_own_price_by_one_step_in_one_reprice_event_after_its_market() {
    for case in step_cases().iter().chain(&special_cases()) {
        for seed in 0..3 {
            run_case(case, seed);
        }
    }
}

// ---- Rationing draws, with two groups rationed in one market ----

thread_local! {
    static TOTALS: Cell<(i64, i64)> = const { Cell::new((1, 1)) };
    static DRAWN: RefCell<Vec<i64>> = const { RefCell::new(vec![]) };
}

/// Stands in for `adjusting_prices`: only draws twice from the day's stream, below these totals.
fn install_recorder(setup: &mut Setup<'_>) -> Installed {
    let (first, second) = TOTALS.with(Cell::get);
    setup.add_process(daily("goods", "allocation", move |tick| {
        let mut stream = tick.random("rationing");
        let drawn = [
            stream.between(0, first - 1)?,
            stream.between(0, second - 1)?,
        ];
        DRAWN.with(|seen| seen.borrow_mut().extend(drawn));
        Ok(())
    }));
    Ok(())
}

/// For each pair of successive draws `(u1, u2)` below these totals, a seed that draws it on day 1.
fn seeds_by_pair(first: i64, second: i64) -> BTreeMap<(i64, i64), u64> {
    TOTALS.with(|totals| totals.set((first, second)));
    let mut recording = market_modules();
    recording
        .iter_mut()
        .find(|module| module.id == "adjusting_prices")
        .unwrap()
        .install = install_recorder;
    let mut found = BTreeMap::new();
    for seed in 0..20_000 {
        DRAWN.with(|seen| seen.borrow_mut().clear());
        let manifest = adjusting_manifest((0, 0), seed, &[], &[]);
        Model::start(manifest, &recording).unwrap().step().unwrap();
        let (u1, u2) = DRAWN.with(|seen| (seen.borrow()[0], seen.borrow()[1]));
        found.entry((u1, u2)).or_insert(seed);
    }
    assert_eq!(found.len() as i64, first * second, "every pair is drawn");
    found
}

/// Ticket 09's rule: `available` shared among `claims` by one draw `u` below their total.
fn share(claims: &[i64], available: i64, u: i64) -> Vec<i64> {
    let total: i64 = claims.iter().sum();
    let mut before = 0;
    claims
        .iter()
        .map(|claim| {
            let after = before + claim;
            let at = |claimed: i64| {
                (i128::from(claimed) * i128::from(available) + i128::from(u)) / i128::from(total)
            };
            let got = at(after) - at(before);
            before = after;
            got as i64
        })
        .collect()
}

/// The goods market by ticket 11 and 14's rule, for households (wanted, money) and shops
/// (price, bread): what each household bought, what each shop sold, and the total of the side
/// rationed in each group, in order. `draws` gives the `u` of each rationed group, in order.
fn reference(
    households: &[(i64, i64)],
    shops: &[(i64, i64)],
    draws: &[i64],
) -> (Vec<i64>, Vec<i64>, Vec<i64>) {
    let mut cash: Vec<i64> = households.iter().map(|h| h.1).collect();
    let mut left: Vec<i64> = households.iter().map(|h| h.0).collect();
    let mut bought = vec![0; households.len()];
    let mut sold = vec![0; shops.len()];
    let (mut totals, mut next) = (vec![], 0);
    let mut prices: Vec<i64> = shops.iter().map(|s| s.0).collect();
    prices.sort();
    prices.dedup();
    for price in prices {
        let group: Vec<usize> = (0..shops.len())
            .filter(|at| shops[*at].0 == price)
            .collect();
        let mut demands: Vec<i64> = (0..households.len())
            .map(|at| (cash[at] / price).min(left[at]))
            .collect();
        let mut offers: Vec<i64> = group.iter().map(|at| shops[*at].1).collect();
        let (demanded, offered): (i64, i64) = (demands.iter().sum(), offers.iter().sum());
        if demanded > offered {
            totals.push(demanded);
            demands = share(&demands, offered, draws[next]);
            next += 1;
        } else if offered > demanded {
            totals.push(offered);
            offers = share(&offers, demanded, draws[next]);
            next += 1;
        }
        for (at, got) in demands.iter().enumerate() {
            bought[at] += got;
            cash[at] -= got * price;
            left[at] -= got;
        }
        for (at, gave) in group.iter().zip(&offers) {
            sold[*at] += gave;
        }
    }
    (bought, sold, totals)
}

/// Runs day 1 of the goods market for every pair of draws and compares with the rule.
fn check_two_rationed_groups(households: &[(i64, i64)], shops: &[(i64, i64)]) {
    let totals = reference(households, shops, &[0, 0]).2;
    assert_eq!(totals.len(), 2, "this world rations two groups");
    let seeds = seeds_by_pair(totals[0], totals[1]);
    let hh: Vec<(i64, i64, i64, i64)> = households.iter().map(|h| (h.0, h.1, 0, 1)).collect();
    let producers: Vec<(i64, i64, i64)> = shops.iter().map(|s| (0, s.1, s.0)).collect();
    for ((u1, u2), seed) in seeds {
        let (bought, sold, seen) = reference(households, shops, &[u1, u2]);
        assert_eq!(seen, totals, "u ({u1}, {u2})");
        let day = run(adjusting_manifest((0, 0), seed, &hh, &producers));
        let context = format!("u ({u1}, {u2})");
        for (at, household) in households.iter().enumerate() {
            let paid: i64 = (0..shops.len())
                .map(|shop| {
                    let moved = transfers(&day.events, 1, "sell");
                    let id = day.ids[households.len() + shop];
                    let got: i64 = moved
                        .iter()
                        .filter(|t| t.0 == id && t.1 == day.ids[at])
                        .map(|t| t.3)
                        .sum();
                    got * shops[shop].0
                })
                .sum();
            assert_eq!(
                day.stock(at, "bread"),
                bought[at],
                "{context}: household {at}"
            );
            assert_eq!(
                day.money(at),
                household.1 - paid,
                "{context}: household {at}"
            );
        }
        for (at, shop) in shops.iter().enumerate() {
            let position = households.len() + at;
            assert_eq!(
                day.stock(position, "bread"),
                shop.1 - sold[at],
                "{context}: shop {at}"
            );
            assert_eq!(
                day.money(position),
                sold[at] * shop.0,
                "{context}: shop {at}"
            );
        }
        assert_eq!(day.count("sell"), 1, "{context}");
    }
}

#[test]
fn two_demand_rationed_groups_in_one_market_take_two_successive_draws_for_every_pair() {
    // Households want 4 and 2; the shop at 1 holds 3 and the dearer one at 2 holds 2 (created first).
    check_two_rationed_groups(&[(4, 100), (2, 100)], &[(2, 2), (1, 3)]);
}

#[test]
fn a_demand_rationed_group_then_a_supply_rationed_one_take_two_successive_draws_for_every_pair() {
    // Households want 3 and 1; the shop at 1 holds 2, then two shops at 2 hold 5 and 3.
    check_two_rationed_groups(&[(3, 100), (1, 100)], &[(2, 5), (1, 2), (2, 3)]);
}

// ---- The next day ----

fn install_restock(setup: &mut Setup<'_>) -> Installed {
    setup.add_process(daily("restock", "demographics", |tick| {
        if tick.number() == 2 {
            let first = tick
                .entity_ids()
                .find(|id| tick.property(*id, "price").is_ok())
                .unwrap();
            let mut tx = tick.begin("restock", None, &[], &[])?;
            tx.add(first, "bread", 1)?;
            finish(tx)?;
        }
        Ok(())
    }));
    Ok(())
}

#[test]
fn yesterdays_dearer_seller_that_is_now_cheaper_sells_first_whatever_the_id_order() {
    // Day 1: the household wants 1 loaf; the shop at 10 (created first) sells out and rises by
    // 5 to 15, the one at 12 sells nothing and falls by 6 to 6. Day 2 restocks the first shop.
    let mut modules = market_modules();
    modules.push(module("restock", vec![], vec![], vec![], install_restock));
    for seed in 0..5 {
        let mut manifest =
            adjusting_manifest((50, 50), seed, &[(1, 100, 0, 1)], &[(0, 1, 10), (0, 1, 12)]);
        manifest.modules.push(uses("restock"));
        let mut model = Model::start(manifest, &modules).unwrap();
        let ids: Vec<EntityId> = model.world().entity_ids().collect();
        model.step().unwrap();
        let price = |model: &Model, at: usize| model.world().property(ids[at], "price");
        assert_eq!(price(&model, 1), Ok(Value::Integer(15)), "seed {seed}");
        assert_eq!(price(&model, 2), Ok(Value::Integer(6)), "seed {seed}");
        model.take_events();
        model.step().unwrap();
        let events = model.take_events();
        assert_eq!(
            transfers(&events, 2, "sell"),
            [(ids[2], ids[0], "bread".to_string(), 1)],
            "seed {seed}"
        );
    }
}

// ---- Many random worlds ----

/// One seller of a random market: (position, price, offer) and how much it sold.
struct Seller {
    at: usize,
    price: i64,
    offer: i64,
    start_money: i64,
}

/// The smallest and largest step the rounding may give: the whole number below price * percent
/// / 100 or the one above it (0 and 1 below 1; 0 at 0%).
fn step_range(price: i64, percent: i64) -> (i64, i64) {
    let product = i128::from(price) * i128::from(percent);
    let low = (product / 100) as i64;
    (low, low + i64::from(product % 100 > 0))
}

#[test]
fn both_markets_keep_the_rule_and_reprice_over_many_random_worlds() {
    let mut random = Random(0x1234_5678_9ABC_DEF1);
    for round in 0..800 {
        let goods = round % 2 == 0;
        let (households, producers) = (random.below(6) as usize, random.below(6) as usize);
        let percent = [0, 5, 50, 100][random.below(4) as usize];
        let seed = random.below(1_000_000) as u64;
        let hh: Vec<(i64, i64, i64, i64)> = (0..households)
            .map(|_| {
                let (wanted, money, hours, wage) = (
                    random.below(7),
                    random.below(30),
                    random.below(9),
                    1 + random.below(5),
                );
                if goods {
                    (wanted, money, 0, wage)
                } else {
                    (0, money, hours, wage)
                }
            })
            .collect();
        let pr: Vec<(i64, i64, i64)> = (0..producers)
            .map(|_| {
                let (money, bread, price) =
                    (random.below(40), random.below(9), 1 + random.below(5));
                if goods {
                    (money, bread, price)
                } else {
                    (money, 0, price)
                }
            })
            .collect();
        let context = format!("round {round}, {hh:?}, {pr:?}, {percent}%, seed {seed}");
        let day = run(adjusting_manifest((percent, percent), seed, &hh, &pr));
        let kind = if goods { "sell" } else { "hire" };
        let moved = transfers(&day.events, 1, kind);
        let at = |id: EntityId| day.ids.iter().position(|known| *known == id).unwrap();
        let (mut bought, mut sold) = (vec![0; day.ids.len()], vec![0; day.ids.len()]);
        let (mut spent, mut earned) = (vec![0; day.ids.len()], vec![0; day.ids.len()]);
        let price_of = |position: usize| {
            if goods {
                pr[position - households].2
            } else {
                hh[position].3
            }
        };
        for (from, to, _, amount) in &moved {
            let (seller, buyer) = (at(*from), at(*to));
            bought[buyer] += amount;
            sold[seller] += amount;
            spent[buyer] += amount * price_of(seller);
            earned[seller] += amount * price_of(seller);
        }
        // Sellers and buyers: positions, offers, caps.
        let sellers: Vec<Seller> = if goods {
            pr.iter()
                .enumerate()
                .map(|(i, p)| Seller {
                    at: households + i,
                    price: p.2,
                    offer: p.1,
                    start_money: p.0,
                })
                .collect()
        } else {
            hh.iter()
                .enumerate()
                .map(|(i, h)| Seller {
                    at: i,
                    price: h.3,
                    offer: h.2,
                    start_money: h.1,
                })
                .collect()
        };
        let buyers: Vec<(usize, i64, i64)> = if goods {
            hh.iter().enumerate().map(|(i, h)| (i, h.1, h.0)).collect()
        } else {
            pr.iter()
                .enumerate()
                .map(|(i, p)| (households + i, p.0, i64::MAX))
                .collect()
        };
        for (position, money, cap) in &buyers {
            assert!(
                bought[*position] <= *cap,
                "{context}: bought more than wanted"
            );
            assert!(
                spent[*position] <= *money,
                "{context}: spent more than it had"
            );
            assert_eq!(day.money(*position), money - spent[*position], "{context}");
        }
        let mut price_changes = 0;
        for seller in &sellers {
            assert!(
                sold[seller.at] <= seller.offer,
                "{context}: sold more than it held"
            );
            assert_eq!(
                day.money(seller.at),
                seller.start_money + earned[seller.at],
                "{context}"
            );
            // Unsold labour is gone at the end of the day; unsold bread stays.
            if goods {
                assert_eq!(
                    day.stock(seller.at, "bread"),
                    seller.offer - sold[seller.at],
                    "{context}"
                );
            }
            // Cheapest first: nobody dearer sold while a cheaper seller kept something.
            for other in &sellers {
                if sold[seller.at] > 0 && other.price < seller.price {
                    assert_eq!(sold[other.at], other.offer, "{context}: dearer sold first");
                }
            }
            // Sold out rises by a step, kept falls by one but not below 1, nothing offered stays.
            let (low, high) = step_range(seller.price, percent);
            let (lowest, highest) = if seller.offer == 0 {
                (seller.price, seller.price)
            } else if sold[seller.at] == seller.offer {
                (seller.price + low, seller.price + high)
            } else {
                ((seller.price - high).max(1), (seller.price - low).max(1))
            };
            let name = if goods { "price" } else { "wage" };
            let now = day.model.world().property(day.ids[seller.at], name);
            let Ok(Value::Integer(now)) = now else {
                panic!("{context}: {now:?}");
            };
            assert!(
                (lowest..=highest).contains(&now),
                "{context}: price of {} is {now}, not in {lowest}..={highest}",
                seller.at
            );
            price_changes += usize::from(now != seller.price);
        }
        // The other side's prices do not move, as it offers nothing in this world.
        let others = if goods {
            0..households
        } else {
            households..households + producers
        };
        for position in others {
            let name = if goods { "wage" } else { "price" };
            let start = if goods {
                hh[position].3
            } else {
                pr[position - households].2
            };
            assert_eq!(
                day.model.world().property(day.ids[position], name),
                Ok(Value::Integer(start)),
                "{context}"
            );
        }
        // Money is conserved and never negative.
        let total_before: i64 = hh.iter().map(|h| h.1).chain(pr.iter().map(|p| p.0)).sum();
        let total_after: i64 = (0..day.ids.len()).map(|position| day.money(position)).sum();
        assert_eq!(total_before, total_after, "{context}");
        assert!(
            (0..day.ids.len()).all(|position| day.money(position) >= 0),
            "{context}"
        );
        // One event for the trade (if any), then one reprice (if any price moved).
        let seen: Vec<&str> = kinds(&day.events, 1)
            .into_iter()
            .filter(|k| ["hire", "sell", "reprice"].contains(k))
            .collect();
        let mut expected_kinds = vec![];
        if !moved.is_empty() {
            expected_kinds.push(kind);
        }
        if price_changes > 0 {
            expected_kinds.push("reprice");
        }
        assert_eq!(seen, expected_kinds, "{context}");
        for event in day
            .events
            .iter()
            .filter(|e| ["hire", "sell", "reprice"].contains(&e.info.kind.as_str()))
        {
            let allowed = if event.info.kind == "reprice" {
                ["price", "wage"]
            } else {
                ["money", "money"]
            };
            if event.info.kind == "reprice" {
                assert_eq!(event.info.source, None, "{context}");
            }
            let mut set: BTreeMap<EntityId, usize> = BTreeMap::new();
            for change in &event.changes {
                if let Change::Property {
                    entity,
                    name,
                    before,
                    after,
                } = change
                {
                    assert!(allowed.contains(&name.as_str()), "{context}: {name}");
                    assert_ne!(before, after, "{context}: set to its own value");
                    *set.entry(*entity).or_default() += 1;
                }
            }
            assert!(set.values().all(|n| *n == 1), "{context}: {set:?}");
        }
        let elsewhere = day.events.iter().filter(|e| e.info.kind != kind).any(|e| {
            e.changes
                .iter()
                .any(|c| matches!(c, Change::Property { name, .. } if name == "money"))
        });
        assert!(
            !elsewhere,
            "{context}: money moved outside the {kind} event"
        );
    }
}

// ---- Inactive entities and empty days ----

#[test]
fn inactive_entities_take_no_part_and_keep_their_money_and_prices() {
    // Positions: households 0 to 2, producers 3 to 5. 1 and 4 are off from the start; 2 and 5
    // are switched off between the labour market and the goods market. Changes are 50%.
    let households = [(2, 10, 4, 2), (2, 10, 4, 2), (2, 0, 4, 2)];
    let producers = [(8, 5, 3), (8, 5, 3), (8, 5, 3)];
    let manifest = deactivating(
        adjusting_manifest((50, 50), 1, &households, &producers),
        &[1, 4],
        &[2, 5],
    );
    let day = run(manifest);
    let id = |at: usize| day.ids[at];
    assert_eq!(
        transfers(&day.events, 1, "hire"),
        [
            (id(0), id(3), "labour".to_string(), 4),
            (id(2), id(5), "labour".to_string(), 4)
        ]
    );
    assert_eq!(
        transfers(&day.events, 1, "sell"),
        [(id(3), id(0), "bread".to_string(), 2)]
    );
    let money: Vec<i64> = (0..6).map(|at| day.money(at)).collect();
    assert_eq!(money, [12, 10, 8, 6, 8, 0]);
    let bread: Vec<i64> = (0..6).map(|at| day.stock(at, "bread")).collect();
    assert_eq!(bread, [2, 0, 0, 3, 5, 5]);
    let number = |at: usize, name: &str| day.model.world().property(day.ids[at], name);
    // Wages: both who sold their hours rose by 1; the inactive one kept its own.
    assert_eq!(
        [number(0, "wage"), number(1, "wage"), number(2, "wage")],
        [3, 2, 3].map(|n| Ok(Value::Integer(n)))
    );
    // Prices: the active shop kept 3 loaves and fell by a step of 1 or 2; the inactive ones kept theirs.
    assert_eq!(
        [number(4, "price"), number(5, "price")],
        [3, 3].map(|n| Ok(Value::Integer(n)))
    );
    // A step of 1.5 is 1 or 2.
    assert!([Ok(Value::Integer(1)), Ok(Value::Integer(2))].contains(&number(3, "price")));
    assert_eq!((day.count("hire"), day.count("sell")), (1, 1));
    assert_eq!(day.count("reprice"), 2);
}

#[test]
fn a_day_completes_without_producers_households_labour_bread_or_money() {
    type Case = (Vec<(i64, i64, i64, i64)>, Vec<(i64, i64, i64)>, bool, bool);
    let cases: [(&str, Case); 5] = [
        (
            "no producers",
            (vec![(3, 10, 4, 2), (3, 10, 4, 2)], vec![], false, false),
        ),
        (
            "no households",
            (vec![], vec![(10, 5, 2), (10, 5, 2)], false, false),
        ),
        (
            "no labour",
            (vec![(3, 10, 0, 2)], vec![(10, 5, 2)], false, true),
        ),
        (
            "no bread",
            (vec![(3, 10, 4, 2)], vec![(10, 0, 2)], true, false),
        ),
        (
            "no money",
            (vec![(3, 0, 4, 2)], vec![(0, 5, 2)], false, false),
        ),
    ];
    for (name, (households, producers, hire, sell)) in cases {
        let day = run(adjusting_manifest((5, 5), 1, &households, &producers));
        assert_eq!(day.count("hire"), usize::from(hire), "{name}");
        assert_eq!(day.count("sell"), usize::from(sell), "{name}");
        assert_eq!(day.model.tick(), 1, "{name}");
    }
}

// ---- Amounts at the limit ----

/// The most a price can be one step of 27% below the limit: a whole multiple of 100, so the
/// step is exact, and it rises to exactly `MAX`.
const LAST_PRICE: i64 = 7_262_497_666_814_784_100;

#[test]
fn amounts_and_prices_near_the_i64_limit_work_exactly_in_both_markets() {
    assert_eq!(LAST_PRICE + LAST_PRICE / 100 * 27, MAX);
    let number = |day: &Day, at: usize, name: &str| day.model.world().property(day.ids[at], name);
    // Goods: the most loaves at a price of 1 (rising to 2), then a price rising to exactly MAX.
    let day = run(adjusting_manifest(
        (5, 5),
        1,
        &[(MAX, MAX, 0, 1)],
        &[(0, MAX, 1)],
    ));
    assert_eq!((day.money(0), day.money(1)), (0, MAX));
    assert_eq!((day.stock(0, "bread"), day.stock(1, "bread")), (MAX, 0));
    // A step of 0.05 is 0 or 1.
    assert!([Ok(Value::Integer(1)), Ok(Value::Integer(2))].contains(&number(&day, 1, "price")));
    let day = run(adjusting_manifest(
        (27, 27),
        1,
        &[(1, LAST_PRICE, 0, 1)],
        &[(0, 1, LAST_PRICE)],
    ));
    assert_eq!((day.money(0), day.money(1)), (0, LAST_PRICE));
    assert_eq!(number(&day, 1, "price"), Ok(Value::Integer(MAX)));
    // Labour likewise.
    let day = run(adjusting_manifest(
        (5, 5),
        1,
        &[(0, 0, MAX, 1)],
        &[(MAX, 0, 1)],
    ));
    assert_eq!((day.money(0), day.money(1)), (MAX, 0));
    assert_eq!(day.got("hire")[1], MAX);
    assert!([Ok(Value::Integer(1)), Ok(Value::Integer(2))].contains(&number(&day, 0, "wage")));
    let day = run(adjusting_manifest(
        (27, 27),
        1,
        &[(0, 0, 1, LAST_PRICE)],
        &[(LAST_PRICE, 0, 1)],
    ));
    assert_eq!((day.money(0), day.money(1)), (LAST_PRICE, 0));
    assert_eq!(number(&day, 0, "wage"), Ok(Value::Integer(MAX)));
}

/// Each world stops day 1 with a process error, as often as it is stepped, and nothing changes.
fn assert_error_changes_nothing(cases: Vec<(&str, econlab_model::Manifest)>) {
    for (name, manifest) in cases {
        let mut model = Model::start(manifest, &market_modules()).unwrap();
        let ids: Vec<EntityId> = model.world().entity_ids().collect();
        let snapshot = |model: &Model| -> Vec<String> {
            let world = model.world();
            ids.iter()
                .map(|id| {
                    format!(
                        "{:?} {:?} {:?} {:?}",
                        world.property(*id, "money"),
                        world.property(*id, "wage"),
                        world.property(*id, "price"),
                        world.stock(*id, "bread"),
                    )
                })
                .collect()
        };
        let before = snapshot(&model);
        let error = model.step().unwrap_err();
        assert!(
            matches!(error, StepError::Process { tick: 1, .. }),
            "{name}: {error:?}"
        );
        assert_eq!(model.step(), Err(error), "{name}");
        assert_eq!(model.tick(), 0, "{name}");
        assert_eq!(snapshot(&model), before, "{name}: state changed");
        let events = model.take_events();
        assert!(
            events
                .iter()
                .all(|e| !["hire", "sell", "reprice"].contains(&e.info.kind.as_str())),
            "{name}: {events:?}"
        );
    }
}

#[test]
fn receipts_or_total_demand_past_the_i64_limit_stop_the_simulation_and_change_nothing() {
    assert_error_changes_nothing(vec![
        (
            "goods receipts",
            adjusting_manifest((0, 0), 1, &[(1, 2, 0, 1)], &[(MAX, 1, 2)]),
        ),
        (
            "labour receipts",
            adjusting_manifest((0, 0), 1, &[(0, MAX, 1, 1)], &[(1, 0, 1)]),
        ),
        (
            "goods total demand",
            adjusting_manifest(
                (5, 5),
                1,
                &[(MAX, MAX, 0, 1), (MAX, MAX, 0, 1)],
                &[(0, 1, 1)],
            ),
        ),
        (
            "labour total demand",
            adjusting_manifest((5, 5), 1, &[(0, 0, 1, 1)], &[(MAX, 0, 1), (MAX, 0, 1)]),
        ),
    ]);
}

#[test]
fn a_price_rise_past_the_i64_limit_stops_the_simulation_with_an_error_and_the_price_stays() {
    // (name, world, the seller's position and the property holding its price)
    let cases = [
        (
            "goods price rise",
            adjusting_manifest((5, 5), 1, &[(1, MAX, 0, 1)], &[(0, 1, MAX)]),
            (1, "price"),
        ),
        (
            "labour wage rise",
            adjusting_manifest((5, 5), 1, &[(0, 0, 1, MAX)], &[(MAX, 0, 1)]),
            (0, "wage"),
        ),
    ];
    for (name, manifest, (seller, property)) in cases {
        let mut model = Model::start(manifest, &market_modules()).unwrap();
        let id = model.world().entity_ids().nth(seller).unwrap();
        let error = model.step().unwrap_err();
        assert!(
            matches!(error, StepError::Process { tick: 1, .. }),
            "{name}: {error:?}"
        );
        assert_eq!(model.step(), Err(error), "{name}");
        assert_eq!(model.tick(), 0, "{name}");
        assert_eq!(
            model.world().property(id, property),
            Ok(Value::Integer(MAX)),
            "{name}"
        );
        assert!(
            model.take_events().iter().all(|e| e.info.kind != "reprice"),
            "{name}"
        );
    }
}

#[test]
fn a_per_agent_price_change_is_read_from_each_producers_own_property() {
    // Two producers keep unsold bread at price 150, so both lower it; their own steps are 10% and 50%.
    let mut manifest = adjusting_manifest((0, 0), 1, &[(0, 0, 0, 1)], &[(0, 2, 150), (0, 2, 150)]);
    manifest
        .entity_types
        .iter_mut()
        .find(|entity| entity.name == "bakery")
        .unwrap()
        .properties
        .push(econlab_kernel::Property {
            name: "step".to_string(),
            value_type: econlab_kernel::ValueType::Integer {
                min: Some(0),
                max: Some(100),
            },
            optional: false,
            default: Value::Integer(0).into(),
            unit: None,
            mutable: true,
        });
    for (group, step) in manifest.initial[1..].iter_mut().zip([10, 50]) {
        group
            .values
            .push(("step".to_string(), Value::Integer(step).into()));
    }
    let used = manifest
        .modules
        .iter_mut()
        .find(|used| used.id == "adjusting_prices")
        .unwrap();
    for (name, value) in &mut used.parameters {
        if name == "price_change" {
            *value = Value::String("step".to_string());
        }
    }

    let mut model = Model::start(manifest, &market_modules()).unwrap();
    let ids: Vec<_> = model.world().entity_ids().collect();
    model.step().unwrap();

    let price = |id| model.world().property(id, "price").unwrap();
    assert_eq!(price(ids[1]), Value::Integer(135));
    assert_eq!(price(ids[2]), Value::Integer(75));
}

#[test]
fn a_per_agent_wage_change_is_read_from_each_households_own_property() {
    // Two households offer an hour at wage 150 to a producer with no money, so neither is
    // hired and both lower it; their own steps are 10% and 50%.
    let mut manifest =
        adjusting_manifest((0, 0), 1, &[(0, 0, 1, 150), (0, 0, 1, 150)], &[(0, 0, 1)]);
    manifest
        .entity_types
        .iter_mut()
        .find(|entity| entity.name == "household")
        .unwrap()
        .properties
        .push(econlab_kernel::Property {
            name: "step".to_string(),
            value_type: econlab_kernel::ValueType::Integer {
                min: Some(0),
                max: Some(100),
            },
            optional: false,
            default: Value::Integer(0).into(),
            unit: None,
            mutable: true,
        });
    for (group, step) in manifest.initial[..2].iter_mut().zip([10, 50]) {
        group
            .values
            .push(("step".to_string(), Value::Integer(step).into()));
    }
    let used = manifest
        .modules
        .iter_mut()
        .find(|used| used.id == "adjusting_prices")
        .unwrap();
    for (name, value) in &mut used.parameters {
        if name == "wage_change" {
            *value = Value::String("step".to_string());
        }
    }

    let mut model = Model::start(manifest, &market_modules()).unwrap();
    let ids: Vec<_> = model.world().entity_ids().collect();
    model.step().unwrap();

    let wage = |id| model.world().property(id, "wage").unwrap();
    assert_eq!(wage(ids[0]), Value::Integer(135));
    assert_eq!(wage(ids[1]), Value::Integer(75));
}

fn install_retune(setup: &mut Setup<'_>) -> Installed {
    setup.add_process(daily("retune", "demographics", |tick| {
        if tick.number() == 2 {
            let shop = tick
                .entity_ids()
                .find(|id| tick.property(*id, "step").is_ok())
                .unwrap();
            let mut tx = tick.begin("retune", None, &[], &[])?;
            tx.set_property(shop, "step", Value::Integer(50))?;
            finish(tx)?;
        }
        Ok(())
    }));
    Ok(())
}

#[test]
fn a_per_agent_price_change_is_read_when_used_so_a_changed_property_changes_the_next_reprice() {
    // One producer keeps unsold bread at 200: day 1 at its own 10% (to 180), then day 2 begins
    // by setting it to 50%, so day 2 lowers 180 by 90.
    let mut manifest = adjusting_manifest((0, 0), 1, &[(0, 0, 0, 1)], &[(0, 2, 200)]);
    manifest
        .entity_types
        .iter_mut()
        .find(|entity| entity.name == "bakery")
        .unwrap()
        .properties
        .push(econlab_kernel::Property {
            name: "step".to_string(),
            value_type: econlab_kernel::ValueType::Integer {
                min: Some(0),
                max: Some(100),
            },
            optional: false,
            default: Value::Integer(0).into(),
            unit: None,
            mutable: true,
        });
    manifest.initial[1]
        .values
        .push(("step".to_string(), Value::Integer(10).into()));
    manifest.modules.push(uses("retune"));
    let used = manifest
        .modules
        .iter_mut()
        .find(|used| used.id == "adjusting_prices")
        .unwrap();
    for (name, value) in &mut used.parameters {
        if name == "price_change" {
            *value = Value::String("step".to_string());
        }
    }
    let mut modules = market_modules();
    modules.push(module("retune", vec![], vec![], vec![], install_retune));

    let mut model = Model::start(manifest, &modules).unwrap();
    let shop = model.world().entity_ids().nth(1).unwrap();
    model.step().unwrap();
    assert_eq!(
        model.world().property(shop, "price"),
        Ok(Value::Integer(180))
    );
    model.step().unwrap();
    assert_eq!(
        model.world().property(shop, "price"),
        Ok(Value::Integer(90))
    );
}
