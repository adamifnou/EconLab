//! The two markets of `adjusting_prices`: each seller's own price.

use econlab_kernel::{Change, Value};
use econlab_model::Model;

mod common;
use common::{adjusting_manifest, kinds, market_modules, money_of, transfers};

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
        (3, 10, 4, 2),
        (1, 5, 2, 1),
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
    assert_eq!(seen, case.kinds, "{what}");
    let start: Vec<i64> = case
        .households
        .iter()
        .map(|h| h.3)
        .chain(case.producers.iter().map(|p| p.2))
        .collect();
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
            assert_eq!(now, case.after[at], "{what}: entity {at}");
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
