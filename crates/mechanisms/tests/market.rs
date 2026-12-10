//! The two markets of `posted_prices`: shares, payments, edge cases and the village on money.

use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;

use econlab_kernel::{Change, EntityId, Event, StepError, StockFlow, Value};
use econlab_mechanisms::{catalogue, money_village, village};
use econlab_model::{Manifest, Model, Module, Setup};

mod common;
use common::{
    Installed, daily, deactivating, kinds, market_manifest, market_modules, money_of,
    set_parameter, transfers,
};

const MAX: i64 = i64::MAX;

// ---- Running one day of a market world ----

struct Day {
    model: Model,
    ids: Vec<EntityId>,
    events: Vec<Event>,
}

impl Day {
    fn money(&self, at: usize) -> i64 {
        money_of(self.model.world(), self.ids[at])
    }
    fn stock(&self, at: usize, resource: &str) -> i64 {
        self.model.world().stock(self.ids[at], resource).unwrap()
    }
    fn count(&self, kind: &str) -> usize {
        self.events.iter().filter(|e| e.info.kind == kind).count()
    }
    /// What each entity (by position) received in the events of this kind.
    fn got(&self, kind: &str) -> Vec<i64> {
        let moved = transfers(&self.events, 1, kind);
        self.ids
            .iter()
            .map(|id| moved.iter().filter(|t| t.1 == *id).map(|t| t.3).sum())
            .collect()
    }
    /// What each entity (by position) gave in the events of this kind.
    fn gave(&self, kind: &str) -> Vec<i64> {
        let moved = transfers(&self.events, 1, kind);
        self.ids
            .iter()
            .map(|id| moved.iter().filter(|t| t.0 == *id).map(|t| t.3).sum())
            .collect()
    }
}

fn run_with(manifest: Manifest, modules: &[Module]) -> Day {
    let mut model = Model::start(manifest, modules).unwrap();
    let ids = model.world().entity_ids().collect();
    model.step().unwrap();
    let events = model.take_events();
    Day { model, ids, events }
}

fn run(manifest: Manifest) -> Day {
    run_with(manifest, &market_modules())
}

// ---- Finding a seed for each draw `u` ----

thread_local! {
    static SPEC: Cell<(bool, i64)> = const { Cell::new((true, 1)) };
    static DRAWS: RefCell<Vec<i64>> = const { RefCell::new(vec![]) };
}

/// Stands in for posted_prices: shares nothing, only records the day's `u` of one market.
fn install_recorder(setup: &mut Setup<'_>) -> Installed {
    let (goods, total) = SPEC.with(Cell::get);
    let (name, phase) = if goods {
        ("goods", "allocation")
    } else {
        ("labour", "planning")
    };
    setup.add_process(daily(name, phase, move |tick| {
        let u = tick.random("rationing").between(0, total - 1)?;
        DRAWS.with(|seen| seen.borrow_mut().push(u));
        Ok(())
    }));
    Ok(())
}

/// For each `u` below `total`, a seed whose day 1 draws it in this market.
fn seeds_by_u(goods: bool, total: i64) -> Vec<u64> {
    SPEC.with(|spec| spec.set((goods, total)));
    let mut recording = market_modules();
    recording
        .iter_mut()
        .find(|module| module.id == "posted_prices")
        .unwrap()
        .install = install_recorder;
    let mut found: Vec<Option<u64>> = vec![None; total as usize];
    for seed in 0..5000 {
        DRAWS.with(|seen| seen.borrow_mut().clear());
        let manifest = market_manifest(1, 1, seed, &[], &[]);
        Model::start(manifest, &recording).unwrap().step().unwrap();
        let u = DRAWS.with(|seen| seen.borrow()[0]);
        found[u as usize].get_or_insert(seed);
    }
    found
        .into_iter()
        .map(|seed| seed.expect("every u is drawn by some seed"))
        .collect()
}

// ---- Scope 1's examples, for every u ----

