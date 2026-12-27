//! Price search on `adjusting_prices` (ticket 64, Lengnick p.107, protocol 8.7).

use econlab_kernel::{EntityType, Period, Property, Value, ValueType};
use econlab_model::{EntityGroup, Manifest, Model};

mod common;
use common::{adjusting_manifest, market_modules, set_parameter};

fn reference(name: &str) -> Property {
    Property {
        name: name.to_string(),
        value_type: ValueType::Reference,
        optional: true,
        default: Value::Null.into(),
        unit: None,
        mutable: true,
    }
}

/// One household (id 0, buys nothing) knowing bakery 1 (price `old`), with bakeries 2 and up (prices
/// `news`) unknown; `known` is 1, so the draws are forced. `search` is the module's rule for
/// moving a link: `("price_search_ppm", ppm)` with `switch_percent` 1, or ticket 40's
/// `("switch_ppm", ppm)`.
fn comparing(old: i64, news: &[i64], search: (&str, i64), seed: u64) -> Manifest {
    let producers: Vec<_> = [old].iter().chain(news).map(|p| (0, 0, *p)).collect();
    let mut manifest = adjusting_manifest((0, 0), seed, &[(0, 100, 0, 1)], &producers);
    manifest.entity_types.push(EntityType {
        name: "link".to_string(),
        version: 1,
        properties: vec![reference("buyer"), reference("seller")],
    });
    let used = "adjusting_prices";
    set_parameter(
        &mut manifest,
        used,
        "link",
        Value::String("link".to_string()),
    );
    set_parameter(&mut manifest, used, "known", Value::Integer(1));
    set_parameter(&mut manifest, used, search.0, Value::Integer(search.1));
    if search.0 == "price_search_ppm" {
        set_parameter(&mut manifest, used, "switch_percent", Value::Integer(1));
    }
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
                Value::Reference(common::population::id(1)).into(),
            ),
        ],
        stocks: vec![],
    });
    manifest
}

/// The seller (as a bakery id) the household's one link points to after a day.
fn seller_after_a_day(manifest: Manifest) -> Value {
    let mut model = Model::start(manifest, &market_modules()).unwrap();
    model.step().unwrap();
    let world = model.world();
    let links = common::of_type(world, "link");
    assert_eq!(links.len(), 1);
    world.property(links[0], "seller").unwrap()
}

#[test]
fn price_search_moves_a_link_when_100_times_the_new_price_is_at_most_99_percent_of_the_old() {
    let seller = |at| Value::Reference(common::population::id(at));
    // The fixture is sound under ticket 40's rule: 99 against 100 at 0 ppm switches there.
    assert_eq!(
        seller_after_a_day(comparing(100, &[99], ("switch_ppm", 0), 0)),
        seller(2)
    );

    // (old, new, price_search_ppm, switches): the rule is 100 x new <= (100 - 1) x old. At 1
    // percent, 99 against 100 and 990 against 1,000 are equal on both sides and switch; 995
    // against 1,000 and 100 against 100 do not. With probability 0 nothing moves.
    let cases = [
        (100, 99, 1_000_000, true),
        (1000, 990, 1_000_000, true),
        (1000, 995, 1_000_000, false),
        (100, 100, 1_000_000, false),
        (100, 50, 1_000_000, true),
        (100, 50, 0, false),
        (100, 99, 0, false),
    ];
    for (old, new, ppm, switches) in cases {
        for seed in 0..8 {
            let found = seller_after_a_day(comparing(old, &[new], ("price_search_ppm", ppm), seed));
            let want = seller(if switches { 2 } else { 1 });
            assert_eq!(found, want, "{old} -> {new} at {ppm} ppm, seed {seed}");
        }
    }
}

#[test]
fn price_search_draws_the_unknown_seller_in_proportion_to_the_search_weight() {
    let seller = |at| Value::Reference(common::population::id(at));
    // The fixture is sound under ticket 40's rule: known bakery 1 at 100, unknown 2 and 3 at 50.
    let found = seller_after_a_day(comparing(100, &[50, 50], ("switch_ppm", 0), 0));
    assert!(found == seller(2) || found == seller(3));

    // Known seller weight 1,000 (never drawn), unknown 3 and 1: both are far cheaper, so the
    // link always moves to the one drawn, seller 2 for 3/4 of 400 seeds (mean 300, standard
    // deviation 8.7, 4 of them: 265 to 335).
    let mut first = 0;
    for seed in 0..400 {
        let mut manifest = comparing(100, &[50, 50], ("price_search_ppm", 1_000_000), seed);
        manifest
            .entity_types
            .iter_mut()
            .find(|entity| entity.name == "bakery")
            .unwrap()
            .properties
            .push(Property {
                name: "weight".to_string(),
                value_type: ValueType::Integer {
                    min: Some(0),
                    max: None,
                },
                optional: false,
                default: Value::Integer(0).into(),
                unit: None,
                mutable: true,
            });
        for (group, weight) in manifest.initial[1..=3].iter_mut().zip([1000, 3, 1]) {
            group
                .values
                .push(("weight".to_string(), Value::Integer(weight).into()));
        }
        set_parameter(
            &mut manifest,
            "adjusting_prices",
            "search_weight",
            Value::String("weight".to_string()),
        );
        let found = seller_after_a_day(manifest);
        assert!(
            found == seller(2) || found == seller(3),
            "seed {seed}: {found:?}"
        );
        first += i64::from(found == seller(2));
    }
    assert!(
        (265..=335).contains(&first),
        "{first} of 400 chose the seller of weight 3"
    );
}

