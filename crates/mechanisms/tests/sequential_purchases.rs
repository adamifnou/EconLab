//! Sequential daily purchases on `adjusting_prices` (ticket 63, protocol 8.3 rows A2, N4, S7).

use econlab_kernel::{Property, Value, ValueType};
use econlab_model::{EntityGroup, Manifest, ManifestError, Model};

mod common;
use common::{adjusting_manifest, market_modules, set_parameter};

fn text(value: &str) -> Value {
    Value::String(value.to_string())
}

/// One household (id 0, 100 money, `wanted` 0) with a `plan` of `plan` goods, knowing three
/// bakeries (ids 1, 2, 3) holding `stocks` loaves at price 5 each, through links. The mode is
/// on: `visits` 3, `stop_percent` `stop`, the plan per day.
fn shopping(plan: i64, stocks: [i64; 3], stop: i64, seed: u64, mode: bool) -> Manifest {
    let producers: Vec<_> = stocks.iter().map(|bread| (0, *bread, 5)).collect();
    let mut manifest = adjusting_manifest((0, 0), seed, &[(0, 100, 0, 1)], &producers);
    manifest.entity_types.push(econlab_kernel::EntityType {
        name: "link".to_string(),
        version: 1,
        properties: ["buyer", "seller"]
            .map(|name| Property {
                name: name.to_string(),
                value_type: ValueType::Reference,
                optional: true,
                default: Value::Null.into(),
                unit: None,
                mutable: true,
            })
            .to_vec(),
    });
    let household = manifest
        .entity_types
        .iter_mut()
        .find(|entity| entity.name == "household")
        .unwrap();
    household.properties.push(Property {
        name: "plan".to_string(),
        value_type: ValueType::Integer {
            min: Some(0),
            max: None,
        },
        optional: false,
        default: Value::Integer(0).into(),
        unit: None,
        mutable: true,
    });
    manifest.initial[0]
        .values
        .push(("plan".to_string(), Value::Integer(plan).into()));
    for seller in 1..=3 {
        manifest.initial.push(EntityGroup {
            entity_type: "link".to_string(),
            count: 1,
            values: vec![
                (
                    "buyer".to_string(),
                    Value::Reference(common::population::id(0)).into(),
                ),
                (
                    "seller".to_string(),
                    Value::Reference(common::population::id(seller)).into(),
                ),
            ],
            stocks: vec![],
        });
    }
    let used = "adjusting_prices";
    set_parameter(&mut manifest, used, "link", text("link"));
    set_parameter(&mut manifest, used, "known", Value::Integer(3));
    // Nobody may switch sellers, so the three links stay.
    set_parameter(&mut manifest, used, "switch_ppm", Value::Integer(1_000_000));
    if mode {
        set_parameter(&mut manifest, used, "visits", Value::Integer(3));
        set_parameter(&mut manifest, used, "plan", text("plan"));
        set_parameter(&mut manifest, used, "plan_period", text("day"));
        set_parameter(&mut manifest, used, "stop_percent", Value::Integer(stop));
    }
    manifest
}

#[test]
fn a_buyer_with_plan_10_visiting_stocks_4_4_10_in_turn_gets_4_4_2_and_stops() {
    // The fixture is sound without the mode: the same world starts and steps.
    let mut model =
        Model::start(shopping(10, [4, 4, 10], 95, 0, false), &market_modules()).unwrap();
    model.step().unwrap();

    // The visit order of one buyer is a keyed shuffle of its three links, so it cannot be set
    // by the manifest. Each seed gives one order, seen in what the sellers have left: with
    // stocks (a, b, c) = (4, 4, 10), the order a, b, c or b, a, c leaves (0, 0, 8); a, c, b
    // takes 4 then 6 and leaves (0, 4, 4); b, c, a leaves (4, 0, 4); c first takes all 10 and
    // leaves (4, 4, 0). Whatever the order, the buyer ends with 10 goods and pays 5 each.
    let possible = [[0, 0, 8], [0, 4, 4], [4, 0, 4], [4, 4, 0]];
    let mut stopped_after_three = 0;
    for seed in 0..24 {
        let mut model =
            Model::start(shopping(10, [4, 4, 10], 95, seed, true), &market_modules()).unwrap();
        model.step().unwrap();
        let world = model.world();
        let left: Vec<i64> = (1..=3)
            .map(|at| world.stock(common::population::id(at), "bread").unwrap())
            .collect();
        let buyer = common::population::id(0);
        assert!(
            possible.contains(&[left[0], left[1], left[2]]),
            "seed {seed}: {left:?}"
        );
        assert_eq!(world.stock(buyer, "bread"), Ok(10), "seed {seed}");
        assert_eq!(common::money_of(world, buyer), 50, "seed {seed}");
        if left == [0, 0, 8] {
            stopped_after_three += 1;
        }
    }
    // The order 4, 4, 10 (a, b before c) comes up for a third of the seeds: at least one of 24.
    assert!(stopped_after_three > 0, "no seed visited the 10 last");
}

