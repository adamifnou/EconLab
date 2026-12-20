//! The module `double_auction`: zero-intelligence traders in one period per tick.

use econlab_kernel::{Event, Value};
use econlab_mechanisms::catalogue;
use econlab_model::Model;

mod common;
use common::double_auction::{buyers, manifest, sellers};
use common::of_type;

fn number(model: &Model, id: econlab_kernel::EntityId, name: &str) -> i64 {
    match model.world().property(id, name) {
        Ok(Value::Integer(n)) => n,
        other => panic!("{other:?}"),
    }
}

#[test]
fn a_2x2_unconstrained_market_with_both_bounds_at_100_matches_the_hand_table() {
    // Buyers' values 150 and 120, sellers' costs 50 and 80; every trade is at 100.
    let groups = [
        buyers(1, "150", 1000),
        buyers(1, "120", 1000),
        sellers(1, "50", 0),
        sellers(1, "80", 0),
    ];
    let mut model = Model::start(
        manifest(&groups, "zi_unconstrained", 100, 100),
        &catalogue(),
    )
    .expect("double_auction starts");
    let buyer_ids = of_type(model.world(), "buyer");
    let seller_ids = of_type(model.world(), "seller");

    model.step().expect("one period runs");
    let events: Vec<Event> = model.take_events();

    let trades = events.iter().filter(|e| e.info.kind == "trade").count();
    assert_eq!(trades, 2);
    // Surplus: value - 100 for buyers, 100 - cost for sellers.
    let surplus = |ids: &[econlab_kernel::EntityId]| -> Vec<i64> {
        ids.iter()
            .map(|id| number(&model, *id, "surplus"))
            .collect()
    };
    assert_eq!(surplus(&buyer_ids), [50, 20]);
    assert_eq!(surplus(&seller_ids), [50, 20]);
    for id in &buyer_ids {
        assert_eq!(number(&model, *id, "money"), 900);
    }
    for id in &seller_ids {
        assert_eq!(number(&model, *id, "money"), 100);
    }
    for id in buyer_ids.iter().chain(&seller_ids) {
        assert_eq!(model.world().stock(*id, "units"), Ok(0));
    }
}

// ---- behaviours 2 to 11 ----

use common::double_auction::{
    limits_of, one_tick, paper_market, rows, run_ticks, trades, with_parameter,
};
use econlab_kernel::{Change, EntityId};

fn start(
    groups: &[common::double_auction::Traders],
    rule: &str,
    low: i64,
    high: i64,
    seed: u64,
) -> Model {
    let mut manifest = manifest(groups, rule, low, high);
    manifest.seed = seed;
    Model::start(manifest, &catalogue()).expect("double_auction starts")
}

fn all_money(model: &Model) -> i64 {
    model
        .world()
        .entity_ids()
        .map(|id| number(model, id, "money"))
        .sum()
}

#[test]
fn a_2x2_constrained_market_where_one_pair_can_trade_gives_that_trade_every_period() {
    let groups = [
        buyers(1, "150", 1_000_000),
        buyers(1, "40", 1_000_000),
        sellers(1, "50", 0),
        sellers(1, "160", 0),
    ];
    for seed in 1..=5 {
        let mut model = start(&groups, "zi_constrained", 1, 200, seed);
        let buyer_ids = of_type(model.world(), "buyer");
        let seller_ids = of_type(model.world(), "seller");
        for _ in 0..50 {
            let events = one_tick(&mut model).unwrap();
            let found = trades(&events);
            assert_eq!(found.len(), 1);
            let price = found[0].price;
            assert_eq!(
                (found[0].buyer, found[0].seller),
                (buyer_ids[0], seller_ids[0])
            );
            assert!((50..=150).contains(&price), "price {price}");
            assert_eq!(number(&model, buyer_ids[0], "surplus"), 150 - price);
            assert_eq!(number(&model, seller_ids[0], "surplus"), price - 50);
            assert_eq!(number(&model, buyer_ids[1], "surplus"), 0);
            assert_eq!(number(&model, seller_ids[1], "surplus"), 0);
            // The 160-cost seller never sells: the close must remove its unsold unit.
            for id in buyer_ids.iter().chain(&seller_ids) {
                assert_eq!(model.world().stock(*id, "units"), Ok(0));
            }
        }
    }
}

