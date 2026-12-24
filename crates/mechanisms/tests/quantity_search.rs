//! Quantity search on `adjusting_prices` (ticket 64, Lengnick p.107, protocol N13).

use std::collections::BTreeSet;

use econlab_kernel::{EntityId, Property, Value, ValueType};
use econlab_model::{EntityGroup, Manifest, Model};

mod common;
use common::{adjusting_manifest, market_modules, set_parameter};

fn text(value: &str) -> Value {
    Value::String(value.to_string())
}

fn whole(name: &str) -> Property {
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

/// One household (id 0, plan 1 a day, 100 money) and four bakeries (ids 1 to 4, 100 loaves at
/// price 5). It knows bakeries 1 and 2 through links whose `shortfall` starts at `short`
/// (the previous tick's record); bakeries 3 and 4 are unknown. Nobody switches on price.
/// `quantity` is the value of `quantity_search_ppm`, if any.
fn shopping(short: [i64; 2], quantity: Option<i64>, seed: u64) -> Manifest {
    let mut manifest = adjusting_manifest((0, 0), seed, &[(0, 100, 0, 1)], &[(0, 100, 5); 4]);
    let reference = |name: &str| Property {
        name: name.to_string(),
        value_type: ValueType::Reference,
        optional: true,
        default: Value::Null.into(),
        unit: None,
        mutable: true,
    };
    manifest.entity_types.push(econlab_kernel::EntityType {
        name: "link".to_string(),
        version: 1,
        properties: vec![reference("buyer"), reference("seller"), whole("short")],
    });
    manifest
        .entity_types
        .iter_mut()
        .find(|entity| entity.name == "household")
        .unwrap()
        .properties
        .push(whole("plan"));
    manifest.initial[0]
        .values
        .push(("plan".to_string(), Value::Integer(1).into()));
    for (seller, short) in [(1, short[0]), (2, short[1])] {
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
                ("short".to_string(), Value::Integer(short).into()),
            ],
            stocks: vec![],
        });
    }
    let used = "adjusting_prices";
    for (name, value) in [
        ("link", text("link")),
        ("known", Value::Integer(2)),
        ("switch_ppm", Value::Integer(1_000_000)),
        ("visits", Value::Integer(1)),
        ("plan", text("plan")),
        ("plan_period", text("day")),
        ("shortfall", text("short")),
    ] {
        set_parameter(&mut manifest, used, name, value);
    }
    if let Some(ppm) = quantity {
        set_parameter(
            &mut manifest,
            used,
            "quantity_search_ppm",
            Value::Integer(ppm),
        );
    }
    manifest
}

/// The sellers the household's links point to after one day.
fn known_after_a_day(manifest: Manifest) -> BTreeSet<EntityId> {
    let mut model = Model::start(manifest, &market_modules()).unwrap();
    model.step().unwrap();
    let world = model.world();
    common::of_type(world, "link")
        .into_iter()
        .map(|link| match world.property(link, "seller") {
            Ok(Value::Reference(seller)) => seller,
            other => panic!("{other:?}"),
        })
        .collect()
}

#[test]
fn with_quantity_search_always_on_a_household_drops_the_seller_that_fell_short_in_proportion() {
    let id = common::population::id;
    // The fixture is sound without the parameter: it installs, runs, keeps both links.
    assert_eq!(
        known_after_a_day(shopping([3, 1], None, 0)),
        BTreeSet::from([id(1), id(2)])
    );

    // Shortfalls 3 and 1: the first seller is dropped 3/4 of the time. Of 400 seeds the mean
    // is 300, the standard deviation sqrt(400 x 3/16) = 8.7, the interval 4 of them: 265 to 335.
    let mut dropped_first = 0;
    for seed in 0..400 {
        let found = known_after_a_day(shopping([3, 1], Some(1_000_000), seed));
        assert_eq!(
            found.len(),
            2,
            "seed {seed}: the count of known sellers is kept"
        );
        let new: Vec<_> = found
            .iter()
            .filter(|s| **s == id(3) || **s == id(4))
            .collect();
        assert_eq!(
            new.len(),
            1,
            "seed {seed}: one unknown seller replaces the dropped one"
        );
        match (found.contains(&id(1)), found.contains(&id(2))) {
            (false, true) => dropped_first += 1,
            (true, false) => {}
            other => panic!("seed {seed}: kept {other:?}, {found:?}"),
        }
    }
    assert!(
        (265..=335).contains(&dropped_first),
        "{dropped_first} of 400 dropped the first seller"
    );
}

