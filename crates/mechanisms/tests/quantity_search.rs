//! Quantity search on `adjusting_prices` (ticket 64, Lengnick p.107, protocol N13).

use std::collections::BTreeSet;

use econlab_kernel::{EntityId, Property, Value, ValueType};
use econlab_model::{EntityGroup, Manifest, ManifestError, Model};

mod common;
use common::monthly::monthly_search;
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
fn the_search_weight_offset_is_added_to_each_weight_so_all_0_weights_fall_back_to_nothing() {
    let id = common::population::id;
    let offset = |mut manifest: Manifest| {
        set_parameter(
            &mut manifest,
            "adjusting_prices",
            "search_weight_offset",
            Value::Integer(1),
        );
        manifest
    };

    // Both unknown sellers weigh 0 and become 1 and 1 with the offset: no draw falls back, so
    // `fallbacks` stays 0 on every seed (without the offset each draw counts 1).
    for seed in 0..20 {
        let (found, counted) =
            day_with_fallbacks(offset(counting_fallbacks([1000, 1000, 0, 0], true, seed)));
        assert_eq!(found.len(), 2, "seed {seed}");
        assert_eq!(
            counted, 0,
            "seed {seed}: the offset makes the total positive"
        );
    }

    // Unknown weights 0 and 2 become 1 and 3: seller 3 is chosen 1/4 of the time, 100 of 400
    // seeds (standard deviation sqrt(400 x 3/16) = 8.7, 4 of them: 65 to 135). Without the offset
    // it is never chosen.
    let mut third = 0;
    for seed in 0..400 {
        let (found, counted) =
            day_with_fallbacks(offset(counting_fallbacks([1000, 1000, 0, 2], true, seed)));
        assert_eq!(counted, 0, "seed {seed}");
        assert!(
            found.contains(&id(3)) != found.contains(&id(4)),
            "seed {seed}"
        );
        third += i64::from(found.contains(&id(3)));
    }
    assert!(
        (65..=135).contains(&third),
        "{third} of 400 chose the seller of weight 0"
    );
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

fn without(manifest: &mut Manifest, names: &[&str]) {
    for used in &mut manifest.modules {
        used.parameters
            .retain(|(name, _)| !names.contains(&name.as_str()));
    }
}

#[test]
fn search_options_are_refused_when_inconsistent_or_malformed_and_the_message_names_the_parameter() {
    type Case = (&'static str, &'static str, Box<dyn Fn(&mut Manifest)>);
    let used = "adjusting_prices";
    let base = |m: &mut Manifest| *m = counting_fallbacks([1000, 1000, 3, 1], true, 0);
    let edit = |change: fn(&mut Manifest)| {
        Box::new(move |m: &mut Manifest| {
            base(m);
            change(m);
        }) as Box<dyn Fn(&mut Manifest)>
    };
    let property = |entity: &'static str, name: &'static str, change: fn(&mut Property)| {
        Box::new(move |m: &mut Manifest| {
            base(m);
            common::change_property(m, entity, name, change);
        }) as Box<dyn Fn(&mut Manifest)>
    };
    let optional: fn(&mut Property) = |p| p.optional = true;
    let fixed: fn(&mut Property) = |p| p.mutable = false;
    let not_whole: fn(&mut Property) = |p| {
        p.value_type = ValueType::Boolean;
        p.default = Value::Boolean(false).into();
    };
    let cases: Vec<Case> = vec![
        ("valid", "", edit(|_| {})),
        (
            "switch_ppm with price_search_ppm",
            "switch_ppm",
            edit(|m| set_parameter(m, "adjusting_prices", "price_search_ppm", Value::Integer(5))),
        ),
        (
            "switch_percent without price_search_ppm",
            "switch_percent",
            edit(|m| set_parameter(m, "adjusting_prices", "switch_percent", Value::Integer(1))),
        ),
        (
            "quantity_search_ppm without shortfall",
            "shortfall",
            edit(|m| without(m, &["shortfall"])),
        ),
        (
            "search_weight without either search",
            "search_weight",
            edit(|m| without(m, &["quantity_search_ppm"])),
        ),
        (
            "search_weight names nothing",
            "search_weight nowhere",
            edit(|m| set_parameter(m, "adjusting_prices", "search_weight", text("nowhere"))),
        ),
        (
            "search_weight optional",
            "search_weight weight",
            property("bakery", "weight", optional),
        ),
        (
            "search_weight not whole",
            "search_weight weight",
            Box::new(move |m: &mut Manifest| {
                base(m);
                common::change_property(m, "bakery", "weight", not_whole);
                for group in &mut m.initial {
                    group.values.retain(|(name, _)| name != "weight");
                }
            }),
        ),
        (
            "fallbacks without search_weight",
            "fallbacks",
            edit(|m| without(m, &["search_weight"])),
        ),
        (
            "fallbacks not mutable",
            "fallbacks",
            property("household", "fallbacks", fixed),
        ),
        (
            "fallbacks not whole",
            "fallbacks",
            property("household", "fallbacks", not_whole),
        ),
        (
            "uniform_replacement without quantity_search_ppm",
            "uniform_replacement",
            edit(|m| {
                without(m, &["quantity_search_ppm", "search_weight", "fallbacks"]);
                set_parameter(
                    m,
                    "adjusting_prices",
                    "uniform_replacement",
                    Value::Boolean(true),
                );
            }),
        ),
        (
            "price_search_ppm without link",
            "price_search_ppm",
            edit(|m| {
                without(
                    m,
                    &[
                        "link",
                        "known",
                        "switch_ppm",
                        "visits",
                        "plan",
                        "plan_period",
                        "shortfall",
                        "quantity_search_ppm",
                        "search_weight",
                        "fallbacks",
                    ],
                );
                set_parameter(m, "adjusting_prices", "price_search_ppm", Value::Integer(5));
            }),
        ),
    ];
    let mut wrong = vec![];
    for (case, word, change) in cases {
        let mut manifest = counting_fallbacks([1000, 1000, 3, 1], true, 0);
        change(&mut manifest);
        match Model::start(manifest, &market_modules()).err() {
            None if word.is_empty() => {}
            Some(ManifestError::Install { module, reason })
                if module == used && word.split(' ').any(|w| reason.contains(w)) => {}
            Some(ManifestError::InvalidParameter {
                module, parameter, ..
            }) if module == used && word.split(' ').any(|w| parameter == w) => {}
            other => wrong.push(format!("{case}: {other:?}")),
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Four households (plan 4 a day, 1,000 money) each knowing two of five bakeries (3 loaves,
/// prices 5 to 9 that move 10 percent a day, search weights 0 to 3 and 0), with both searches
/// on, `search_weight` and `fallbacks`: stocks run short, shortfalls arise and links move.
fn busy(seed: u64) -> Manifest {
    let producers: Vec<_> = (0..5).map(|k| (0, 3, 5 + k)).collect();
    let mut manifest = adjusting_manifest((0, 10), seed, &[(0, 1000, 0, 1); 4], &producers);
    let mut link = shopping([0, 0], None, seed).entity_types.pop().unwrap();
    link.name = "link".to_string();
    manifest.entity_types.push(link);
    for (entity, property) in [
        ("household", "plan"),
        ("household", "fallbacks"),
        ("bakery", "weight"),
    ] {
        manifest
            .entity_types
            .iter_mut()
            .find(|e| e.name == entity)
            .unwrap()
            .properties
            .push(whole(property));
    }
    for group in &mut manifest.initial[..4] {
        group
            .values
            .push(("plan".to_string(), Value::Integer(4).into()));
    }
    for (group, weight) in manifest.initial[4..9].iter_mut().zip([0, 1, 2, 3, 0]) {
        group
            .values
            .push(("weight".to_string(), Value::Integer(weight).into()));
    }
    for buyer in 0..4 {
        for seller in [4 + buyer, 4 + (buyer + 1) % 5] {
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
    let used = "adjusting_prices";
    for (name, value) in [
        ("link", text("link")),
        ("known", Value::Integer(2)),
        ("visits", Value::Integer(2)),
        ("plan", text("plan")),
        ("plan_period", text("day")),
        ("shortfall", text("short")),
        ("price_search_ppm", Value::Integer(300_000)),
        ("switch_percent", Value::Integer(1)),
        ("quantity_search_ppm", Value::Integer(500_000)),
        ("search_weight", text("weight")),
        ("fallbacks", text("fallbacks")),
    ] {
        set_parameter(&mut manifest, used, name, value);
    }
    manifest
}

#[test]
fn a_run_with_both_searches_repeats_by_seed_and_survives_a_save_and_load() {
    let sellers = |model: &Model| -> Vec<Value> {
        common::of_type(model.world(), "link")
            .into_iter()
            .map(|link| model.world().property(link, "seller").unwrap())
            .collect()
    };
    for seed in 0..4 {
        let run = || {
            let mut model = Model::start(busy(seed), &market_modules()).unwrap();
            let mut states = vec![];
            let mut moved = 0;
            let mut before = sellers(&model);
            for _ in 1..=30 {
                model.step().unwrap();
                let now = sellers(&model);
                moved += usize::from(now != before);
                before = now;
                states.push((
                    common::observe(&model),
                    format!("{:?}", model.take_events()),
                ));
            }
            (states, moved)
        };
        let (states, moved) = run();
        assert!(moved > 0, "seed {seed}: no link ever moved");
        let (again, _) = run();
        assert!(states == again, "seed {seed}: same seed, different run");

        let mut model = Model::start(busy(seed), &market_modules()).unwrap();
        for _ in 1..=10 {
            model.step().unwrap();
        }
        let mut loaded = Model::load(&model.save().unwrap(), &market_modules()).unwrap();
        for day in 11..=30 {
            loaded.step().unwrap();
            let seen = (
                common::observe(&loaded),
                format!("{:?}", loaded.take_events()),
            );
            assert!(
                seen == states[day - 1],
                "seed {seed}, day {day}: saved and loaded differs"
            );
        }
    }
}

/// One household with a single link (`known` 1) to bakery 1, whose `shortfall` starts at 5;
/// bakeries 1 to 4 have `prices` and search weights `weights`; quantity search is certain, and
/// so is price search with `switch_percent` 0 if `price`.
fn lone(prices: [i64; 4], weights: [i64; 4], price: bool, seed: u64) -> Manifest {
    let mut manifest = shopping([5, 0], Some(1_000_000), seed);
    manifest.initial.pop();
    manifest
        .entity_types
        .iter_mut()
        .find(|entity| entity.name == "bakery")
        .unwrap()
        .properties
        .push(whole("weight"));
    for (group, (price, weight)) in manifest.initial[1..=4]
        .iter_mut()
        .zip(prices.into_iter().zip(weights))
    {
        group.values.retain(|(name, _)| name != "price");
        group
            .values
            .push(("price".to_string(), Value::Integer(price).into()));
        group
            .values
            .push(("weight".to_string(), Value::Integer(weight).into()));
    }
    let used = "adjusting_prices";
    set_parameter(&mut manifest, used, "known", Value::Integer(1));
    set_parameter(&mut manifest, used, "search_weight", text("weight"));
    if price {
        without(&mut manifest, &["switch_ppm"]);
        set_parameter(
            &mut manifest,
            used,
            "price_search_ppm",
            Value::Integer(1_000_000),
        );
        set_parameter(&mut manifest, used, "switch_percent", Value::Integer(0));
    }
    manifest
}

#[test]
fn a_link_moved_by_price_search_the_same_tick_is_not_dropped_by_quantity_search() {
    let id = common::population::id;
    // Bakery 1 (known, price 10, shortfall 5), bakery 2 (price 5, weight 1) is the only unknown
    // seller of positive weight, so price search surely moves the link to it. Quantity search
    // would then see the link (shortfall 5) and, unguarded, move it on, to bakery 1 (weight
    // 1,000) or a bakery of weight 0.
    for seed in 0..20 {
        let found = known_after_a_day(lone([10, 5, 20, 20], [1000, 1, 0, 0], true, seed));
        assert_eq!(found, BTreeSet::from([id(2)]), "seed {seed}");
    }
}

#[test]
fn a_link_reused_for_a_new_seller_is_not_dropped_for_the_shortfall_it_had_with_the_closed_one() {
    let id = common::population::id;
    // Bakery 1 closes before the market; its link (shortfall 5) is reused for one of bakeries
    // 2 to 4, drawn uniformly. The shortfall belonged to a closed seller, so quantity search
    // must leave the new one. Unguarded, it would drop it for another: of the unknown weights
    // 1, 0, 0, bakery 2 would end up with 2/3 of the seeds instead of 1/3. Of 400 seeds, 1/3
    // is 133 (standard deviation 9.4, 4 of them: 95 to 171).
    let mut second = 0;
    for seed in 0..400 {
        let manifest =
            common::deactivating(lone([10, 5, 5, 5], [0, 1, 0, 0], false, seed), &[1], &[]);
        let found = known_after_a_day(manifest);
        assert_eq!(found.len(), 1, "seed {seed}");
        assert!(!found.contains(&id(1)), "seed {seed}: the closed seller");
        second += i64::from(found.contains(&id(2)));
    }
    assert!(
        (95..=171).contains(&second),
        "{second} of 400 ended with bakery 2"
    );
}

#[test]
fn fallbacks_naming_the_household_money_wage_or_plan_is_refused() {
    for name in ["money", "wage", "plan"] {
        let mut manifest = counting_fallbacks([1000, 1000, 3, 1], true, 0);
        set_parameter(&mut manifest, "adjusting_prices", "fallbacks", text(name));
        match Model::start(manifest, &market_modules()).err() {
            Some(ManifestError::Install { module, reason })
                if module == "adjusting_prices" && reason.contains("fallbacks") => {}
            Some(ManifestError::InvalidParameter {
                module, parameter, ..
            }) if module == "adjusting_prices" && parameter == "fallbacks" => {}
            other => panic!("fallbacks names {name}: {other:?}"),
        }
    }
}

/// `shopping`'s household with one link, to a bakery holding 20 loaves (the household wants 1 a
/// day and has money for all: it falls short by 1 on every tick from the 21st), a 21-tick
/// `month` as `search_period`, and `shortfall_sum` kept in the link's `total`. Quantity search
/// is off, so no link moves.
fn running_short_from_tick_21() -> Manifest {
    let mut manifest = shopping([0, 0], None, 0);
    manifest.calendar.periods = vec![econlab_kernel::Period {
        name: "month".to_string(),
        ticks: 21,
    }];
    manifest.initial.pop();
    for (name, value) in &mut manifest.initial[0].values {
        if name == "money" {
            *value = Value::Integer(1000).into();
        }
    }
    manifest.initial[1].stocks = vec![("bread".to_string(), 20)];
    manifest.initial[5]
        .values
        .push(("total".to_string(), Value::Integer(0).into()));
    manifest
        .entity_types
        .iter_mut()
        .find(|entity| entity.name == "link")
        .unwrap()
        .properties
        .push(whole("total"));
    let used = "adjusting_prices";
    set_parameter(&mut manifest, used, "known", Value::Integer(1));
    set_parameter(&mut manifest, used, "search_period", text("month"));
    set_parameter(&mut manifest, used, "shortfall_sum", text("total"));
    manifest
}

#[test]
fn the_shortfall_sum_adds_each_ticks_shortfall_and_restarts_after_the_search_on_the_first_tick_of_a_month()
 {
    let mut model = Model::start(running_short_from_tick_21(), &market_modules()).unwrap();
    let sums: Vec<_> = (0..43)
        .map(|_| {
            model.step().unwrap();
            let links = common::of_type(model.world(), "link");
            assert_eq!(links.len(), 1);
            model.world().property(links[0], "total").unwrap()
        })
        .collect();
    let sum_after = |tick: usize| sums[tick - 1].clone();
    let whole = Value::Integer;
    // Nothing fell short before tick 21; tick 21's shortfall (1) is in the sum after it, ready
    // for tick 22's search.
    assert_eq!(sum_after(20), whole(0));
    assert_eq!(sum_after(21), whole(1));
    // Tick 22's search resets the sum, then its market adds tick 22's own shortfall: tick 21's
    // is gone and tick 22's is the only one.
    assert_eq!(sum_after(22), whole(1));
    // Tick 22's shortfall stays in the sum, with one more each tick, through tick 42.
    assert_eq!(sum_after(23), whole(2));
    assert_eq!(sum_after(42), whole(21));
    // Tick 43's search starts the next month's sum afresh.
    assert_eq!(sum_after(43), whole(1));
}

/// A test module that on `tick`, before the markets, sets the `short` and `total` of the links
/// created first, as one `(short, total)` each. The household and four bakeries come first, so
/// the links are entities 5 and up.
fn setting_links_on(tick: u64, links: &[(i64, i64)]) -> econlab_model::Module {
    SET_LINKS.with(|set| *set.borrow_mut() = (tick, links.to_vec()));
    common::module("set_links", vec![], vec![], vec![], |setup| {
        setup.add_process(common::daily("set_links", "demographics", |t| {
            let (tick, links) = SET_LINKS.with(|set| set.borrow().clone());
            if t.number() == tick {
                let mut tx = t.begin("set_links", None, &[], &[])?;
                for (at, (short, total)) in links.iter().enumerate() {
                    let link = common::population::id(5 + at as u64);
                    tx.set_property(link, "short", Value::Integer(*short))?;
                    tx.set_property(link, "total", Value::Integer(*total))?;
                }
                common::finish(tx)?;
            }
            Ok(())
        }));
        Ok(())
    })
}

thread_local! {
    /// What `set_links` writes: the tick and one `(short, total)` per link.
    static SET_LINKS: std::cell::RefCell<(u64, Vec<(i64, i64)>)> =
        const { std::cell::RefCell::new((0, vec![])) };
}

#[test]
fn quantity_search_on_the_first_tick_of_a_month_weights_sellers_by_the_previous_months_total() {
    // One household knowing A (bakery 1) and B (bakery 2). The market cannot make A fall short
    // by 1 on every tick and B by 7 on tick 10 alone, so a test module writes the state it
    // would have before tick 22's market: sums 21 and 7, and tick 21's own shortfall, 1 at A
    // and 0 at B. Tick 22 drops A for 21/28 = 3/4 of the seeds; weighting by tick 21's shortfall
    // alone would drop A every time.
    let mut modules = market_modules();
    modules.push(setting_links_on(22, &[(1, 21), (0, 7)]));
    // 3/4 of 400 seeds: mean 300, standard deviation 8.7, 4 of them: 265 to 335.
    let mut dropped_a = 0;
    for seed in 0..400 {
        let mut manifest = monthly_search(1, [100; 4], 1_000_000, seed);
        manifest.modules.push(common::uses("set_links"));
        let mut model = Model::start(manifest, &modules).unwrap();
        model.step_days(22);
        let world = model.world();
        let links = common::of_type(world, "link");
        let a = world.property(links[0], "seller").unwrap();
        dropped_a += i64::from(a != Value::Reference(common::population::id(1)));
    }
    assert!(
        (265..=335).contains(&dropped_a),
        "{dropped_a} of 400 dropped the seller that fell short 21 of 28"
    );
}

#[test]
fn with_quantity_search_at_250000_ppm_a_quarter_of_households_drop_a_seller_each_month() {
    // 400 households, each linked to two bakeries with no bread, so one falls short on every
    // day it is visited; the unknown bakeries (ids 402 and 403) have bread. Each household
    // drops a seller on tick 22 with chance 1/4: mean 100, standard deviation 8.7, 4 of them:
    // 65 to 135. Dropping every day would drop nearly all of them within the month.
    let mut model = Model::start(
        monthly_search(400, [0, 0, 100, 100], 250_000, 7),
        &market_modules(),
    )
    .unwrap();
    let new_sellers = |model: &mut Model| {
        let world = model.world();
        common::of_type(world, "link")
            .into_iter()
            .filter(|link| {
                let seller = world.property(*link, "seller").unwrap();
                seller == Value::Reference(common::population::id(402))
                    || seller == Value::Reference(common::population::id(403))
            })
            .count()
    };
    model.step_days(21);
    assert_eq!(
        new_sellers(&mut model),
        0,
        "no household moved before tick 22"
    );
    model.step().unwrap();
    let dropped = new_sellers(&mut model);
    assert!(
        (65..=135).contains(&dropped),
        "{dropped} of 400 households dropped a seller"
    );
    // No link moves again until tick 43, when the next search runs.
    let sellers = |model: &mut Model| -> Vec<String> {
        let world = model.world();
        common::of_type(world, "link")
            .into_iter()
            .map(|link| format!("{:?}", world.property(link, "seller")))
            .collect()
    };
    let after_22 = sellers(&mut model);
    for tick in 23..=42 {
        model.step().unwrap();
        assert_eq!(sellers(&mut model), after_22, "tick {tick}");
    }
    model.step().unwrap();
    assert_ne!(sellers(&mut model), after_22, "tick 43 searches");
}

#[test]
fn a_link_moved_on_a_search_tick_has_a_sum_of_only_that_ticks_shortfall_at_its_new_seller() {
    // Every bakery has no bread, so any seller visited falls short by 1. Quantity search always
    // on: on tick 22 links move, and after that tick every link's sum is exactly its own
    // `short` (the sum of tick 22 alone), whatever it held before.
    let mut moved = 0;
    for seed in 0..16 {
        let mut model = Model::start(
            monthly_search(1, [0; 4], 1_000_000, seed),
            &market_modules(),
        )
        .unwrap();
        model.step_days(21);
        let before: Vec<_> = common::of_type(model.world(), "link")
            .into_iter()
            .map(|link| model.world().property(link, "seller").unwrap())
            .collect();
        model.step().unwrap();
        let world = model.world();
        for (link, was) in common::of_type(world, "link").into_iter().zip(before) {
            let (short, total) = (
                world.property(link, "short").unwrap(),
                world.property(link, "total").unwrap(),
            );
            assert_eq!(total, short, "seed {seed}: the link's sum");
            moved += usize::from(world.property(link, "seller").unwrap() != was);
        }
    }
    assert!(moved > 0, "no link moved on tick 22");
}

/// A test module that closes bakery 1 on tick 10, before the markets.
fn closing_bakery_1_on_tick_10() -> econlab_model::Module {
    common::module("close_on_tick_10", vec![], vec![], vec![], |setup| {
        setup.add_process(common::daily("close_on_tick_10", "demographics", |tick| {
            if tick.number() == 10 {
                let mut tx = tick.begin("close_on_tick_10", None, &[], &[])?;
                tx.set_status(common::population::id(1), econlab_kernel::Status::Inactive)?;
                common::finish(tx)?;
            }
            Ok(())
        }));
        Ok(())
    })
}

#[test]
fn a_link_reused_by_the_daily_top_up_starts_its_shortfall_sum_at_0() {
    // One household knows bakeries 1 and 2, which have no bread, so whichever it visits falls
    // short by 1; bakeries 3 and 4 have bread. Bakery 1 closes on tick 10 and the top-up
    // rewrites its link to bakery 3 or 4, which cannot fall short: the sum must then be 0, not
    // what bakery 1 fell short before. Quantity search is off.
    let mut manifest = monthly_search(1, [0, 0, 100, 100], 0, 0);
    manifest.modules.push(common::uses("close_on_tick_10"));
    let mut modules = market_modules();
    modules.push(closing_bakery_1_on_tick_10());
    let mut model = Model::start(manifest, &modules).unwrap();
    let sums = |model: &mut Model| -> Vec<(Value, Value)> {
        let world = model.world();
        common::of_type(world, "link")
            .into_iter()
            .map(|link| {
                (
                    world.property(link, "seller").unwrap(),
                    world.property(link, "total").unwrap(),
                )
            })
            .collect()
    };
    let seller = |at| Value::Reference(common::population::id(at));
    model.step_days(9);
    let before = sums(&mut model);
    assert_eq!(before[0].0, seller(1));
    assert!(
        matches!(before[0].1, Value::Integer(n) if n > 0),
        "the closing bakery fell short before tick 10: {before:?}"
    );
    for tick in 10..=21 {
        model.step().unwrap();
        let link = &sums(&mut model)[0];
        assert!(
            link.0 == seller(3) || link.0 == seller(4),
            "tick {tick}: {link:?}"
        );
        assert_eq!(
            link.1,
            Value::Integer(0),
            "tick {tick}: the new seller's sum"
        );
    }
}

/// A test module that sets household 0 inactive on tick 10 and active again on tick 15, before
/// the markets.
fn household_0_away_from_tick_10_to_14() -> econlab_model::Module {
    common::module("away", vec![], vec![], vec![], |setup| {
        setup.add_process(common::daily("away", "demographics", |tick| {
            let status = match tick.number() {
                10 => econlab_kernel::Status::Inactive,
                15 => econlab_kernel::Status::Active,
                _ => return Ok(()),
            };
            let mut tx = tick.begin("away", None, &[], &[])?;
            tx.set_status(common::population::id(0), status)?;
            common::finish(tx)?;
            Ok(())
        }));
        Ok(())
    })
}

#[test]
fn while_a_household_is_inactive_its_links_shortfall_sums_do_not_grow() {
    // The household's two bakeries have no bread, so whichever it visits falls short by 1 and
    // the sums grow every tick it is active; it is away for ticks 10 to 14.
    for seed in 0..8 {
        let mut manifest = monthly_search(1, [0, 0, 100, 100], 0, seed);
        manifest.modules.push(common::uses("away"));
        let mut modules = market_modules();
        modules.push(household_0_away_from_tick_10_to_14());
        let mut model = Model::start(manifest, &modules).unwrap();
        let total = |model: &mut Model| -> i64 {
            let world = model.world();
            common::of_type(world, "link")
                .into_iter()
                .map(|link| match world.property(link, "total") {
                    Ok(Value::Integer(n)) => n,
                    other => panic!("{other:?}"),
                })
                .sum()
        };
        model.step_days(9);
        let at_9 = total(&mut model);
        assert_eq!(at_9, 9, "seed {seed}: one shortfall a day on ticks 1 to 9");
        for tick in 10..=14 {
            model.step().unwrap();
            assert_eq!(total(&mut model), at_9, "seed {seed}, tick {tick}: away");
        }
        model.step_days(7);
        assert_eq!(total(&mut model), at_9 + 7, "seed {seed}: ticks 15 to 21");
    }
}

#[test]
fn a_search_period_of_a_day_changes_no_link_on_any_tick() {
    // Price search and quantity search both on, over 43 ticks: the unknown bakeries are cheaper,
    // and the known ones have no bread, so links move on many ticks. The run with a period also
    // keeps `shortfall_sum`, which a one-tick period holds to the last tick's shortfall.
    let searching = |seed, period: bool| {
        let mut manifest = monthly_search(5, [0, 0, 100, 100], 500_000, seed);
        for group in &mut manifest.initial[5 + 2..5 + 4] {
            for (name, value) in &mut group.values {
                if name == "price" {
                    *value = Value::Integer(2).into();
                }
            }
        }
        let used = manifest
            .modules
            .iter_mut()
            .find(|used| used.id == "adjusting_prices")
            .unwrap();
        used.parameters.retain(|(name, _)| {
            !["shortfall_sum", "search_period", "switch_ppm"].contains(&name.as_str())
        });
        let used = "adjusting_prices";
        set_parameter(
            &mut manifest,
            used,
            "price_search_ppm",
            Value::Integer(300_000),
        );
        set_parameter(&mut manifest, used, "switch_percent", Value::Integer(1));
        if period {
            set_parameter(&mut manifest, used, "search_period", text("day"));
            set_parameter(&mut manifest, used, "shortfall_sum", text("total"));
        }
        manifest
    };
    let mut moved = 0;
    for seed in 0..4 {
        let without = links_each_day(searching(seed, false), 43);
        let with = links_each_day(searching(seed, true), 43);
        assert_eq!(with, without, "seed {seed}");
        moved += without.windows(2).filter(|days| days[0] != days[1]).count();
    }
    assert!(moved > 0, "no link ever moved");
}

#[test]
fn a_shortfall_sum_that_would_overflow_stops_the_run_with_an_error() {
    // Tick 1's search resets every sum, so on tick 2 a test module sets both links' sums to the
    // largest whole number: tick 2's shortfall (1, at the bakery visited) cannot be added.
    let mut manifest = monthly_search(1, [0, 0, 100, 100], 0, 0);
    manifest.modules.push(common::uses("set_links"));
    let mut modules = market_modules();
    modules.push(setting_links_on(2, &[(0, i64::MAX), (0, i64::MAX)]));
    let mut model = Model::start(manifest, &modules).unwrap();
    let (days, failure) = model.step_days(2);
    let failure = failure.unwrap_or_else(|| panic!("no failure; days run: {days:?}"));
    assert!(failure.contains("too large"), "{failure}");
}

/// A test module that sets household 0 inactive on tick 15 and active again on tick 31, before
/// the markets: it is away across the search on tick 22.
fn household_0_away_across_tick_22() -> econlab_model::Module {
    common::module("away_22", vec![], vec![], vec![], |setup| {
        setup.add_process(common::daily("away_22", "demographics", |tick| {
            let status = match tick.number() {
                15 => econlab_kernel::Status::Inactive,
                31 => econlab_kernel::Status::Active,
                _ => return Ok(()),
            };
            let mut tx = tick.begin("away_22", None, &[], &[])?;
            tx.set_status(common::population::id(0), status)?;
            common::finish(tx)?;
            Ok(())
        }));
        Ok(())
    })
}

#[test]
fn a_household_inactive_across_a_search_tick_has_its_sums_reset_and_they_grow_again_once_active() {
    // Its two bakeries have no bread, so one link falls short by 1 on each active tick.
    for seed in 0..4 {
        let mut manifest = monthly_search(1, [0, 0, 100, 100], 0, seed);
        manifest.modules.push(common::uses("away_22"));
        let mut modules = market_modules();
        modules.push(household_0_away_across_tick_22());
        let mut model = Model::start(manifest, &modules).unwrap();
        let total = |model: &mut Model| -> i64 {
            let world = model.world();
            common::of_type(world, "link")
                .into_iter()
                .map(|link| match world.property(link, "total") {
                    Ok(Value::Integer(n)) => n,
                    other => panic!("{other:?}"),
                })
                .sum()
        };
        model.step_days(14);
        assert_eq!(total(&mut model), 14, "seed {seed}: before it went away");
        for tick in 15..=30 {
            model.step().unwrap();
            let expected = if tick < 22 { 14 } else { 0 };
            assert_eq!(total(&mut model), expected, "seed {seed}, tick {tick}");
        }
        model.step_days(5);
        assert_eq!(total(&mut model), 5, "seed {seed}: ticks 31 to 35");
    }
}
