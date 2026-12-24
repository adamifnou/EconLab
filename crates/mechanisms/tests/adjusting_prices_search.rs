//! Goods search on `adjusting_prices`: households know k sellers, kept as link entities.

use std::collections::BTreeSet;

use econlab_kernel::{EntityId, EntityType, Property, Value, ValueType, World};
use econlab_model::{Manifest, Model};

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