#[test]
fn the_household_example_gives_the_shares_and_payments_of_the_ticket_for_every_u() {
    let households = [(5, 20, 0), (3, 4, 0), (2, 1, 0)];
    // 7 loaves for 7 demanded: everyone gets all it asked for.
    for seed in 0..5 {
        let day = run(market_manifest(1, 2, seed, &households, &[(0, 7)]));
        assert_eq!(day.got("sell")[..3], [5, 2, 0]);
        assert_eq!([day.money(0), day.money(1), day.money(2)], [10, 0, 1]);
        assert_eq!(day.money(3), 14);
        assert_eq!(day.stock(3, "bread"), 0);
        assert_eq!(day.count("sell"), 1);
    }
    // 3 loaves: 2, 1, 0 when u is 0 to 5, and 3, 0, 0 when u is 6.
    let seeds = seeds_by_u(true, 7);
    for (u, seed) in seeds.into_iter().enumerate() {
        let shares: [i64; 3] = if u == 6 { [3, 0, 0] } else { [2, 1, 0] };
        let day = run(market_manifest(1, 2, seed, &households, &[(0, 3)]));
        assert_eq!(day.got("sell")[..3], shares, "u {u}");
        let money = [20 - 2 * shares[0], 4 - 2 * shares[1], 1];
        assert_eq!([day.money(0), day.money(1), day.money(2)], money, "u {u}");
        assert_eq!(day.money(3), 6, "u {u}");
        assert_eq!(day.stock(3, "bread"), 0, "u {u}");
        assert_eq!(day.count("sell"), 1);
    }
}

#[test]
fn the_producer_example_gives_the_shares_and_receipts_of_the_ticket_for_every_u() {
    let seeds = seeds_by_u(true, 5);
    for (u, seed) in seeds.into_iter().enumerate() {
        let gave: [i64; 2] = if u < 3 { [2, 2] } else { [3, 1] };
        let day = run(market_manifest(
            1,
            3,
            seed,
            &[(4, 100, 0)],
            &[(0, 3), (0, 2)],
        ));
        assert_eq!(day.gave("sell")[1..], gave, "u {u}");
        assert_eq!(day.got("sell")[0], 4, "u {u}");
        assert_eq!([day.money(1), day.money(2)], [3 * gave[0], 3 * gave[1]]);
        assert_eq!(day.money(0), 88, "u {u}");
        assert_eq!(day.stock(1, "bread"), 3 - gave[0], "u {u}");
        assert_eq!(day.stock(2, "bread"), 2 - gave[1], "u {u}");
    }
}

// ---- The labour market ----

#[test]
fn labour_offered_beyond_what_producers_can_afford_is_shared_in_proportion_to_the_offers() {
    // A wage of 2 and 6 in money buy 3 of the 10 hours offered: exact shares 1.5, 0.9 and 0.6.
    let seeds = seeds_by_u(false, 10);
    for (u, seed) in seeds.into_iter().enumerate() {
        let hired: [i64; 3] = match u {
            0..=4 => [1, 1, 1],
            5 => [2, 0, 1],
            _ => [2, 1, 0],
        };
        let households = [(0, 0, 5), (0, 0, 3), (0, 0, 2)];
        let day = run(market_manifest(2, 1, seed, &households, &[(6, 0)]));
        assert_eq!(day.gave("hire")[..3], hired, "u {u}");
        assert_eq!(day.got("hire")[3], 3, "u {u}");
        let money = hired.map(|hours| 2 * hours);
        assert_eq!([day.money(0), day.money(1), day.money(2)], money, "u {u}");
        assert_eq!(day.money(3), 0, "u {u}");
        assert_eq!(day.count("hire"), 1);
    }
}

#[test]
fn labour_is_all_hired_when_the_producers_can_afford_it_and_leftover_money_is_kept() {
    // 7 buys 3 hours at a wage of 2; only 2 are offered.
    for seed in 0..5 {
        let households = [(0, 0, 1), (0, 0, 1)];
        let day = run(market_manifest(2, 1, seed, &households, &[(7, 0)]));
        assert_eq!(day.gave("hire")[..2], [1, 1]);
        assert_eq!(day.got("hire")[2], 2);
        assert_eq!([day.money(0), day.money(1), day.money(2)], [2, 2, 3]);
    }
    // 5 buys 2 hours at a wage of 2 and 1 is kept, though 4 are offered.
    let day = run(market_manifest(2, 1, 1, &[(0, 0, 4)], &[(5, 0)]));
    assert_eq!(day.got("hire")[1], 2);
    assert_eq!([day.money(0), day.money(1)], [4, 1]);
}