#[test]
fn money_and_units_are_conserved_every_tick_and_units_are_re_endowed() {
    let mut model = start(&paper_market(3), "zi_unconstrained", 1, 200, 7);
    let sellers = of_type(model.world(), "seller");
    let total = all_money(&model);
    for tick in 1..=20 {
        let events = one_tick(&mut model).unwrap();
        assert_eq!(all_money(&model), total);
        for event in &events {
            let net: i64 = event
                .changes
                .iter()
                .map(|change| match change {
                    Change::Property {
                        name,
                        before: Value::Integer(before),
                        after: Value::Integer(after),
                        ..
                    } if name == "money" => after - before,
                    _ => 0,
                })
                .sum();
            assert_eq!(net, 0, "{}", event.info.kind);
        }
        // Each seller was given its full count (3) at the open.
        for seller in &sellers {
            let added: i64 = events
                .iter()
                .flat_map(|event| &event.changes)
                .map(|change| match change {
                    Change::Added {
                        entity,
                        resource,
                        amount,
                    } if entity == seller && resource == "units" => *amount,
                    _ => 0,
                })
                .sum();
            assert_eq!(added, 3);
        }
        let flow = model.world().stock_flow("units").unwrap();
        assert_eq!(flow.inflows, 18 * tick);
        assert_eq!(flow.inflows, flow.outflows);
        for id in model.world().entity_ids() {
            assert_eq!(model.world().stock(id, "units"), Ok(0));
        }
    }
}

#[test]
fn constrained_traders_never_trade_at_a_loss_over_10000_periods_but_unconstrained_can() {
    let mut model = start(&paper_market(1), "zi_constrained", 1, 200, 11);
    let limits = limits_of(&model);
    let mut losses = 0;
    for _ in 0..10_000 {
        let events = one_tick(&mut model).unwrap();
        for row in rows(&limits, &trades(&events)) {
            if row.price > row.value || row.price < row.cost {
                losses += 1;
            }
        }
    }
    assert_eq!(losses, 0);
    let mut model = start(&paper_market(1), "zi_unconstrained", 1, 200, 11);
    let mut loss_seen = false;
    for _ in 0..200 {
        let events = one_tick(&mut model).unwrap();
        loss_seen |= rows(&limits, &trades(&events))
            .iter()
            .any(|row| row.price > row.value || row.price < row.cost);
    }
    assert!(loss_seen);
}

#[test]
fn every_trade_price_lies_within_its_rules_range() {
    // Orders are not events, so trade prices (the standing orders) are the observable seam.
    let groups = [
        buyers(3, "140 120 100", 100_000),
        sellers(3, "60 80 100", 0),
    ];
    let mut model = start(&groups, "zi_unconstrained", 90, 110, 3);
    let found = trades(&run_ticks(&mut model, 200));
    assert!(found.len() > 100);
    assert!(found.iter().all(|t| (90..=110).contains(&t.price)));
    assert!(found.iter().any(|t| t.price != found[0].price));

    let groups = [buyers(2, "100 95", 100_000), sellers(2, "92 97", 0)];
    let mut model = start(&groups, "zi_constrained", 90, 100, 3);
    let limits = limits_of(&model);
    let found = trades(&run_ticks(&mut model, 300));
    assert!(found.len() > 100);
    for row in rows(&limits, &found) {
        assert!(row.price >= row.cost.max(90) && row.price <= row.value.min(100));
    }
}

/// The smallest and largest counts whose tails each hold at most `tail` of Binomial(n, p).
fn binomial_interval(n: usize, p: f64, tail: f64) -> (usize, usize) {
    let mut ln_fact = vec![0.0_f64; n + 1];
    for i in 1..=n {
        ln_fact[i] = ln_fact[i - 1] + (i as f64).ln();
    }
    let pmf = |k: usize| {
        (ln_fact[n] - ln_fact[k] - ln_fact[n - k]
            + k as f64 * p.ln()
            + (n - k) as f64 * (1.0 - p).ln())
        .exp()
    };
    let (mut low, mut below) = (0, 0.0);
    while below + pmf(low) <= tail {
        below += pmf(low);
        low += 1;
    }
    let (mut high, mut above) = (n, 0.0);
    while above + pmf(high) <= tail {
        above += pmf(high);
        high -= 1;
    }
    (low, high)
}

#[test]
fn each_traders_selection_frequency_lies_within_its_999_binomial_interval() {
    // Trades are the observable proxy for draws; side balance is covered by the A2/A11 chain test.
    // Equal bounds: the first buyer and first seller drawn after each trade make the next one.
    // A thousand units each and a cap keep every trader live all period.
    let many: &'static str = Box::leak(vec!["100"; 1000].join(" ").into_boxed_str());
    let groups = [buyers(6, many, 1_000_000_000), sellers(6, many, 0)];
    let mut manifest = manifest(&groups, "zi_unconstrained", 100, 100);
    manifest.seed = 5;
    with_parameter(&mut manifest, "cap", Value::Integer(300));
    let mut model = Model::start(manifest, &catalogue()).unwrap();
    let found = trades(&run_ticks(&mut model, 60));
    let total = found.len();
    assert!(total > 1000, "{total}");
    let (low, high) = binomial_interval(total, 1.0 / 6.0, 0.0005);
    for side in [
        of_type(model.world(), "buyer"),
        of_type(model.world(), "seller"),
    ] {
        let is_buyer = side[0] == of_type(model.world(), "buyer")[0];
        for id in side {
            let count = found
                .iter()
                .filter(|t| {
                    if is_buyer {
                        t.buyer == id
                    } else {
                        t.seller == id
                    }
                })
                .count();
            assert!(
                (low..=high).contains(&count),
                "{count} not in {low}..={high} of {total}"
            );
        }
    }
}