/// Every link as (buyer, seller) after each of `days` days.
fn links_each_day(manifest: Manifest, days: usize) -> Vec<Vec<(Value, Value)>> {
    let mut model = Model::start(manifest, &market_modules()).unwrap();
    (0..days)
        .map(|_| {
            model.step().unwrap();
            let world = model.world();
            common::of_type(world, "link")
                .into_iter()
                .map(|link| {
                    (
                        world.property(link, "buyer").unwrap(),
                        world.property(link, "seller").unwrap(),
                    )
                })
                .collect()
        })
        .collect()
}

#[test]
fn links_never_change_with_probability_0_or_when_every_seller_supplied_what_was_asked() {
    let start = links_each_day(shopping([0, 0], None, 0), 1).remove(0);
    for seed in 0..20 {
        // (a) Probability 0, shortfalls 3 and 1: nothing moves over five days.
        for found in links_each_day(shopping([3, 1], Some(0), seed), 5) {
            assert_eq!(found, start, "seed {seed}, probability 0");
        }
        // (b) Probability 1, but money buys 2 goods of a plan of 50 from sellers holding 100:
        // each supplies all that is asked, so no shortfall and no rewiring, even after the
        // money runs out.
        let mut manifest = shopping([0, 0], Some(1_000_000), seed);
        manifest.initial[0]
            .values
            .retain(|(name, _)| name != "money" && name != "plan");
        manifest.initial[0]
            .values
            .push(("money".to_string(), Value::Integer(10).into()));
        manifest.initial[0]
            .values
            .push(("plan".to_string(), Value::Integer(50).into()));
        for found in links_each_day(manifest, 5) {
            assert_eq!(found, start, "seed {seed}, no shortfall");
        }
    }
}

/// `shopping` with shortfalls 1 and 0 (so the first seller is certainly the one dropped), a
/// bakery property `weight` set to `weights` for bakeries 1 to 4, and, if `named`, the
/// parameter `search_weight` naming it.
fn weighted(weights: [i64; 4], named: bool, seed: u64) -> Manifest {
    let mut manifest = shopping([1, 0], Some(1_000_000), seed);
    manifest
        .entity_types
        .iter_mut()
        .find(|entity| entity.name == "bakery")
        .unwrap()
        .properties
        .push(whole("weight"));
    // Groups: the household, then the four bakeries.
    for (group, weight) in manifest.initial[1..=4].iter_mut().zip(weights) {
        group
            .values
            .push(("weight".to_string(), Value::Integer(weight).into()));
    }
    if named {
        set_parameter(
            &mut manifest,
            "adjusting_prices",
            "search_weight",
            text("weight"),
        );
    }
    manifest
}

#[test]
fn the_replacement_is_drawn_among_unknown_sellers_in_proportion_to_the_search_weight() {
    let id = common::population::id;
    // The fixture is sound without the parameter: it runs and the household keeps two links.
    assert_eq!(
        known_after_a_day(weighted([1000, 1000, 3, 1], false, 0)).len(),
        2
    );

    // Known sellers weigh 1,000 each and must never be drawn (the dropped one is not "unknown"
    // while it is still known, and the kept one never is). Unknown 3 and 4 weigh 3 and 1: seller
    // 3 is chosen 3/4 of the time, 300 of 400 seeds (standard deviation 8.7, 4 of them: 265 to 335).
    let mut third = 0;
    for seed in 0..400 {
        let found = known_after_a_day(weighted([1000, 1000, 3, 1], true, seed));
        assert_eq!(
            found.len(),
            2,
            "seed {seed}: the count of known sellers is kept"
        );
        assert!(
            found.contains(&id(2)),
            "seed {seed}: the seller that supplied stays"
        );
        match (found.contains(&id(3)), found.contains(&id(4))) {
            (true, false) => third += 1,
            (false, true) => {}
            other => panic!("seed {seed}: {other:?}, {found:?}"),
        }
    }
    assert!(
        (265..=335).contains(&third),
        "{third} of 400 chose the seller of weight 3"
    );
}

/// `weighted` with a mutable whole household property `fallbacks`, named by the parameter of
/// that name if `named`.
fn counting_fallbacks(weights: [i64; 4], named: bool, seed: u64) -> Manifest {
    let mut manifest = weighted(weights, true, seed);
    manifest
        .entity_types
        .iter_mut()
        .find(|entity| entity.name == "household")
        .unwrap()
        .properties
        .push(whole("fallbacks"));
    if named {
        set_parameter(
            &mut manifest,
            "adjusting_prices",
            "fallbacks",
            text("fallbacks"),
        );
    }
    manifest
}

