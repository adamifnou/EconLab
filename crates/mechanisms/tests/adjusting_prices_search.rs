//! Goods search on `adjusting_prices`: households know k sellers, kept as link entities.

use std::collections::BTreeSet;

use econlab_kernel::{EntityId, EntityType, Property, Value, ValueType, World};
use econlab_model::{Manifest, ManifestError, Model};

mod common;
use common::{adjusting_manifest, deactivating, market_modules, of_type, set_parameter};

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

/// Three households and `shops` bakeries (positions 3 and up) that know `known` sellers each.
fn searching(shops: usize, known: i64, seed: u64) -> Manifest {
    let mut manifest =
        adjusting_manifest((0, 0), seed, &[(0, 100, 0, 1); 3], &vec![(0, 0, 5); shops]);
    manifest.entity_types.push(EntityType {
        name: "link".to_string(),
        version: 1,
        properties: vec![reference("buyer"), reference("seller")],
    });
    set_parameter(
        &mut manifest,
        "adjusting_prices",
        "link",
        Value::String("link".to_string()),
    );
    set_parameter(
        &mut manifest,
        "adjusting_prices",
        "known",
        Value::Integer(known),
    );
    manifest
}

/// Every link as (buyer, seller), in entity order.
fn links(world: &World) -> Vec<(EntityId, EntityId)> {
    let end = |id, name| match world.property(id, name) {
        Ok(Value::Reference(to)) => to,
        other => panic!("{other:?}"),
    };
    of_type(world, "link")
        .into_iter()
        .map(|id| (end(id, "buyer"), end(id, "seller")))
        .collect()
}

fn first_day(manifest: Manifest) -> Vec<(EntityId, EntityId)> {
    let mut model = Model::start(manifest, &market_modules()).unwrap();
    model.step().unwrap();
    links(model.world())
}

#[test]
fn after_the_first_day_each_household_knows_k_distinct_active_sellers() {
    for seed in 0..8 {
        // Ten bakeries, one of them (position 5) switched off before the market.
        let manifest = || deactivating(searching(10, 3, seed), &[5], &[]);
        let model = Model::start(manifest(), &market_modules()).unwrap();
        let ids: Vec<_> = of_type(model.world(), "household");
        let sellers: BTreeSet<_> = of_type(model.world(), "bakery").into_iter().collect();
        let off = of_type(model.world(), "bakery")[2];
        let found = first_day(manifest());
        for household in &ids {
            let known: Vec<_> = found
                .iter()
                .filter(|l| l.0 == *household)
                .map(|l| l.1)
                .collect();
            let distinct: BTreeSet<_> = known.iter().copied().collect();
            assert_eq!(known.len(), 3, "seed {seed}");
            assert_eq!(distinct.len(), 3, "seed {seed}");
            assert!(
                distinct.is_subset(&sellers) && !distinct.contains(&off),
                "seed {seed}"
            );
        }
        assert_eq!(found.len(), 9, "seed {seed}");
        assert_eq!(found, first_day(manifest()), "same seed, same links");

        // Fewer sellers than k: each household links to all of them, once.
        let found = first_day(searching(2, 3, seed));
        assert_eq!(found.len(), 6, "seed {seed}");
        for household in &ids {
            let distinct: BTreeSet<_> = found
                .iter()
                .filter(|l| l.0 == *household)
                .map(|l| l.1)
                .collect();
            assert_eq!(distinct.len(), 2, "seed {seed}");
        }
    }
}