#[test]
fn scarce_labour_is_shared_between_producers_in_proportion_to_what_each_can_afford() {
    // A wage of 3: the producers can afford 6 and 3 hours (keeping 2 and 1), 5 are offered.
    let seeds = seeds_by_u(false, 9);
    for (u, seed) in seeds.into_iter().enumerate() {
        let hired: [i64; 2] = if u < 6 { [3, 2] } else { [4, 1] };
        let households = [(0, 0, 3), (0, 0, 2)];
        let day = run(market_manifest(
            3,
            1,
            seed,
            &households,
            &[(20, 0), (10, 0)],
        ));
        assert_eq!(day.got("hire")[2..], hired, "u {u}");
        assert_eq!(day.gave("hire")[..2], [3, 2], "u {u}");
        assert_eq!([day.money(0), day.money(1)], [9, 6], "u {u}");
        assert_eq!(day.money(2), 20 - 3 * hired[0], "u {u}");
        assert_eq!(day.money(3), 10 - 3 * hired[1], "u {u}");
    }
}

// ---- Scope 3: other prices ----

fn money_village_at(price: i64) -> Manifest {
    let mut manifest = money_village();
    set_parameter(
        &mut manifest,
        "posted_prices",
        "price",
        Value::Integer(price),
    );
    manifest
}

struct Village {
    model: Model,
    households: Vec<EntityId>,
    bakery: EntityId,
}

impl Village {
    fn new(manifest: Manifest) -> Self {
        let model = Model::start(manifest, &catalogue()).unwrap();
        let ids: Vec<EntityId> = model.world().entity_ids().collect();
        let (households, others): (Vec<EntityId>, Vec<EntityId>) = ids
            .iter()
            .partition(|id| model.world().property(**id, "need").is_ok());
        let bakery = others[0];
        Self {
            model,
            households,
            bakery,
        }
    }
    fn money(&self, id: EntityId) -> i64 {
        money_of(self.model.world(), id)
    }
    fn household_money(&self) -> i64 {
        self.households.iter().map(|id| self.money(*id)).sum()
    }
    fn unmet(&self, id: EntityId) -> Value {
        self.model.world().property(id, "unmet").unwrap()
    }
}

#[test]
fn at_a_price_of_3_each_household_is_a_loaf_short_every_day_and_the_bakery_keeps_10_a_day() {
    let mut village = Village::new(money_village_at(3));
    for day in 1..=365_i64 {
        assert_eq!(village.model.step(), Ok(day as u64));
        let world = village.model.world();
        assert_eq!(village.money(village.bakery), 60, "day {day}");
        assert_eq!(village.household_money(), 0, "day {day}");
        for id in &village.households {
            assert_eq!(village.unmet(*id), Value::Integer(1), "day {day}");
            assert_eq!(world.stock(*id, "bread"), Ok(0), "day {day}");
        }
        assert_eq!(
            world.stock(village.bakery, "bread"),
            Ok(10 * day),
            "day {day}"
        );
        assert_eq!(
            world.stock_flow("labour"),
            Ok(StockFlow {
                inflows: 80 * day,
                outflows: 80 * day
            }),
            "day {day}"
        );
        assert_eq!(
            world.stock_flow("bread"),
            Ok(StockFlow {
                inflows: 30 * day,
                outflows: 20 * day
            }),
            "day {day}"
        );
    }
}