/// After one day: the sellers linked and the household's `fallbacks`.
fn day_with_fallbacks(manifest: Manifest) -> (BTreeSet<EntityId>, i64) {
    let mut model = Model::start(manifest, &market_modules()).unwrap();
    model.step().unwrap();
    let world = model.world();
    let sellers = common::of_type(world, "link")
        .into_iter()
        .map(|link| match world.property(link, "seller") {
            Ok(Value::Reference(seller)) => seller,
            other => panic!("{other:?}"),
        })
        .collect();
    let household = common::population::id(0);
    (sellers, common::number(world, household, "fallbacks"))
}

#[test]
fn when_every_unknown_weight_is_0_the_draw_is_uniform_and_counted_in_fallbacks() {
    let id = common::population::id;
    // The fixture is sound without the parameter: it runs, two links, nothing counted.
    let (found, counted) = day_with_fallbacks(counting_fallbacks([1000, 1000, 0, 0], false, 0));
    assert_eq!((found.len(), counted), (2, 0));

    // Both unknown sellers weigh 0: each is chosen half the time, 200 of 400 seeds (standard
    // deviation 10, 4 of them: 160 to 240), and each draw adds 1 to `fallbacks`.
    let mut third = 0;
    for seed in 0..400 {
        let (found, counted) =
            day_with_fallbacks(counting_fallbacks([1000, 1000, 0, 0], true, seed));
        assert_eq!(found.len(), 2, "seed {seed}");
        assert_eq!(counted, 1, "seed {seed}: one fallback draw");
        third += i64::from(found.contains(&id(3)));
        assert!(
            found.contains(&id(3)) != found.contains(&id(4)),
            "seed {seed}"
        );
    }
    assert!(
        (160..=240).contains(&third),
        "{third} of 400 chose seller 3"
    );

    // With a positive weight among the unknown sellers nothing falls back.
    for seed in 0..20 {
        let (_, counted) = day_with_fallbacks(counting_fallbacks([1000, 1000, 3, 0], true, seed));
        assert_eq!(counted, 0, "seed {seed}: a positive weight is drawn on");
    }
}

#[test]
fn a_fallback_is_not_counted_when_the_chance_says_the_household_keeps_its_seller() {
    // Probability 0, a shortfall on the first link, every unknown weight 0: no replacement is
    // ever drawn, so nothing falls back, on any day.
    for seed in 0..20 {
        let mut manifest = counting_fallbacks([1000, 1000, 0, 0], true, seed);
        set_parameter(
            &mut manifest,
            "adjusting_prices",
            "quantity_search_ppm",
            Value::Integer(0),
        );
        let mut model = Model::start(manifest, &market_modules()).unwrap();
        for day in 1..=5 {
            model.step().unwrap();
            let counted = common::number(model.world(), common::population::id(0), "fallbacks");
            assert_eq!(counted, 0, "seed {seed}, day {day}");
        }
    }
}

#[test]
fn uniform_replacement_draws_uniformly_despite_the_search_weight_and_counts_no_fallback() {
    let id = common::population::id;
    // The fixture is sound without the parameter: weights 3 and 1 run and draw by weight.
    let (found, _) = day_with_fallbacks(counting_fallbacks([1000, 1000, 3, 1], true, 0));
    assert_eq!(found.len(), 2);

    // Weights 3 and 1 but a uniform replacement: seller 3 is chosen half the time, 200 of 400
    // seeds (standard deviation 10, 4 of them: 160 to 240). Weighted it would be 300.
    let mut third = 0;
    for seed in 0..400 {
        let mut manifest = counting_fallbacks([1000, 1000, 3, 1], true, seed);
        set_parameter(
            &mut manifest,
            "adjusting_prices",
            "uniform_replacement",
            Value::Boolean(true),
        );
        let (found, counted) = day_with_fallbacks(manifest);
        assert_eq!(found.len(), 2, "seed {seed}");
        assert_eq!(
            counted, 0,
            "seed {seed}: a uniform choice is not a fallback"
        );
        third += i64::from(found.contains(&id(3)));
    }
    assert!(
        (160..=240).contains(&third),
        "{third} of 400 chose seller 3"
    );
}