#[test]
fn at_95_percent_of_plan_20_a_buyer_with_19_stops_and_one_with_18_visits_the_next_seller() {
    // Two sellers hold `first` each and a third holds nothing; the order is a keyed shuffle, so
    // the test holds for every order. 19 of 20 is 95%: stop, the buyer keeps 19 and pays 95.
    // 18 of 20 is 90%: the buyer goes on, takes 2 more from the next seller holding any, and
    // ends with 20 for 100.
    for (first, goods) in [(19, 19), (18, 20)] {
        for seed in 0..8 {
            let mut model = Model::start(
                shopping(20, [first, first, 0], 95, seed, true),
                &market_modules(),
            )
            .unwrap();
            model.step().unwrap();
            let world = model.world();
            let buyer = common::population::id(0);
            let row = format!("{first} each, seed {seed}");
            assert_eq!(world.stock(buyer, "bread"), Ok(goods), "{row}");
            assert_eq!(common::money_of(world, buyer), 100 - 5 * goods, "{row}");
        }
    }
}

#[test]
fn a_buyer_visits_at_most_n_of_its_known_sellers_even_when_none_meets_the_plan() {
    // Three sellers hold 1 each against a plan of 10: with n = 2 the buyer buys from two of
    // them, whichever the shuffle puts first, and one seller keeps its loaf.
    for seed in 0..8 {
        let mut manifest = shopping(10, [1, 1, 1], 95, seed, true);
        set_parameter(
            &mut manifest,
            "adjusting_prices",
            "visits",
            Value::Integer(2),
        );
        let mut model = Model::start(manifest, &market_modules()).unwrap();
        model.step().unwrap();
        let world = model.world();
        let buyer = common::population::id(0);
        let left: i64 = (1..=3)
            .map(|at| world.stock(common::population::id(at), "bread").unwrap())
            .sum();
        assert_eq!(world.stock(buyer, "bread"), Ok(2), "seed {seed}");
        assert_eq!(left, 1, "seed {seed}");
        assert_eq!(common::money_of(world, buyer), 90, "seed {seed}");
    }
}

/// `shopping` with the buyer holding 15 (price 5: it can afford 3), one visit a day, and a
/// whole-number bakery property `asked`; `record` names it as `requested`.
fn asking(stocks: [i64; 3], seed: u64, record: bool) -> Manifest {
    let mut manifest = shopping(10, stocks, 95, seed, true);
    set_parameter(
        &mut manifest,
        "adjusting_prices",
        "visits",
        Value::Integer(1),
    );
    manifest.initial[0]
        .values
        .retain(|(name, _)| name != "money");
    manifest.initial[0]
        .values
        .push(("money".to_string(), Value::Integer(15).into()));
    manifest
        .entity_types
        .iter_mut()
        .find(|entity| entity.name == "bakery")
        .unwrap()
        .properties
        .push(Property {
            name: "asked".to_string(),
            value_type: ValueType::Integer {
                min: Some(0),
                max: None,
            },
            optional: false,
            default: Value::Integer(0).into(),
            unit: None,
            mutable: true,
        });
    if record {
        set_parameter(
            &mut manifest,
            "adjusting_prices",
            "requested",
            text("asked"),
        );
    }
    manifest
}

fn asked(model: &Model) -> Vec<i64> {
    (1..=3)
        .map(|at| common::number(model.world(), common::population::id(at), "asked"))
        .collect()
}

#[test]
fn requested_records_what_the_buyer_could_afford_to_ask_unmet_included_and_is_overwritten() {
    for seed in 0..8 {
        // The fixture runs without the record.
        let mut plain = Model::start(asking([1, 1, 1], seed, false), &market_modules()).unwrap();
        plain.step().unwrap();

        // Money for 3 units, plan 10: it asks 3 of the one seller it visits. Where that seller
        // holds 1 it gets 1; where it holds 5 it gets 3. The others are not visited: 0.
        for (stocks, got) in [([1, 1, 1], 1), ([5, 5, 5], 3)] {
            let mut model = Model::start(asking(stocks, seed, true), &market_modules()).unwrap();
            model.step().unwrap();
            let mut found = asked(&model);
            found.sort();
            assert_eq!(found, [0, 0, 3], "stocks {stocks:?}, seed {seed}");
            let buyer = common::population::id(0);
            assert_eq!(model.world().stock(buyer, "bread"), Ok(got), "seed {seed}");
            assert_eq!(common::money_of(model.world(), buyer), 15 - 5 * got);

            // Day 2: it now holds 15 - 5 * got, and asks min(10, that / 5) of one seller; the
            // day-1 record is overwritten, so the three always add up to that.
            model.step().unwrap();
            assert_eq!(
                asked(&model).iter().sum::<i64>(),
                3 - got,
                "stocks {stocks:?}, seed {seed}, day 2"
            );
        }
    }
}

