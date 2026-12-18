//! Newcomers made during a run draw their ranged defaults from the kernel's "defaults" stream,
//! keyed by their own id and the property's position (ticket 30).

use econlab_kernel::{DefaultValue, EntityId, Property, Random, Value, ValueType, World};
use econlab_model::{Between, GroupValue, Manifest, Model};

mod common;
use common::business::{Bakery, Plan, business_manifest};
use common::population::{home, person, row, spec};
use common::{market_modules, observe, set_parameter};

const LOW: i64 = 1_000;
const HIGH: i64 = 2_000_000;

fn whole() -> ValueType {
    ValueType::Integer {
        min: None,
        max: None,
    }
}

fn ranged(name: &str, default: DefaultValue) -> Property {
    Property {
        name: name.to_string(),
        value_type: whole(),
        optional: false,
        default,
        unit: None,
        mutable: true,
    }
}

/// Gives `entity_type` a last property "luck", defaulting to a draw from LOW..=HIGH.
fn with_luck(manifest: &mut Manifest, entity_type: &str) {
    let kind = manifest
        .entity_types
        .iter_mut()
        .find(|kind| kind.name == entity_type)
        .unwrap();
    kind.properties.push(ranged(
        "luck",
        DefaultValue::Between {
            low: LOW,
            high: HIGH,
        },
    ));
}

fn position(manifest: &Manifest, entity_type: &str, property: &str) -> u64 {
    let kind = manifest
        .entity_types
        .iter()
        .find(|kind| kind.name == entity_type)
        .unwrap();
    kind.properties
        .iter()
        .position(|p| p.name == property)
        .unwrap() as u64
}

fn drawn(manifest: &Manifest, entity_type: &str, id: EntityId) -> i64 {
    Random::new(manifest.seed, "defaults")
        .for_entity(id)
        .split(position(manifest, entity_type, "luck"))
        .between(LOW, HIGH)
        .unwrap()
}

fn luck(world: &World, id: EntityId) -> i64 {
    match world.property(id, "luck").unwrap() {
        Value::Integer(n) => n,
        other => panic!("{other:?}"),
    }
}

/// Entities of this type made after the start.
fn newcomers(world: &World, entity_type: &str) -> Vec<EntityId> {
    world
        .entity_ids()
        .filter(|id| world.type_name(*id) == Ok(entity_type) && world.created_at(*id).unwrap() > 0)
        .collect()
}

/// Ten households of two adults and a teenager who comes of age during the run. Every household
/// has ranged "luck" and a ranged "need" (which population sets itself); persons have "luck".
/// `group_range` gives the starting households a group `Between` for "luck".
fn population_world(seed: u64, group_range: Option<(i64, i64)>) -> Manifest {
    let mut world = spec();
    world.seed = seed;
    world.money = true;
    world.rows = vec![row(0, 0, 0, 2, 0), row(20, 30_000, 0, 3, 8)];
    world.homes = vec![home(101, 7); 10];
    world.people = (0..30)
        .map(|n| person(if n % 3 == 2 { -7_000 } else { -9_000 }, Some(n / 3)))
        .collect();
    let mut manifest = world.manifest();
    with_luck(&mut manifest, "household");
    with_luck(&mut manifest, "person");
    let household = manifest
        .entity_types
        .iter_mut()
        .find(|kind| kind.name == "household")
        .unwrap();
    household.properties[0].default = DefaultValue::Between {
        low: 1_000,
        high: 2_000,
    };
    if let Some((low, high)) = group_range {
        for group in &mut manifest.initial {
            if group.entity_type == "household" {
                group.values.push((
                    "luck".to_string(),
                    GroupValue::Between(Between { low, high }),
                ));
            }
        }
    }
    manifest
}

fn run_days(manifest: &Manifest, days: u32) -> Model {
    let mut model = Model::start(manifest.clone(), &market_modules()).unwrap();
    let (_, error) = model.step_days(days);
    assert_eq!(error, None);
    model
}