#[test]
fn price_search_adds_the_search_weight_offset_to_every_weight() {
    let seller = |at| Value::Reference(common::population::id(at));
    // Weights 0, 1 and 9 (employees of ticket 86's example) with offset 1 become 1, 2 and 10,
    // total 13, so the unknown sellers 2, 3 and 4 (all far cheaper than known seller 1, weight
    // 1,000, never drawn) are drawn with chance 1/13, 2/13 and 10/13. Over 400 seeds that is
    // 30.8, 61.5 and 307.7 (standard deviations 5.3, 7.2 and 8.4); the bounds are 4 of them.
    // Without the offset seller 2, of weight 0, is never drawn.
    let mut drawn = [0; 3];
    for seed in 0..400 {
        let mut manifest = comparing(100, &[50, 50, 50], ("price_search_ppm", 1_000_000), seed);
        manifest
            .entity_types
            .iter_mut()
            .find(|entity| entity.name == "bakery")
            .unwrap()
            .properties
            .push(Property {
                name: "weight".to_string(),
                value_type: ValueType::Integer {
                    min: Some(0),
                    max: None,
                },
                optional: false,
                default: Value::Integer(0).into(),
                unit: None,
                mutable: true,
            });
        for (group, weight) in manifest.initial[1..=4].iter_mut().zip([1000, 0, 1, 9]) {
            group
                .values
                .push(("weight".to_string(), Value::Integer(weight).into()));
        }
        let used = "adjusting_prices";
        set_parameter(
            &mut manifest,
            used,
            "search_weight",
            Value::String("weight".to_string()),
        );
        set_parameter(
            &mut manifest,
            used,
            "search_weight_offset",
            Value::Integer(1),
        );
        let found = seller_after_a_day(manifest);
        let at = (2..=4).position(|id| found == seller(id));
        drawn[at.unwrap_or_else(|| panic!("seed {seed}: {found:?}"))] += 1;
    }
    assert!((10..=52).contains(&drawn[0]), "{drawn:?}");
    assert!((33..=90).contains(&drawn[1]), "{drawn:?}");
    assert!((274..=341).contains(&drawn[2]), "{drawn:?}");
}

/// The seller the one link points to after each of 43 ticks, in a calendar with a 21-tick `month`
/// and `search_period` set to it.
fn sellers_by_tick(mut manifest: Manifest) -> Vec<Value> {
    manifest.calendar.periods = vec![Period {
        name: "month".to_string(),
        ticks: 21,
    }];
    set_parameter(
        &mut manifest,
        "adjusting_prices",
        "search_period",
        Value::String("month".to_string()),
    );
    let mut model = Model::start(manifest, &market_modules()).unwrap();
    (0..43)
        .map(|_| {
            model.step().unwrap();
            let links = common::of_type(model.world(), "link");
            model.world().property(links[0], "seller").unwrap()
        })
        .collect()
}

/// The ticks (1-based) on which the link's seller differs from the tick before.
fn ticks_that_moved(sellers: &[Value], start: Value) -> Vec<usize> {
    let before = std::iter::once(&start).chain(sellers);
    before
        .zip(sellers)
        .enumerate()
        .filter(|(_, (was, now))| was != now)
        .map(|(at, _)| at + 1)
        .collect()
}

/// Prices 1,000, 500 and 250, known 1: a search moves the link to a cheaper seller. The draw is
/// random, so only some seeds move on tick 22 (the others are already on the cheapest seller).
fn moves_only_on_search_ticks(search: (&str, i64)) {
    let start = Value::Reference(common::population::id(1));
    let mut moved_on_22 = 0;
    for seed in 0..16 {
        let manifest = comparing(1000, &[500, 250], search, seed);
        let moved = ticks_that_moved(&sellers_by_tick(manifest), start.clone());
        assert!(
            moved.iter().all(|tick| [1, 22, 43].contains(tick)),
            "seed {seed}: moved on ticks {moved:?}"
        );
        moved_on_22 += usize::from(moved.contains(&22));
    }
    assert!(moved_on_22 > 0, "no seed moved a link on tick 22");
}

#[test]
fn ticket_40s_switch_moves_a_link_only_on_the_first_tick_of_each_month() {
    moves_only_on_search_ticks(("switch_ppm", 0));
}

#[test]
fn price_search_moves_a_link_only_on_the_first_tick_of_each_month() {
    moves_only_on_search_ticks(("price_search_ppm", 1_000_000));
}