/// `asking` with a whole-number link property `short`; `record` names it as `shortfall`.
fn falling_short(stocks: [i64; 3], seed: u64, record: bool) -> Manifest {
    let mut manifest = asking(stocks, seed, false);
    manifest
        .entity_types
        .iter_mut()
        .find(|entity| entity.name == "link")
        .unwrap()
        .properties
        .push(Property {
            name: "short".to_string(),
            value_type: ValueType::Integer {
                min: Some(0),
                max: None,
            },
            optional: false,
            default: Value::Integer(0).into(),
            unit: None,
            mutable: true,
        });
    if record {
        set_parameter(
            &mut manifest,
            "adjusting_prices",
            "shortfall",
            text("short"),
        );
    }
    manifest
}

fn shortfalls(model: &Model) -> Vec<i64> {
    common::of_type(model.world(), "link")
        .into_iter()
        .map(|link| common::number(model.world(), link, "short"))
        .collect()
}

#[test]
fn shortfall_on_each_link_is_what_the_buyer_asked_minus_what_it_got_and_is_overwritten() {
    for seed in 0..8 {
        // The fixture runs without the record.
        let mut plain =
            Model::start(falling_short([1, 1, 1], seed, false), &market_modules()).unwrap();
        plain.step().unwrap();

        // The buyer affords 3 and visits one seller holding 1: asks 3, gets 1, short 2 on that
        // link and 0 on the two it did not visit. Where the seller holds 5 nothing is short.
        let mut model =
            Model::start(falling_short([1, 1, 1], seed, true), &market_modules()).unwrap();
        model.step().unwrap();
        let mut found = shortfalls(&model);
        found.sort();
        assert_eq!(found, [0, 0, 2], "seed {seed}");

        // Day 2: it holds 10 and asks 2 of one seller. If that seller is the one already
        // emptied it gets 0, short 2; if another (holding 1) it gets 1, short 1, and the
        // first link is back to 0. Stale values would add up to 3.
        model.step().unwrap();
        let total: i64 = shortfalls(&model).iter().sum();
        assert!([1, 2].contains(&total), "seed {seed}, day 2: {total}");

        let mut full =
            Model::start(falling_short([5, 5, 5], seed, true), &market_modules()).unwrap();
        full.step().unwrap();
        assert_eq!(shortfalls(&full), [0, 0, 0], "seed {seed}");
    }
}

/// Three households with plan 7 (sub-units, scale 3) and 100,000 money, one bakery holding
/// 100,000 loaves, a period "week" of 4 ticks; each buys its whole day's amount (stop 100).
fn weekly(seed: u64) -> Manifest {
    let mut manifest = shopping(7, [100_000, 0, 0], 100, seed, true);
    let household = manifest.initial.remove(0);
    manifest.initial.truncate(1);
    manifest.initial.splice(0..0, vec![household.clone(); 3]);
    for group in &mut manifest.initial[..3] {
        group.values.retain(|(name, _)| name != "money");
        group
            .values
            .push(("money".to_string(), Value::Integer(100_000).into()));
    }
    manifest.calendar.periods.push(econlab_kernel::Period {
        name: "week".to_string(),
        ticks: 4,
    });
    let used = "adjusting_prices";
    set_parameter(&mut manifest, used, "known", Value::Integer(1));
    set_parameter(&mut manifest, used, "visits", Value::Integer(1));
    set_parameter(&mut manifest, used, "plan_period", text("week"));
    set_parameter(&mut manifest, used, "plan_scale", Value::Integer(3));
    manifest
}