/// One household (id 0, wants `wanted`, holds 100) knowing the sellers at `known`, among bakeries
/// with (bread, price) created as ids 1, 2, 3; seller 3 is never known.
fn knowing(wanted: i64, shops: [(i64, i64); 3], known: [u64; 2], seed: u64) -> Manifest {
    let producers: Vec<_> = shops
        .iter()
        .map(|(bread, price)| (0, *bread, *price))
        .collect();
    let mut manifest = searching(0, 2, seed);
    let mut plain = adjusting_manifest((0, 0), seed, &[(wanted, 100, 0, 1)], &producers);
    plain.entity_types = manifest.entity_types;
    plain.modules = manifest.modules;
    manifest = plain;
    // The unknown seller is cheaper, but nobody may switch to it.
    set_parameter(
        &mut manifest,
        "adjusting_prices",
        "switch_ppm",
        Value::Integer(1_000_000),
    );
    for seller in known {
        manifest.initial.push(econlab_model::EntityGroup {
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
    manifest
}

#[test]
fn households_buy_only_from_known_sellers_cheapest_first_and_ties_by_identifier() {
    // (wanted, shops as (bread, price), known sellers, bread bought from ids 1, 2 and 3)
    let cases = [
        (5, [(10, 5), (2, 3), (10, 1)], [1, 2], [3, 2, 0]),
        (1, [(1, 3), (1, 3), (10, 1)], [2, 1], [1, 0, 0]),
    ];
    for (wanted, shops, known, bought) in cases {
        for seed in 0..8 {
            let mut model =
                Model::start(knowing(wanted, shops, known, seed), &market_modules()).unwrap();
            model.step().unwrap();
            let world = model.world();
            for (at, bought) in bought.iter().enumerate() {
                let shop = common::population::id(1 + at as u64);
                let held = shops[at].0 - bought;
                assert_eq!(
                    world.stock(shop, "bread"),
                    Ok(held),
                    "shop {shop:?}, seed {seed}"
                );
            }
            let paid: i64 = (0..3).map(|at| bought[at] * shops[at].1).sum();
            let buyer = common::population::id(0);
            assert_eq!(common::money_of(world, buyer), 100 - paid, "seed {seed}");
        }
    }
}

/// A test module that gives the bakery (id 4) `day % 4` loaves at the start of each day.
fn restocking() -> econlab_model::Module {
    common::module("restock", vec![], vec![], vec![], |setup| {
        setup.add_process(common::daily("restock", "demographics", |tick| {
            let loaves = (tick.number() % 4) as i64;
            if loaves > 0 {
                let mut tx = tick.begin("restock", None, &[], &[])?;
                tx.add(common::population::id(4), "bread", loaves)?;
                common::finish(tx)?;
            }
            Ok(())
        }));
        Ok(())
    })
}

/// Four households, each wanting 1 with 1,000, all knowing the one bakery (price 1), which is
/// restocked every day.
fn scarce(seed: u64) -> Manifest {
    let mut manifest = adjusting_manifest((0, 0), seed, &[(1, 1000, 0, 1); 4], &[(0, 0, 1)]);
    let searching = searching(1, 1, seed);
    manifest.entity_types = searching.entity_types;
    manifest.modules = searching.modules;
    manifest.modules.push(common::uses("restock"));
    manifest
}

/// For each of `days` days, which of the four households (ids 0 to 3) got a loaf.
fn served(seed: u64, days: usize) -> Vec<[bool; 4]> {
    let mut modules = market_modules();
    modules.push(restocking());
    let mut model = Model::start(scarce(seed), &modules).unwrap();
    let mut money = [1000; 4];
    (0..days)
        .map(|_| {
            model.step().unwrap();
            let mut got = [false; 4];
            for (buyer, before) in money.iter_mut().enumerate() {
                let after = common::money_of(model.world(), common::population::id(buyer as u64));
                got[buyer] = after < *before;
                *before = after;
            }
            got
        })
        .collect()
}

#[test]
fn every_buyers_mean_position_in_a_new_keyed_random_order_each_day_is_2_5() {
    // Day d the bakery holds d % 4 loaves, so a buyer is unserved exactly when its position in
    // the order is above d % 4. Its position is estimated as 4 on an unserved day and 0 on a
    // served one: since d % 4 is 0, 1, 2 or 3 equally often, the expected value is
    // sum over s of P(position > s) = 1 + 3/4 + 1/2 + 1/4 = 2.5 (a day with no loaf counts as
    // unserved, since nobody is).
    const DAYS: usize = 400;
    let days = served(7, DAYS);
    assert_eq!(days, served(7, DAYS), "same seed, same orders");
    for (day, got) in days.iter().enumerate() {
        assert_eq!(
            got.iter().filter(|g| **g).count(),
            (day + 1) % 4,
            "day {}",
            day + 1
        );
    }
    // Each day contributes 4 with probability p = (4 - s) / 4, so its variance is 16 p (1 - p):
    // 0, 3, 4, 3 for s = 0..3, 2.5 on average. A mean of 400 days has variance 2.5 / 400, so a
    // standard deviation of about 0.079; the interval is six of them, 2.5 plus or minus 0.48.
    for buyer in 0..4 {
        let total: i64 = days
            .iter()
            .enumerate()
            .map(|(_, got)| if got[buyer] { 0 } else { 4 })
            .sum();
        let mean = total as f64 / DAYS as f64;
        assert!(
            (2.02..=2.98).contains(&mean),
            "buyer {buyer}: mean position {mean}"
        );
    }
}

/// One household (id 0, buys nothing) knowing bakery 1 (price `old`), with bakery 2 (price `new`)
/// unknown; k is 1, so each day's draw is forced.
fn comparing(old: i64, new: i64, switch_ppm: i64, seed: u64) -> Manifest {
    let producers = [(0, 0, old), (0, 0, new)];
    let mut manifest = adjusting_manifest((0, 0), seed, &[(0, 100, 0, 1)], &producers);
    let searching = searching(0, 1, seed);
    manifest.entity_types = searching.entity_types;
    manifest.modules = searching.modules;
    set_parameter(
        &mut manifest,
        "adjusting_prices",
        "switch_ppm",
        Value::Integer(switch_ppm),
    );
    manifest.initial.push(econlab_model::EntityGroup {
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

#[test]
fn a_household_switches_to_an_unknown_seller_only_if_its_price_is_below_the_threshold() {
    // (old price, new price, switch_ppm, switches): the rule is
    // new * 1,000,000 < old * (1,000,000 - switch_ppm).
    let cases = [
        (100, 50, 0, true),
        (100, 99, 0, true),
        (100, 100, 0, false),
        (100, 101, 0, false),
        (100, 89, 100_000, true),
        (100, 90, 100_000, false),
        (100, 91, 100_000, false),
        (100, 50, 1_000_000, false),
    ];
    for (old, new, ppm, switches) in cases {
        for seed in 0..8 {
            let mut model =
                Model::start(comparing(old, new, ppm, seed), &market_modules()).unwrap();
            model.step().unwrap();
            let world = model.world();
            let found = links(world);
            let want = common::population::id(if switches { 2 } else { 1 });
            let row = format!("{old} -> {new} at {ppm} ppm, seed {seed}");
            assert_eq!(found, vec![(common::population::id(0), want)], "{row}");
        }
    }
}

/// A test module that, on day 2 before the markets, closes bakery 2 and creates an active household.
fn day_two() -> econlab_model::Module {
    common::module("day_two", vec![], vec![], vec![], |setup| {
        setup.add_process(common::daily("day_two", "demographics", |tick| {
            if tick.number() == 2 {
                let mut tx = tick.begin("day_two", None, &[], &[])?;
                tx.set_status(common::population::id(2), econlab_kernel::Status::Inactive)?;
                let whole = |name, n| (name, Value::Integer(n));
                let newcomer = tx.create_entity(
                    "household",
                    &[
                        whole("wanted", 0),
                        whole("money", 100),
                        whole("hours", 0),
                        whole("wage", 1),
                    ],
                )?;
                tx.set_status(newcomer, econlab_kernel::Status::Active)?;
                common::finish(tx)?;
            }
            Ok(())
        }));
        Ok(())
    })
}

#[test]
fn links_to_closed_sellers_are_replaced_and_a_newcomer_gets_k_links() {
    // Households 0 and 1 know two of the bakeries 2 to 5 each, both know bakery 2, which closes
    // on day 2, when a third household appears.
    for seed in 0..8 {
        let producers = [(0, 0, 5); 4];
        let mut manifest = adjusting_manifest((0, 0), seed, &[(0, 100, 0, 1); 2], &producers);
        let searching = searching(0, 2, seed);
        manifest.entity_types = searching.entity_types;
        manifest.modules = searching.modules;
        manifest.modules.push(common::uses("day_two"));
        // Nobody may switch, so that only the replacement of dead links can change them.
        set_parameter(
            &mut manifest,
            "adjusting_prices",
            "switch_ppm",
            Value::Integer(1_000_000),
        );
        for (buyer, seller) in [(0, 2), (0, 3), (1, 2), (1, 4)] {
            manifest.initial.push(econlab_model::EntityGroup {
                entity_type: "link".to_string(),
                count: 1,
                values: vec![
                    (
                        "buyer".to_string(),
                        Value::Reference(common::population::id(buyer)).into(),
                    ),
                    (
                        "seller".to_string(),
                        Value::Reference(common::population::id(seller)).into(),
                    ),
                ],
                stocks: vec![],
            });
        }
        let mut modules = market_modules();
        modules.push(day_two());
        let mut model = Model::start(manifest, &modules).unwrap();
        model.step().unwrap();
        model.step().unwrap();
        let world = model.world();
        let active = |id| world.status(id) == Ok(econlab_kernel::Status::Active);
        let households: Vec<_> = of_type(world, "household")
            .into_iter()
            .filter(|h| active(*h))
            .collect();
        assert_eq!(households.len(), 3, "seed {seed}: the newcomer");
        let live: Vec<_> = of_type(world, "link")
            .into_iter()
            .filter(|l| active(*l))
            .map(
                |l| match (world.property(l, "buyer"), world.property(l, "seller")) {
                    (Ok(Value::Reference(buyer)), Ok(Value::Reference(seller))) => (buyer, seller),
                    other => panic!("{other:?}"),
                },
            )
            .collect();
        for household in households {
            let own: Vec<_> = live
                .iter()
                .filter(|l| l.0 == household)
                .map(|l| l.1)
                .collect();
            let open: BTreeSet<_> = own.iter().copied().filter(|s| active(*s)).collect();
            assert_eq!(open.len(), 2, "seed {seed}, {household:?} knows {own:?}");
            assert!(own.len() <= 2, "seed {seed}, {household:?} holds {own:?}");
        }
    }
}

/// Refuses these changes to a manifest that has the link type and valid options.
fn with_link(manifest: &mut Manifest, known: Option<i64>, switch_ppm: Option<i64>) {
    let link = searching(0, 1, 0).entity_types.pop().unwrap();
    manifest.entity_types.push(link);
    let used = "adjusting_prices";
    set_parameter(manifest, used, "link", Value::String("link".to_string()));
    for (name, value) in [("known", known), ("switch_ppm", switch_ppm)] {
        if let Some(value) = value {
            set_parameter(manifest, used, name, Value::Integer(value));
        }
    }
}

#[test]
fn search_options_are_refused_when_the_link_type_or_the_other_options_are_wrong() {
    let cases: Vec<(&str, Box<dyn Fn(&mut Manifest)>, &str)> = vec![
        (
            "valid",
            Box::new(|m| with_link(m, Some(3), Some(100_000))),
            "",
        ),
        (
            "unknown link type",
            Box::new(|m| {
                with_link(m, Some(3), None);
                set_parameter(
                    m,
                    "adjusting_prices",
                    "link",
                    Value::String("nowhere".into()),
                );
            }),
            "nowhere",
        ),
        (
            "buyer missing",
            Box::new(|m| {
                with_link(m, Some(3), None);
                common::without_property(m, "link", "buyer");
            }),
            "buyer",
        ),
        (
            "seller missing",
            Box::new(|m| {
                with_link(m, Some(3), None);
                common::without_property(m, "link", "seller");
            }),
            "seller",
        ),
        (
            "buyer not mutable",
            Box::new(|m| {
                with_link(m, Some(3), None);
                common::change_property(m, "link", "buyer", |p| p.mutable = false);
            }),
            "buyer",
        ),
        (
            "seller not a reference",
            Box::new(|m| {
                with_link(m, Some(3), None);
                common::change_property(m, "link", "seller", |p| {
                    p.value_type = ValueType::Boolean;
                    p.default = Value::Boolean(false).into();
                });
            }),
            "seller",
        ),
        (
            "known missing",
            Box::new(|m| with_link(m, None, None)),
            "known",
        ),
        (
            "known 0",
            Box::new(|m| with_link(m, Some(0), None)),
            "known",
        ),
        (
            "known without link",
            Box::new(|m| set_parameter(m, "adjusting_prices", "known", Value::Integer(3))),
            "known",
        ),
        (
            "switch_ppm without link",
            Box::new(|m| set_parameter(m, "adjusting_prices", "switch_ppm", Value::Integer(5))),
            "switch_ppm",
        ),
        (
            "switch_ppm over 1,000,000",
            Box::new(|m| with_link(m, Some(3), Some(1_000_001))),
            "switch_ppm",
        ),
    ];
    let mut wrong = vec![];
    for (case, change, word) in cases {
        match (common::refusal("adjusting_prices", change), word) {
            (None, "") => {}
            (Some(ManifestError::Install { module, reason }), word)
                if !word.is_empty() && module == "adjusting_prices" && reason.contains(word) => {}
            (
                Some(ManifestError::InvalidParameter {
                    module, parameter, ..
                }),
                word,
            ) if module == "adjusting_prices" && parameter == word => {}
            (other, _) => wrong.push(format!("{case}: {other:?}")),
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Four households that know two of three bakeries, whose prices move 5% a day, switching
/// freely; bakery 4 is restocked daily.
fn searching_village(seed: u64) -> Manifest {
    let producers = [(0, 0, 50), (0, 0, 60), (0, 0, 70)];
    let mut manifest = adjusting_manifest((5, 5), seed, &[(1, 1000, 0, 1); 4], &producers);
    let searching = searching(0, 2, seed);
    manifest.entity_types = searching.entity_types;
    manifest.modules = searching.modules;
    manifest.modules.push(common::uses("restock"));
    manifest
}

#[test]
fn a_search_run_saved_after_day_10_and_loaded_matches_an_uninterrupted_run_to_day_30() {
    let modules = || {
        let mut modules = market_modules();
        modules.push(restocking());
        modules
    };
    for seed in 0..4 {
        let mut whole = Model::start(searching_village(seed), &modules()).unwrap();
        let mut states = vec![];
        for _ in 1..=30 {
            whole.step().unwrap();
            states.push((
                common::observe(&whole),
                format!("{:?}", whole.take_events()),
            ));
        }
        let mut model = Model::start(searching_village(seed), &modules()).unwrap();
        for _ in 1..=10 {
            model.step().unwrap();
        }
        let mut loaded = Model::load(&model.save().unwrap(), &modules()).unwrap();
        for day in 11..=30 {
            loaded.step().unwrap();
            let seen = (
                common::observe(&loaded),
                format!("{:?}", loaded.take_events()),
            );
            assert!(seen == states[day - 1], "seed {seed}, day {day}");
        }
    }
}

#[test]
fn known_given_as_a_household_property_gives_each_household_its_own_k() {
    for seed in 0..8 {
        let mut manifest = searching(6, 1, seed);
        set_parameter(
            &mut manifest,
            "adjusting_prices",
            "known",
            Value::String("k".to_string()),
        );
        let household = manifest
            .entity_types
            .iter_mut()
            .find(|entity| entity.name == "household")
            .unwrap();
        let mut property = household.properties[0].clone();
        property.name = "k".to_string();
        property.value_type = ValueType::Integer {
            min: Some(1),
            max: None,
        };
        property.default = Value::Integer(1).into();
        household.properties.push(property);
        for (group, k) in manifest.initial.iter_mut().take(3).zip([1, 3, 5]) {
            group
                .values
                .push(("k".to_string(), Value::Integer(k).into()));
        }
        let found = first_day(manifest);
        let counts: Vec<usize> = (0..3)
            .map(|buyer| {
                found
                    .iter()
                    .filter(|l| l.0 == common::population::id(buyer))
                    .count()
            })
            .collect();
        assert_eq!(counts, [1, 3, 5], "seed {seed}");
    }
}