#[test]
fn at_a_price_of_1_the_bakery_goes_broke_in_6_days_and_nobody_eats_after() {
    let mut village = Village::new(money_village_at(1));
    let bakery_money = [30, 15, 7, 3, 1, 0];
    for day in 1..=365_usize {
        assert_eq!(village.model.step(), Ok(day as u64));
        let total = village.money(village.bakery) + village.household_money();
        assert_eq!(total, 60, "day {day}");
        if day <= 6 {
            assert_eq!(
                village.money(village.bakery),
                bakery_money[day - 1],
                "day {day}"
            );
        }
        if day >= 6 {
            assert_eq!(village.money(village.bakery), 0, "day {day}");
            assert_eq!(village.household_money(), 60, "day {day}");
            for id in &village.households {
                assert_eq!(village.unmet(*id), Value::Integer(3), "day {day}");
                assert_eq!(village.model.world().stock(*id, "bread"), Ok(0));
            }
        }
        if day >= 7 {
            let events = village.model.take_events();
            let today = kinds(&events, day as u64);
            assert!(
                !today.contains(&"hire") && !today.contains(&"sell"),
                "day {day}: {today:?}"
            );
        }
    }
}

// ---- Properties over many random worlds ----

struct Random(u64);

impl Random {
    fn below(&mut self, n: i64) -> i64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % n as u64) as i64
    }
}