#[test]
fn a_plan_of_7_thirds_over_a_week_of_4_days_is_split_with_one_phase_draw_per_household() {
    const T: i64 = 4;
    const S: i64 = 3;
    const C: i64 = 7;
    // Every phase u in 0..12 that reproduces a week's four daily amounts, for each household
    // and week, by seed.
    let mut fitted: Vec<Vec<Vec<Vec<i64>>>> = vec![];
    let mut threes = 0;
    const SEEDS: u64 = 20;
    const WEEKS: i64 = 5;
    for seed in 0..SEEDS {
        let mut model = Model::start(weekly(seed), &market_modules()).unwrap();
        let buyers = common::of_type(model.world(), "household");
        assert_eq!(buyers.len(), 3);
        let mut held = [0; 3];
        let mut days = vec![vec![]; 3];
        fitted.push(vec![vec![]; 3]);
        for _ in 0..WEEKS * T {
            model.step().unwrap();
            for (at, buyer) in buyers.iter().enumerate() {
                let now = model.world().stock(*buyer, "bread").unwrap();
                days[at].push(now - held[at]);
                held[at] = now;
            }
        }
        for (at, bought) in days.iter().enumerate() {
            for (week, amounts) in bought.chunks(T as usize).enumerate() {
                let fits = |u: i64| {
                    amounts.iter().enumerate().all(|(d, got)| {
                        let d = d as i64;
                        *got == (C * (d + 1) + u) / (T * S) - (C * d + u) / (T * S)
                    })
                };
                let row = format!("seed {seed}, household {at}, week {week}: {amounts:?}");
                let phases: Vec<i64> = (0..T * S).filter(|u| fits(*u)).collect();
                assert!(!phases.is_empty(), "no single phase fits {row}");
                let total: i64 = amounts.iter().sum();
                assert!([C / S, (C + S - 1) / S].contains(&total), "total {row}");
                threes += i64::from(total == 3);
                fitted[seed as usize][at].push(phases);
            }
        }
    }
    // The phase is drawn afresh for each household and week: the sets that fit are not all
    // alike across households in a week, nor across weeks for a household.
    let across_households = fitted.iter().any(|seed| {
        (0..WEEKS as usize).any(|w| seed[0][w] != seed[1][w] || seed[0][w] != seed[2][w])
    });
    let across_weeks = fitted.iter().any(|seed| {
        seed.iter()
            .any(|weeks| weeks.iter().any(|w| *w != weeks[0]))
    });
    assert!(across_households, "every household drew alike in a week");
    assert!(across_weeks, "every week drew alike for a household");
    // A week totals 3 when u >= 8, so with probability 1/3: over 20 x 3 x 5 = 300 household-
    // weeks the mean is 100, the standard deviation 8.2, the interval 3.3 of them.
    assert!((73..=127).contains(&threes), "{threes} weeks of 3 in 300");
}

/// A test module that gives bakery 1 100 loaves at the start of day 2.
fn restocking_on_day_two() -> econlab_model::Module {
    common::module("top_up", vec![], vec![], vec![], |setup| {
        setup.add_process(common::daily("top_up", "demographics", |tick| {
            if tick.number() == 2 {
                let mut tx = tick.begin("top_up", None, &[], &[])?;
                tx.add(common::population::id(1), "bread", 100)?;
                common::finish(tx)?;
            }
            Ok(())
        }));
        Ok(())
    })
}

#[test]
fn demand_a_buyer_could_not_meet_on_day_1_lapses_and_is_not_bought_on_day_2() {
    for seed in 0..8 {
        // Plan 3 a day; bakery 1 holds 2 on day 1 and is topped up on day 2.
        let mut manifest = shopping(3, [2, 0, 0], 100, seed, true);
        manifest.modules.push(common::uses("top_up"));
        let mut modules = market_modules();
        modules.push(restocking_on_day_two());
        let mut model = Model::start(manifest, &modules).unwrap();
        let buyer = common::population::id(0);
        model.step().unwrap();
        assert_eq!(model.world().stock(buyer, "bread"), Ok(2), "seed {seed}");
        model.step().unwrap();
        // Day 2 buys its own 3, not 3 plus the 1 missed on day 1.
        assert_eq!(model.world().stock(buyer, "bread"), Ok(5), "seed {seed}");
        assert_eq!(common::money_of(model.world(), buyer), 75, "seed {seed}");
    }
}

#[test]
fn with_replacement_a_buyer_can_visit_the_same_seller_twice_in_a_day_and_without_it_never() {
    // Plan 10 against three sellers holding 1 each, 100 money (it affords 20), two visits. A
    // visit to a distinct second seller asks 9 after buying 1 at the first (10 and 9 in the
    // records); a second visit to the same, now empty, seller asks 9 again: 19 on one seller.
    let mut repeated = [0, 0];
    for seed in 0..24 {
        for (with, count) in [(false, 0), (true, 1)] {
            let mut manifest = asking([1, 1, 1], seed, true);
            let used = "adjusting_prices";
            set_parameter(&mut manifest, used, "visits", Value::Integer(2));
            set_parameter(&mut manifest, used, "replacement", Value::Boolean(with));
            manifest.initial[0]
                .values
                .retain(|(name, _)| name != "money");
            manifest.initial[0]
                .values
                .push(("money".to_string(), Value::Integer(100).into()));
            let mut model = Model::start(manifest, &market_modules()).unwrap();
            model.step().unwrap();
            let found = asked(&model);
            let again = found.contains(&19);
            assert!(again || found.iter().sum::<i64>() == 19, "{found:?}");
            repeated[count] += usize::from(again);
        }
    }
    assert_eq!(repeated[0], 0, "no repeat without replacement");
    assert!(repeated[1] > 0, "a repeat with replacement in 24 seeds");
}