#[test]
fn households_and_babies_made_by_population_draw_their_ranged_defaults() {
    let manifest = population_world(3, None);
    let model = run_days(&manifest, 400);
    let world = model.world();

    let households = newcomers(world, "household");
    let babies = newcomers(world, "person");
    assert!(!households.is_empty() && !babies.is_empty());
    for id in households {
        assert_eq!(luck(world, id), drawn(&manifest, "household", id), "{id:?}");
        // `need` is a ranged default of 1_000..=2_000, but population sets it itself.
        let need = world.property(id, "need").unwrap();
        assert!(matches!(need, Value::Integer(n) if n < 1_000), "{need:?}");
    }
    for id in babies {
        assert_eq!(luck(world, id), drawn(&manifest, "person", id), "{id:?}");
    }
}

#[test]
fn a_newcomers_draw_depends_only_on_its_id_and_property() {
    let plain = population_world(3, None);
    let shifted = population_world(3, Some((0, 7)));
    let (a, b) = (run_days(&plain, 400), run_days(&shifted, 400));

    let (households, others) = (
        newcomers(a.world(), "household"),
        newcomers(b.world(), "household"),
    );
    assert!(!households.is_empty());
    assert_eq!(households, others);
    for id in households {
        assert_eq!(luck(a.world(), id), luck(b.world(), id), "{id:?}");
    }
    // The starting households did change, so the draws elsewhere did shift.
    let first = a.world().living("household").next().unwrap();
    assert!(luck(b.world(), first) <= 7);
    assert!(luck(a.world(), first) >= LOW);

    assert_eq!(observe(&run_days(&plain, 400)), observe(&a));
}

#[test]
fn a_population_run_saved_and_loaded_after_a_birth_and_a_new_household_matches_an_uninterrupted_one()
 {
    let manifest = population_world(3, None);
    let whole_run = run_days(&manifest, 700);

    let first = run_days(&manifest, 400);
    assert!(!newcomers(first.world(), "household").is_empty());
    assert!(!newcomers(first.world(), "person").is_empty());
    let mut loaded = Model::load(&first.save().unwrap(), &market_modules()).unwrap();
    let (_, error) = loaded.step_days(300);
    assert_eq!(error, None);

    assert_eq!(observe(&loaded), observe(&whole_run));
}

/// The business world with ranged "luck" on bakeries: 3 households (two can pay the stake of 5)
/// found a business each day.
fn business_world(seed: u64) -> Manifest {
    let plan = Plan {
        hours_per_capital: 2,
        labour_per_capital: 2,
        invest: 25,
    };
    let bakery = Bakery {
        money: 0,
        bread: 0,
        capital: 0,
    };
    let mut manifest = business_manifest(&plan, &bakery);
    let household = |money: i64| econlab_model::EntityGroup {
        entity_type: "household".to_string(),
        count: 1,
        values: vec![("money".to_string(), Value::Integer(money).into())],
        stocks: vec![],
    };
    let rest = manifest.initial.split_off(1);
    manifest.initial = vec![household(50), household(3), household(7)];
    manifest.initial.extend(rest);
    set_parameter(&mut manifest, "business", "stake", Value::Integer(5));
    set_parameter(
        &mut manifest,
        "business",
        "founding",
        Value::Integer(100_000),
    );
    manifest.seed = seed;
    with_luck(&mut manifest, "bakery");
    manifest
}

#[test]
fn a_business_founded_by_business_draws_its_ranged_defaults() {
    let manifest = business_world(5);
    let model = run_days(&manifest, 3);

    let founded = newcomers(model.world(), "bakery");
    assert!(!founded.is_empty());
    for id in founded {
        assert_eq!(
            luck(model.world(), id),
            drawn(&manifest, "bakery", id),
            "{id:?}"
        );
    }
}

#[test]
fn a_business_run_saved_and_loaded_after_a_founding_matches_an_uninterrupted_one() {
    let manifest = business_world(5);
    let whole_run = run_days(&manifest, 6);

    let first = run_days(&manifest, 3);
    assert!(!newcomers(first.world(), "bakery").is_empty());
    let mut loaded = Model::load(&first.save().unwrap(), &market_modules()).unwrap();
    let (_, error) = loaded.step_days(3);
    assert_eq!(error, None);

    assert_eq!(observe(&loaded), observe(&whole_run));
}