#[test]
fn the_papers_five_markets_realise_the_surplus_and_trade_counts_of_check_b() {
    let expected = [(918, 36), (918, 36), (198, 18), (366, 30), (468, 36)];
    for (index, (surplus, count)) in expected.into_iter().enumerate() {
        let mut model = start(
            &paper_market(index as u32 + 1),
            "zi_unconstrained",
            1,
            200,
            2,
        );
        let events = one_tick(&mut model).unwrap();
        assert_eq!(trades(&events).len(), count, "market {}", index + 1);
        let total: i64 = model
            .world()
            .entity_ids()
            .map(|id| number(&model, id, "surplus"))
            .sum();
        assert_eq!(total, surplus, "market {}", index + 1);
    }
}

#[test]
fn the_same_seed_gives_the_same_events_and_a_different_seed_does_not() {
    let run = |seed| {
        let mut model = start(&paper_market(3), "zi_unconstrained", 1, 200, seed);
        let events = run_ticks(&mut model, 5);
        (events, model.summary())
    };
    assert_eq!(run(9), run(9));
    assert_ne!(run(9).0, run(10).0);
}

#[test]
fn a_period_ended_by_the_cap_closes_with_a_cap_event_and_others_with_close() {
    let kinds =
        |events: &[Event], kind: &str| events.iter().filter(|e| e.info.kind == kind).count();
    let mut manifest = manifest(&paper_market(1), "zi_unconstrained", 1, 200);
    with_parameter(&mut manifest, "cap", Value::Integer(3));
    let mut model = Model::start(manifest, &catalogue()).unwrap();
    for _ in 0..5 {
        let events = one_tick(&mut model).unwrap();
        assert_eq!((kinds(&events, "cap"), kinds(&events, "close")), (1, 0));
        assert!(kinds(&events, "trade") <= 1);
    }
    let mut model = start(&paper_market(1), "zi_unconstrained", 1, 200, 1);
    for _ in 0..5 {
        let events = one_tick(&mut model).unwrap();
        assert_eq!((kinds(&events, "cap"), kinds(&events, "close")), (0, 1));
    }
}

#[test]
fn bad_configuration_is_refused_at_install() {
    let base = |groups: &[common::double_auction::Traders], rule, low, high| {
        manifest(groups, rule, low, high)
    };
    let ok = [buyers(1, "150", 1_000_000), sellers(1, "50", 0)];
    let refused = |m: econlab_model::Manifest, what: &str, fragment: &str| {
        let error = Model::start(m, &catalogue())
            .err()
            .unwrap_or_else(|| panic!("{what} was accepted"))
            .to_string();
        assert!(error.contains(fragment), "{what}: {error}");
    };
    assert!(Model::start(base(&ok, "zi_constrained", 1, 200), &catalogue()).is_ok());
    for bad in ["10,20", "1  2", "-5", "x"] {
        let groups = [buyers(1, bad, 1000), sellers(1, "50", 0)];
        refused(
            base(&groups, "zi_unconstrained", 1, 200),
            bad,
            "not whole numbers",
        );
        let groups = [buyers(1, "150", 1_000_000), sellers(1, bad, 0)];
        refused(
            base(&groups, "zi_unconstrained", 1, 200),
            bad,
            "not whole numbers",
        );
    }
    let outside = [buyers(1, "250", 1000), sellers(1, "50", 0)];
    refused(
        base(&outside, "zi_constrained", 1, 200),
        "limit outside bounds",
        "outside the price bounds",
    );
    assert!(Model::start(base(&outside, "zi_unconstrained", 1, 200), &catalogue()).is_ok());
    refused(
        base(&ok, "zi_constrained", 150, 100),
        "lowest above highest",
        "above highest",
    );
    let mut m = base(&ok, "zi_constrained", 1, 200);
    with_parameter(&mut m, "seller", Value::String("buyer".to_string()));
    refused(m, "same type for both sides", "both name type");
    let mut m = base(&ok, "zi_constrained", 1, 200);
    m.entity_types[0].properties[1].mutable = true;
    refused(m, "mutable limits", "is mutable");
    let mut m = base(&ok, "zi_constrained", 1, 200);
    m.entity_types[0].properties[2].value_type = econlab_kernel::ValueType::Integer {
        min: Some(0),
        max: None,
    };
    refused(m, "bounded surplus", "has a bound");
    let mut m = base(&ok, "zi_constrained", 1, 200);
    m.resources[0].transferable = false;
    refused(m, "non-transferable units", "not transferable");
}