/// Total bread removed from this entity in the events of kind "consume".
fn consumed(events: &[econlab_kernel::Event], who: econlab_kernel::EntityId) -> i64 {
    events
        .iter()
        .filter(|event| event.info.kind == "consume")
        .flat_map(|event| event.changes.iter())
        .map(|change| match change {
            econlab_kernel::Change::Removed {
                entity,
                resource,
                amount,
            } if *entity == who && resource == "bread" => *amount,
            _ => 0,
        })
        .sum()
}

#[test]
fn with_eat_the_goods_bought_are_consumed_each_tick_and_goods_are_conserved() {
    // Plan 4 a day from a bakery holding 100 (the others none); the buyer starts with 2 loaves
    // of its own, which are not bought and so not eaten.
    let buyer = common::population::id(0);
    for seed in 0..4 {
        for eating in [false, true] {
            let mut manifest = shopping(4, [100, 0, 0], 100, seed, true);
            manifest.initial[0].stocks = vec![("bread".to_string(), 2)];
            if eating {
                set_parameter(
                    &mut manifest,
                    "adjusting_prices",
                    "eat",
                    Value::Boolean(true),
                );
            }
            let mut model = Model::start(manifest, &market_modules()).unwrap();
            let mut eaten = 0;
            for day in 1..=3 {
                model.step().unwrap();
                let events = model.take_events();
                eaten += consumed(&events, buyer);
                let world = model.world();
                let held: i64 = common::of_type(world, "household")
                    .into_iter()
                    .chain(common::of_type(world, "bakery"))
                    .map(|id| world.stock(id, "bread").unwrap())
                    .sum();
                let row = format!("eating {eating}, seed {seed}, day {day}");
                assert_eq!(held + eaten, 102, "{row}");
                let want = if eating {
                    (2, 4 * day)
                } else {
                    (2 + 4 * day, 0)
                };
                assert_eq!(world.stock(buyer, "bread"), Ok(want.0), "{row}");
                assert_eq!(eaten, want.1, "{row}");
            }
        }
    }
}

/// `n` households with plan 1 and 100,000 money, knowing one bakery (price 5) that holds `stock`.
fn crowd(n: usize, stock: i64, seed: u64) -> Manifest {
    let mut manifest = shopping(1, [stock, 0, 0], 100, seed, true);
    let household = manifest.initial.remove(0);
    manifest.initial.truncate(1);
    manifest.initial.splice(0..0, vec![household; n]);
    for group in &mut manifest.initial[..n] {
        group.values.retain(|(name, _)| name != "money");
        group
            .values
            .push(("money".to_string(), Value::Integer(100_000).into()));
    }
    set_parameter(
        &mut manifest,
        "adjusting_prices",
        "known",
        Value::Integer(1),
    );
    manifest
}