/// Checks one day's market against the ticket's rule. `buyers` and `sellers` are positions.
/// `demands` is what each buyer demands, `offers` what each seller offers.
#[allow(clippy::too_many_arguments)]
fn check_market(
    day: &Day,
    kind: &str,
    price: i64,
    buyers: &[usize],
    sellers: &[usize],
    demands: &[i64],
    offers: &[i64],
    money_before: &[i64],
    context: &str,
) {
    let got = day.got(kind);
    let gave = day.gave(kind);
    let (demanded, offered): (i64, i64) = (demands.iter().sum(), offers.iter().sum());
    let traded = demanded.min(offered);
    let got_total: i64 = buyers.iter().map(|at| got[*at]).sum();
    let gave_total: i64 = sellers.iter().map(|at| gave[*at]).sum();
    assert_eq!((got_total, gave_total), (traded, traded), "{context}");

    // Nobody gets more than it asked for, and the rationed side gets its exact share, rounded.
    for (side, claims, amounts, total) in [
        (buyers, demands, &got, demanded),
        (sellers, offers, &gave, offered),
    ] {
        for (claim, at) in claims.iter().zip(side) {
            let amount = amounts[*at];
            assert!(
                (0..=*claim).contains(&amount),
                "{context}: {amount} of {claim}"
            );
            if total <= traded {
                assert_eq!(amount, *claim, "{context}: the smaller side trades all");
            } else {
                let exact = *claim as i128 * traded as i128;
                let low = exact / total as i128;
                let high = low + i128::from(exact % total as i128 != 0);
                assert!(
                    (low..=high).contains(&(amount as i128)),
                    "{context}: {amount} not {low} or {high}"
                );
            }
        }
    }

    // Everyone pays or is paid exactly price times what it gets or gives; money never falls below 0.
    for at in 0..day.ids.len() {
        let paid = if buyers.contains(&at) { got[at] } else { 0 };
        let earned = if sellers.contains(&at) { gave[at] } else { 0 };
        assert_eq!(
            day.money(at),
            money_before[at] - price * paid + price * earned,
            "{context}: money of {at}"
        );
        assert!(day.money(at) >= 0, "{context}");
    }
    let total_before: i64 = money_before.iter().sum();
    let total_after: i64 = (0..day.ids.len()).map(|at| day.money(at)).sum();
    assert_eq!(total_before, total_after, "{context}: money not conserved");

    // One event holds the transfers and the money, with at most one transfer per participant
    // and one money change per entity.
    let events: Vec<&Event> = day.events.iter().filter(|e| e.info.kind == kind).collect();
    assert_eq!(events.len(), usize::from(traded > 0), "{context}");
    for event in &events {
        let moved = event
            .changes
            .iter()
            .filter(|c| matches!(c, Change::Transferred { .. }))
            .count();
        assert!(
            (1..=buyers.len() + sellers.len()).contains(&moved),
            "{context}: {moved}"
        );
        let mut changed: BTreeMap<EntityId, usize> = BTreeMap::new();
        for change in &event.changes {
            if let Change::Property {
                entity,
                name,
                before,
                after,
            } = change
            {
                assert_eq!(name, "money", "{context}");
                assert_ne!(before, after, "{context}: money set to its own value");
                *changed.entry(*entity).or_default() += 1;
            }
        }
        assert!(!changed.is_empty(), "{context}");
        assert!(changed.values().all(|n| *n == 1), "{context}: {changed:?}");
    }
    // No money moves outside the market's own event.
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

#[test]
fn both_markets_keep_the_rule_over_many_random_worlds() {
    let mut random = Random(0x9E37_79B9_7F4A_7C15);
    for round in 0..600 {
        let (households, producers) = (random.below(6) as usize, random.below(5) as usize);
        let price = 1 + random.below(4);
        let seed = random.below(1_000_000) as u64;
        let goods = round % 2 == 0;
        let hh: Vec<(i64, i64, i64)> = (0..households)
            .map(|_| {
                let (wanted, money, labour) = (random.below(7), random.below(30), random.below(9));
                if goods {
                    (wanted, money, 0)
                } else {
                    (0, money, labour)
                }
            })
            .collect();
        let pr: Vec<(i64, i64)> = (0..producers)
            .map(|_| {
                let (money, bread) = (random.below(40), random.below(9));
                if goods { (money, bread) } else { (money, 0) }
            })
            .collect();
        let context = format!("round {round}, {hh:?}, {pr:?}, price {price}, seed {seed}");
        let day = run(market_manifest(price, price, seed, &hh, &pr));
        let money_before: Vec<i64> = hh
            .iter()
            .map(|h| h.1)
            .chain(pr.iter().map(|p| p.0))
            .collect();
        let hs: Vec<usize> = (0..households).collect();
        let ps: Vec<usize> = (households..households + producers).collect();
        if goods {
            let demands: Vec<i64> = hh.iter().map(|h| h.0.min(h.1 / price)).collect();
            let offers: Vec<i64> = pr.iter().map(|p| p.1).collect();
            check_market(
                &day,
                "sell",
                price,
                &hs,
                &ps,
                &demands,
                &offers,
                &money_before,
                &context,
            );
            assert_eq!(day.count("hire"), 0, "{context}");
        } else {
            let demands: Vec<i64> = pr.iter().map(|p| p.0 / price).collect();
            let offers: Vec<i64> = hh.iter().map(|h| h.2).collect();
            check_market(
                &day,
                "hire",
                price,
                &ps,
                &hs,
                &demands,
                &offers,
                &money_before,
                &context,
            );
            assert_eq!(day.count("sell"), 0, "{context}");
        }
    }
}

// ---- Inactive entities and empty days ----

#[test]
fn inactive_entities_take_no_part_and_keep_their_money_whenever_they_became_inactive() {
    // Positions: households 0 to 2, bakeries 3 to 5. 1 and 4 are off from the start; 2 and 5
    // are switched off between the labour market and the goods market.
    let households = [(2, 10, 4), (2, 10, 4), (2, 0, 4)];
    let producers = [(4, 5), (4, 5), (4, 5)];
    let manifest = deactivating(
        market_manifest(1, 1, 1, &households, &producers),
        &[1, 4],
        &[2, 5],
    );
    let day = run(manifest);
    let id = |at: usize| day.ids[at];
    // Hours: household 0 to bakery 3, household 2 to bakery 5. Then loaves: bakery 3 to household 0.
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
    assert_eq!(money, [12, 10, 4, 2, 4, 0]);
    let bread: Vec<i64> = (0..6).map(|at| day.stock(at, "bread")).collect();
    assert_eq!(bread, [2, 0, 0, 3, 5, 5]);
    assert_eq!(day.count("hire"), 1);
    assert_eq!(day.count("sell"), 1);
}

#[test]
fn a_day_completes_without_producers_households_labour_bread_or_money_and_a_market_that_trades_nothing_records_no_event()
 {
    // (households (wanted, money, labour), producers (money, bread), hire expected, sell expected)
    type Case = (Vec<(i64, i64, i64)>, Vec<(i64, i64)>, bool, bool);
    let cases: [(&str, Case); 5] = [
        (
            "no producers",
            (vec![(3, 10, 4), (3, 10, 4)], vec![], false, false),
        ),
        (
            "no households",
            (vec![], vec![(10, 5), (10, 5)], false, false),
        ),
        ("no labour", (vec![(3, 10, 0)], vec![(10, 5)], false, true)),
        ("no bread", (vec![(3, 10, 4)], vec![(10, 0)], true, false)),
        ("no money", (vec![(3, 0, 4)], vec![(0, 5)], false, false)),
    ];
    for (name, (households, producers, hire, sell)) in cases {
        let day = run(market_manifest(2, 2, 1, &households, &producers));
        assert_eq!(day.count("hire"), usize::from(hire), "{name}");
        assert_eq!(day.count("sell"), usize::from(sell), "{name}");
    }
}

// ---- Amounts at the limit ----

fn process_error(model: &mut Model) -> StepError {
    let error = model.step().unwrap_err();
    assert!(
        matches!(error, StepError::Process { tick: 1, .. }),
        "{error:?}"
    );
    assert_eq!(model.step(), Err(error.clone()));
    error
}

#[test]
fn amounts_near_the_i64_limit_trade_exactly() {
    // Goods: the most there can be, at a price of 1, and the dearest price for one loaf.
    let day = run(market_manifest(1, 1, 1, &[(MAX, MAX, 0)], &[(0, MAX)]));
    assert_eq!((day.money(0), day.money(1)), (0, MAX));
    assert_eq!((day.stock(0, "bread"), day.stock(1, "bread")), (MAX, 0));
    let day = run(market_manifest(1, MAX, 1, &[(1, MAX, 0)], &[(0, 1)]));
    assert_eq!((day.money(0), day.money(1)), (0, MAX));
    assert_eq!((day.stock(0, "bread"), day.stock(1, "bread")), (1, 0));
    // Labour likewise.
    let day = run(market_manifest(1, 1, 1, &[(0, 0, MAX)], &[(MAX, 0)]));
    assert_eq!((day.money(0), day.money(1)), (MAX, 0));
    assert_eq!(day.got("hire")[1], MAX);
    let day = run(market_manifest(MAX, 1, 1, &[(0, 0, 1)], &[(MAX, 0)]));
    assert_eq!((day.money(0), day.money(1)), (MAX, 0));
    assert_eq!(day.got("hire")[1], 1);
}

#[test]
fn a_rationed_share_whose_intermediate_product_exceeds_the_i64_limit_is_exact() {
    // Three claims of 2^61 for 2^62: each gets 2^62 / 3, rounded, and the 2^62 are all handed out.
    let claim = 1_i64 << 61;
    let all = 1_i64 << 62;
    let low = (all as i128 / 3) as i64;
    let day = run(market_manifest(
        1,
        1,
        1,
        &[(claim, claim, 0), (claim, claim, 0), (claim, claim, 0)],
        &[(0, all)],
    ));
    let got = &day.got("sell")[..3];
    assert_eq!(got.iter().sum::<i64>(), all);
    assert!(
        got.iter().all(|share| *share == low || *share == low + 1),
        "{got:?}"
    );
    for (at, share) in got.iter().enumerate() {
        assert_eq!(day.money(at), claim - share);
    }
    assert_eq!(day.money(3), all);

    let day = run(market_manifest(
        1,
        1,
        1,
        &[(0, 0, all)],
        &[(claim, 0), (claim, 0), (claim, 0)],
    ));
    let got = &day.got("hire")[1..];
    assert_eq!(got.iter().sum::<i64>(), all);
    assert!(
        got.iter().all(|share| *share == low || *share == low + 1),
        "{got:?}"
    );
    assert_eq!(day.money(0), all);
}

#[test]
fn a_total_demand_above_the_i64_limit_stops_the_simulation_with_an_error_not_a_panic() {
    let cases = [
        (
            "goods",
            market_manifest(1, 1, 1, &[(MAX, MAX, 0), (MAX, MAX, 0)], &[(0, 1)]),
        ),
        (
            "labour",
            market_manifest(1, 1, 1, &[(0, 0, 1)], &[(MAX, 0), (MAX, 0)]),
        ),
    ];
    for (name, manifest) in cases {
        let mut model = Model::start(manifest, &market_modules()).unwrap();
        process_error(&mut model);
        assert_eq!(model.tick(), 0, "{name}");
        assert_eq!(
            money_of(model.world(), model.world().entity_ids().next().unwrap()),
            if name == "goods" { MAX } else { 0 }
        );
    }
}

#[test]
fn receipts_that_would_exceed_the_i64_limit_stop_the_simulation_and_change_nothing() {
    let cases = [
        // A seller already holding the most gets 2 more.
        ("goods", market_manifest(1, 2, 1, &[(1, 2, 0)], &[(MAX, 1)])),
        (
            "labour",
            market_manifest(1, 1, 1, &[(0, MAX, 1)], &[(1, 0)]),
        ),
        // Three payments of the most: 3 * MAX would wrap to MAX - 2 if multiplied unchecked.
        (
            "three buyers at the dearest price",
            market_manifest(1, MAX, 1, &[(1, MAX, 0); 3], &[(0, 3)]),
        ),
    ];
    for (name, manifest) in cases {
        let mut model = Model::start(manifest, &market_modules()).unwrap();
        let ids: Vec<EntityId> = model.world().entity_ids().collect();
        let before: Vec<i64> = ids.iter().map(|id| money_of(model.world(), *id)).collect();
        process_error(&mut model);
        let after: Vec<i64> = ids.iter().map(|id| money_of(model.world(), *id)).collect();
        assert_eq!(before, after, "{name}");
        assert!(
            model
                .take_events()
                .iter()
                .all(|e| e.info.kind != "hire" && e.info.kind != "sell")
        );
    }
}

// ---- Determinism ----

type Outcome = (Vec<Event>, Vec<(i64, i64, i64)>);

fn outcome(manifest: Manifest) -> Outcome {
    let day = run(manifest);
    let held = (0..day.ids.len())
        .map(|at| {
            (
                day.money(at),
                day.stock(at, "bread"),
                day.stock(at, "labour"),
            )
        })
        .collect();
    (day.events, held)
}

#[test]
fn a_shortage_runs_the_same_for_the_same_seed_and_differently_for_another_in_both_markets() {
    let goods = |seed| market_manifest(1, 2, seed, &[(3, 30, 0); 4], &[(0, 5)]);
    let labour = |seed| {
        market_manifest(
            1,
            1,
            seed,
            &[(0, 0, 3), (0, 0, 5), (0, 0, 7), (0, 0, 6)],
            &[(8, 0)],
        )
    };
    for build in [&goods as &dyn Fn(u64) -> Manifest, &labour] {
        let first = outcome(build(1));
        assert_eq!(outcome(build(1)), first);
        assert!((2..40).any(|seed| outcome(build(seed)) != first));
    }
}

// ---- Switching economies ----

#[test]
fn village_and_money_village_run_on_the_same_catalogue_and_only_the_manifest_differs() {
    assert!(
        catalogue()
            .iter()
            .any(|module| module.id == "posted_prices")
    );
    let listed = |manifest: &Manifest| -> Vec<String> {
        manifest
            .modules
            .iter()
            .map(|used| used.id.clone())
            .collect()
    };
    assert_eq!(
        listed(&village()),
        ["subsistence", "recipe", "administrative_allocation"]
    );
    assert_eq!(
        listed(&money_village()),
        ["subsistence", "fixed_money", "recipe", "posted_prices"]
    );

    let modules = catalogue();
    let mut plain = Model::start(village(), &modules).unwrap();
    let mut paid = Model::start(money_village(), &modules).unwrap();
    let ids: Vec<EntityId> = plain.world().entity_ids().collect();
    let (households, bakery) = (&ids[..10], ids[10]);
    for day in 1..=365_i64 {
        assert_eq!(plain.step(), Ok(day as u64));
        assert_eq!(paid.step(), Ok(day as u64));
        common::assert_village_day(plain.world(), bakery, households, day);
        // Without money the bakery piles up the loaves nobody needs; with it, it sells them all.
        assert_eq!(plain.world().stock(bakery, "bread"), Ok(10 * day));
        assert_eq!(paid.world().stock(bakery, "bread"), Ok(0));
    }
}