#[test]
fn a_buyer_who_cannot_pay_stops_the_run() {
    let groups = [buyers(1, "100", 50), sellers(1, "100", 0)];
    let mut model = start(&groups, "zi_unconstrained", 100, 100, 1);
    let buyer: EntityId = of_type(model.world(), "buyer")[0];
    let seller: EntityId = of_type(model.world(), "seller")[0];
    let error = one_tick(&mut model).expect_err("the buyer cannot pay");
    assert!(error.contains("outside the property's minimum"), "{error}");
    assert_eq!(number(&model, buyer, "money"), 50);
    assert_eq!(number(&model, seller, "money"), 0);
    assert_eq!(model.world().stock(buyer, "units"), Ok(0));
}

#[test]
fn a_crossing_trades_at_the_standing_price_and_an_order_must_improve_the_standing_one() {
    // One buyer and two sellers, one unit each, ZI-U on 1..2; each step draws the buyer with
    // probability 1/3 and a seller 2/3, and the order 1 or 2 with probability 1/2. The period
    // ends at the first trade. With the improvement rule (A2) and the standing price (A11),
    // P(price = 2) = 1/3: from the empty book, 1/6 * 1/3 + 1/6 * 1 + 1/3 * 0 + 1/3 * 1/3 = 1/3
    // (bid 2 first: always price 2; ask 1 first: 0; bid 1 then ask 2: 1/3; ...). The new
    // order's price would give 87/180 and no improvement rule 5/12.
    let groups = [buyers(1, "1", 1_000_000), sellers(2, "1", 0)];
    let mut model = start(&groups, "zi_unconstrained", 1, 2, 17);
    let found = trades(&run_ticks(&mut model, 4000));
    assert_eq!(found.len(), 4000);
    let at_two = found.iter().filter(|t| t.price == 2).count();
    let (low, high) = binomial_interval(4000, 1.0 / 3.0, 0.0005);
    assert!(
        (low..=high).contains(&at_two),
        "{at_two} not in {low}..={high}"
    );
}

#[test]
fn zi_constrained_ignore_draws_over_the_whole_range_yet_never_trades_at_a_loss() {
    let prices = |rule: &str, periods: u32| {
        let mut model = start(&paper_market(1), rule, 1, 200, 11);
        let limits = limits_of(&model);
        let events = run_ticks(&mut model, periods);
        let rows = rows(&limits, &trades(&events));
        let losses = rows
            .iter()
            .filter(|row| row.price > row.value || row.price < row.cost)
            .count();
        (losses, rows.iter().map(|row| row.price).collect::<Vec<_>>())
    };
    let (losses, ignoring) = prices("zi_constrained_ignore", 2_000);
    assert_eq!(losses, 0);
    assert!(!ignoring.is_empty());
    // Out-of-range orders are drawn and ignored, so the random stream differs from zi_constrained's.
    let (_, constrained) = prices("zi_constrained", 2_000);
    assert_ne!(ignoring, constrained);
}

#[test]
fn zi_constrained_ignore_wastes_the_turn_of_an_invalid_order_so_it_hits_a_small_cap_more_often() {
    // One buyer, one seller, value = cost = 1, bounds 1..2, cap 2. A period trades within two turns
    // only if one buyer turn and one seller turn come (probability 1/2) and the pair crosses:
    //   zi_constrained: the bid is always 1; the ask crosses when it is 1 (1/2). Trade 1/4, cap 3/4.
    //   zi_constrained_ignore: the bid is drawn over 1..2 and ignored when 2 (valid 1/2); the ask is
    //   always valid. Trade 1/8, cap 7/8. Clamping or redrawing the invalid bid would give 3/4 again.
    // Over 2,000 periods the cap counts are about 1500 (sd 19) and 1750 (sd 15); the line at 1625
    // is more than 6 sd from both.
    let caps = |rule: &str| {
        let mut manifest = manifest(&[buyers(1, "1", 1_000_000), sellers(1, "1", 0)], rule, 1, 2);
        with_parameter(&mut manifest, "cap", Value::Integer(2));
        manifest.seed = 5;
        let mut model = Model::start(manifest, &catalogue()).unwrap();
        run_ticks(&mut model, 2_000)
            .iter()
            .filter(|event| event.info.kind == "cap")
            .count()
    };
    assert!(caps("zi_constrained") < 1625);
    assert!(caps("zi_constrained_ignore") > 1625);
}