#[test]
fn buyers_are_served_in_a_uniform_random_order_and_each_visits_its_sellers_in_a_fresh_one() {
    // Four buyers of plan 1 and one seller holding k loaves: a buyer gets one iff its position
    // (from 0) in the service order is below k. Summing the not-served indicators over
    // k = 1, 2, 3 gives P(position >= k) summed, which is its mean position, 1.5 if uniform.
    // One seed's estimate has variance at most 1.25 (that of the position), so the mean of 400
    // seeds has standard deviation 0.056; the interval is 3.3 of them, 1.5 plus or minus 0.19.
    // For k = 1 whoever is served first wins: p = 1/4, 100 of 400, standard deviation 8.7, the
    // interval 71 to 129.
    let mut wins = [0; 4];
    let mut sums = [0; 4];
    for seed in 0..400 {
        for k in 1..4 {
            let mut model = Model::start(crowd(4, k, seed), &market_modules()).unwrap();
            model.step().unwrap();
            let buyers = common::of_type(model.world(), "household");
            let got: Vec<_> = (0..4)
                .filter(|at| model.world().stock(buyers[*at], "bread") == Ok(1))
                .collect();
            assert_eq!(got.len(), k as usize, "seed {seed}, k {k}");
            for (at, sum) in sums.iter_mut().enumerate() {
                *sum += i64::from(!got.contains(&at));
            }
            if k == 1 {
                wins[got[0]] += 1;
            }
        }
    }
    for (buyer, won) in wins.iter().enumerate() {
        assert!((71..=129).contains(won), "buyer {buyer} won {won} of 400");
    }
    for (buyer, sum) in sums.iter().enumerate() {
        let mean = *sum as f64 / 400.0;
        assert!(
            (1.31..=1.69).contains(&mean),
            "buyer {buyer}: mean position {mean}"
        );
    }

    // One buyer, three sellers each holding plenty, plan 1: it buys from the first it visits.
    // Over 300 days each seller is first about 100 times (p = 1/3: standard deviation 8.2, the
    // interval 3.3 of them, 73 to 127), so the shuffle is new each day.
    let mut manifest = shopping(1, [1000, 1000, 1000], 100, 5, true);
    manifest.initial[0]
        .values
        .retain(|(name, _)| name != "money");
    manifest.initial[0]
        .values
        .push(("money".to_string(), Value::Integer(100_000).into()));
    let mut model = Model::start(manifest, &market_modules()).unwrap();
    for _ in 0..300 {
        model.step().unwrap();
    }
    for at in 1..=3 {
        let sold = 1000
            - model
                .world()
                .stock(common::population::id(at), "bread")
                .unwrap();
        assert!(
            (73..=127).contains(&sold),
            "seller {at} was first {sold} of 300 days"
        );
    }
}

/// Three households (plan 7, scale 3, a week of 4 days, 100,000 money) knowing two of three
/// bakeries holding 300 each, two visits a day, stop at 95%, with every option on.
fn everything(seed: u64, replacement: bool) -> Manifest {
    let mut manifest = falling_short([300, 300, 300], seed, true);
    manifest.initial.retain(|group| group.entity_type != "link");
    let mut household = manifest.initial.remove(0);
    household
        .values
        .retain(|(name, _)| name != "money" && name != "plan");
    household
        .values
        .push(("money".to_string(), Value::Integer(100_000).into()));
    household
        .values
        .push(("plan".to_string(), Value::Integer(7).into()));
    manifest.initial.splice(0..0, vec![household; 3]);
    manifest.calendar.periods.push(econlab_kernel::Period {
        name: "week".to_string(),
        ticks: 4,
    });
    let used = "adjusting_prices";
    for (name, value) in [
        ("known", Value::Integer(2)),
        ("visits", Value::Integer(2)),
        ("plan_period", text("week")),
        ("plan_scale", Value::Integer(3)),
        ("requested", text("asked")),
        ("replacement", Value::Boolean(replacement)),
        ("eat", Value::Boolean(true)),
    ] {
        set_parameter(&mut manifest, used, name, value);
    }
    manifest
}

#[test]
fn with_every_option_on_money_and_goods_are_conserved_and_runs_repeat_by_seed() {
    let total_money = |model: &Model| common::everyones_money(model.world()).iter().sum::<i64>();
    let run = |seed, replacement| {
        let mut model = Model::start(everything(seed, replacement), &market_modules()).unwrap();
        let money = total_money(&model);
        let mut eaten = 0;
        for day in 1..=10 {
            model.step().unwrap();
            eaten += model
                .take_events()
                .iter()
                .filter(|event| event.info.kind == "consume")
                .flat_map(|event| event.changes.iter())
                .map(|change| match change {
                    econlab_kernel::Change::Removed { amount, .. } => *amount,
                    _ => 0,
                })
                .sum::<i64>();
            let world = model.world();
            let held: i64 = world
                .entity_ids()
                .filter_map(|id| world.stock(id, "bread").ok())
                .sum();
            assert_eq!(total_money(&model), money, "money, seed {seed}, day {day}");
            assert_eq!(held + eaten, 900, "goods, seed {seed}, day {day}");
        }
        assert!(eaten > 0, "something was bought");
        common::observe(&model)
    };
    for replacement in [false, true] {
        for seed in 0..4 {
            assert!(
                run(seed, replacement) == run(seed, replacement),
                "same seed, same world"
            );
        }
        assert!(
            run(0, replacement) != run(1, replacement),
            "a different seed differs"
        );
    }
}

fn whole_property(name: &str) -> Property {
    Property {
        name: name.to_string(),
        value_type: ValueType::Integer {
            min: Some(0),
            max: None,
        },
        optional: false,
        default: Value::Integer(0).into(),
        unit: None,
        mutable: true,
    }
}

/// The empty world of `refusal` with a valid sequential-purchase set-up: the link type, a
/// household `plan`, a bakery `asked`, a link `short`, and every parameter of the mode.
fn sequential(manifest: &mut Manifest) {
    let mut link = shopping(0, [0, 0, 0], 100, 0, false)
        .entity_types
        .pop()
        .unwrap();
    link.properties.push(whole_property("short"));
    manifest.entity_types.push(link);
    for (entity, name) in [("household", "plan"), ("bakery", "asked")] {
        manifest
            .entity_types
            .iter_mut()
            .find(|e| e.name == entity)
            .unwrap()
            .properties
            .push(whole_property(name));
    }
    let used = "adjusting_prices";
    for (name, value) in [
        ("link", text("link")),
        ("known", Value::Integer(3)),
        ("visits", Value::Integer(2)),
        ("plan", text("plan")),
        ("plan_period", text("day")),
        ("requested", text("asked")),
        ("shortfall", text("short")),
    ] {
        set_parameter(manifest, used, name, value);
    }
}

fn without_parameters(manifest: &mut Manifest, names: &[&str]) {
    for used in &mut manifest.modules {
        used.parameters
            .retain(|(name, _)| !names.contains(&name.as_str()));
    }
}

#[test]
fn sequential_purchase_options_are_refused_when_they_are_inconsistent_or_malformed() {
    type Case = (&'static str, Box<dyn Fn(&mut Manifest)>, Vec<&'static str>);
    let used = "adjusting_prices";
    let set = move |name: &'static str, value: Value| {
        Box::new(move |m: &mut Manifest| {
            sequential(m);
            set_parameter(m, used, name, value.clone());
        }) as Box<dyn Fn(&mut Manifest)>
    };
    let without = move |names: &'static [&'static str]| {
        Box::new(move |m: &mut Manifest| {
            sequential(m);
            without_parameters(m, names);
        }) as Box<dyn Fn(&mut Manifest)>
    };
    let property = |entity: &'static str, name: &'static str, change: fn(&mut Property)| {
        Box::new(move |m: &mut Manifest| {
            sequential(m);
            common::change_property(m, entity, name, change);
        }) as Box<dyn Fn(&mut Manifest)>
    };
    let not_whole: fn(&mut Property) = |p| {
        p.value_type = ValueType::Boolean;
        p.default = Value::Boolean(false).into();
    };
    let fixed: fn(&mut Property) = |p| p.mutable = false;
    const OFF: [&str; 3] = ["visits", "plan", "plan_period"];
    let cases: Vec<Case> = vec![
        ("valid", Box::new(sequential), vec![]),
        (
            "visits without link",
            without(&["link", "known"]),
            vec!["visits", "link"],
        ),
        ("visits without plan", without(&["plan"]), vec!["plan"]),
        (
            "visits without plan_period",
            without(&["plan_period"]),
            vec!["plan_period"],
        ),
        (
            "unknown plan_period",
            set("plan_period", text("fortnight")),
            vec!["plan_period"],
        ),
        ("visits 0", set("visits", Value::Integer(0)), vec!["visits"]),
        (
            "requested without visits",
            without(&OFF),
            vec!["requested", "visits"],
        ),
        (
            "replacement without visits",
            {
                let mut names = OFF.to_vec();
                names.extend(["requested", "shortfall"]);
                Box::new(move |m| {
                    sequential(m);
                    without_parameters(m, &names);
                    set_parameter(m, used, "replacement", Value::Boolean(true));
                })
            },
            vec!["replacement", "visits"],
        ),
        (
            "eat without visits",
            {
                let mut names = OFF.to_vec();
                names.extend(["requested", "shortfall"]);
                Box::new(move |m| {
                    sequential(m);
                    without_parameters(m, &names);
                    set_parameter(m, used, "eat", Value::Boolean(true));
                })
            },
            vec!["eat", "visits"],
        ),
        (
            "shortfall without visits",
            {
                Box::new(move |m| {
                    sequential(m);
                    without_parameters(m, &["visits", "plan", "plan_period", "requested"]);
                })
            },
            vec!["shortfall", "visits"],
        ),
        (
            "requested not whole",
            property("bakery", "asked", not_whole),
            vec!["requested", "asked"],
        ),
        (
            "requested not mutable",
            property("bakery", "asked", fixed),
            vec!["requested", "asked"],
        ),
        (
            "requested names nothing",
            set("requested", text("nowhere")),
            vec!["requested", "nowhere"],
        ),
        (
            "shortfall not whole",
            property("link", "short", not_whole),
            vec!["shortfall", "short"],
        ),
        (
            "shortfall not mutable",
            property("link", "short", fixed),
            vec!["shortfall", "short"],
        ),
        (
            "shortfall names nothing",
            set("shortfall", text("nowhere")),
            vec!["shortfall", "nowhere"],
        ),
        (
            "plan not whole",
            property("household", "plan", not_whole),
            vec!["plan"],
        ),
        (
            "stop_percent 0",
            set("stop_percent", Value::Integer(0)),
            vec!["stop_percent"],
        ),
        (
            "stop_percent 101",
            set("stop_percent", Value::Integer(101)),
            vec!["stop_percent"],
        ),
        (
            "plan_scale 0",
            set("plan_scale", Value::Integer(0)),
            vec!["plan_scale"],
        ),
        (
            "plan without visits",
            without(&["visits", "requested", "shortfall", "plan_period"]),
            vec!["plan", "visits"],
        ),
        (
            "plan_period without visits",
            without(&["visits", "requested", "shortfall", "plan"]),
            vec!["plan_period", "visits"],
        ),
        (
            "plan_scale without visits",
            Box::new(move |m| {
                sequential(m);
                without_parameters(
                    m,
                    &["visits", "requested", "shortfall", "plan", "plan_period"],
                );
                set_parameter(m, used, "plan_scale", Value::Integer(3));
            }),
            vec!["plan_scale", "visits"],
        ),
        (
            "stop_percent without visits",
            Box::new(move |m| {
                sequential(m);
                without_parameters(
                    m,
                    &["visits", "requested", "shortfall", "plan", "plan_period"],
                );
                set_parameter(m, used, "stop_percent", Value::Integer(90));
            }),
            vec!["stop_percent", "visits"],
        ),
        (
            "requested names the producer's price",
            set("requested", text("price")),
            vec!["requested", "price"],
        ),
        (
            "requested names the producer's money",
            set("requested", text("money")),
            vec!["requested", "money"],
        ),
    ];
    let mut wrong = vec![];
    for (case, change, words) in cases {
        match common::refusal(used, change) {
            None if words.is_empty() => {}
            Some(ManifestError::Install { module, reason })
                if module == used && words.iter().any(|w| reason.contains(w)) => {}
            Some(ManifestError::InvalidParameter {
                module, parameter, ..
            }) if module == used && words.contains(&parameter.as_str()) => {}
            other => wrong.push(format!("{case}: {other:?}")),
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn two_buyers_knowing_the_same_sellers_do_not_always_visit_them_in_the_same_order() {
    // Two households of plan 1 know the same three empty sellers and make one visit a day, so
    // the seller each visits first is the link whose shortfall is 1. If the shuffle were keyed
    // by the day alone the two would always agree; keyed by buyer they agree one time in 3: of
    // 120 seeds about 40 (standard deviation 5.2; 3.3 of them, 23 to 57) agree.
    let mut agree = 0;
    for seed in 0..120 {
        let mut manifest = falling_short([0, 0, 0], seed, true);
        manifest.initial.retain(|group| group.entity_type != "link");
        let mut household = manifest.initial.remove(0);
        household
            .values
            .retain(|(name, _)| name != "money" && name != "plan");
        household
            .values
            .push(("money".to_string(), Value::Integer(100_000).into()));
        household
            .values
            .push(("plan".to_string(), Value::Integer(1).into()));
        manifest.initial.splice(0..0, vec![household; 2]);
        // Both buyers get the same three links in the same order (households are ids 0 and 1,
        // bakeries 2 to 4) and nobody switches, so only the visit shuffle can tell them apart.
        for buyer in 0..2 {
            for seller in 2..5 {
                let end = |id| Value::Reference(common::population::id(id)).into();
                manifest.initial.push(EntityGroup {
                    entity_type: "link".to_string(),
                    count: 1,
                    values: vec![
                        ("buyer".to_string(), end(buyer)),
                        ("seller".to_string(), end(seller)),
                    ],
                    stocks: vec![],
                });
            }
        }
        set_parameter(
            &mut manifest,
            "adjusting_prices",
            "known",
            Value::Integer(3),
        );
        let mut model = Model::start(manifest, &market_modules()).unwrap();
        model.step().unwrap();
        let world = model.world();
        let first: Vec<_> = common::of_type(world, "household")
            .into_iter()
            .map(|buyer| {
                let visited: Vec<_> = common::of_type(world, "link")
                    .into_iter()
                    .filter(|link| {
                        world.property(*link, "buyer") == Ok(Value::Reference(buyer))
                            && world.property(*link, "short") == Ok(Value::Integer(1))
                    })
                    .map(|link| world.property(link, "seller").unwrap())
                    .collect();
                assert_eq!(visited.len(), 1, "seed {seed}: one visit each");
                visited[0].clone()
            })
            .collect();
        agree += usize::from(first[0] == first[1]);
    }
    assert!((23..=57).contains(&agree), "{agree} of 120 seeds agree");
}
