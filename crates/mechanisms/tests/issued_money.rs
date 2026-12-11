//! The module `issued_money`: money created and destroyed only by an institution.

use econlab_kernel::{Change, EntityType, Event, Property, Status, Value, ValueType, World};
use econlab_mechanisms::{catalogue, village};
use econlab_model::{Category, EntityGroup, Interface, Manifest, Model, Parameter};

mod common;
use common::ALL_CATEGORIES;

fn whole(min: Option<i64>) -> ValueType {
    ValueType::Integer { min, max: None }
}

fn counter(name: &str) -> Property {
    Property {
        name: name.to_string(),
        value_type: whole(Some(0)),
        optional: false,
        default: Value::Integer(0),
        unit: None,
        mutable: true,
    }
}

/// The institution's type: a `bank` with the running totals.
pub fn bank_type() -> EntityType {
    EntityType {
        name: "bank".to_string(),
        version: 1,
        properties: vec![counter("issued"), counter("destroyed")],
    }
}

/// A type holding `money`.
pub fn holder_type(name: &str) -> EntityType {
    EntityType {
        name: name.to_string(),
        version: 1,
        properties: vec![counter("money")],
    }
}

/// One bank, whose totals start at 0.
pub fn one_bank() -> EntityGroup {
    EntityGroup {
        entity_type: "bank".to_string(),
        count: 1,
        values: vec![
            ("issued".to_string(), Value::Integer(0)),
            ("destroyed".to_string(), Value::Integer(0)),
        ],
        stocks: vec![],
    }
}

/// `count` holders of `entity_type`, each starting with `money`.
pub fn holders(entity_type: &str, count: u32, money: i64) -> EntityGroup {
    EntityGroup {
        entity_type: entity_type.to_string(),
        count,
        values: vec![("money".to_string(), Value::Integer(money))],
        stocks: vec![],
    }
}

/// The module's parameters: the bank issues `amount` to `holder` every `every`.
pub fn policy(holder: &str, amount: i64, every: &str) -> Vec<(String, Value)> {
    let text = |name: &str, value: &str| (name.to_string(), Value::String(value.to_string()));
    vec![
        text("property", "money"),
        text("issuer", "bank"),
        text("holder", holder),
        ("amount".to_string(), Value::Integer(amount)),
        text("every", every),
    ]
}

/// Only `issued_money`, over a bank and these holders (type `household`).
pub fn world_of(groups: Vec<EntityGroup>, parameters: Vec<(String, Value)>) -> Manifest {
    let mut used = common::uses("issued_money");
    used.parameters = parameters;
    let mut initial = vec![one_bank()];
    initial.extend(groups);
    Manifest {
        modules: vec![used],
        absent: ALL_CATEGORIES
            .into_iter()
            .filter(|c| !matches!(c, Category::Finance | Category::Institutions))
            .collect(),
        entity_types: vec![bank_type(), holder_type("household")],
        resources: vec![],
        initial,
        ..village()
    }
}

pub fn number(world: &World, id: econlab_kernel::EntityId, name: &str) -> i64 {
    match world.property(id, name) {
        Ok(Value::Integer(n)) => n,
        other => panic!("{other:?}"),
    }
}

fn issues(events: &[Event]) -> Vec<&Event> {
    events.iter().filter(|e| e.info.kind == "issue").collect()
}

#[test]
fn issued_money_is_catalogued_and_counts_the_starting_money_as_issued() {
    let all = catalogue();
    let module = all
        .iter()
        .find(|m| m.id == "issued_money")
        .expect("in the catalogue");
    assert_eq!(module.version, 1);
    assert_eq!(
        module.categories,
        [Category::Finance, Category::Institutions]
    );
    assert_eq!(
        module.provides,
        [Interface {
            name: "money".to_string(),
            version: 1
        }]
    );
    assert!(module.requires.is_empty());
    assert_eq!(module.conflicts, ["fixed_money"]);
    let whole_from = |min: Option<i64>| ValueType::Integer { min, max: None };
    let expected: Vec<(&str, ValueType)> = vec![
        ("property", ValueType::String),
        ("issuer", ValueType::String),
        ("holder", ValueType::String),
        ("amount", whole_from(Some(-i64::MAX))),
        ("every", ValueType::String),
    ];
    let found: Vec<(&str, ValueType)> = module
        .parameters
        .iter()
        .map(|p| (p.name.as_str(), p.value_type.clone()))
        .collect();
    assert_eq!(found, expected);
    assert!(
        module
            .parameters
            .iter()
            .all(|p: &Parameter| p.default.is_none())
    );

    // Households starting with 4 and 6: the bank has issued 10 and destroyed nothing.
    let manifest = world_of(
        vec![holders("household", 1, 4), holders("household", 1, 6)],
        policy("household", 1, "day"),
    );
    let mut model = Model::start(manifest, &all).unwrap();
    let bank = model.world().entity_ids().next().unwrap();
    assert_eq!(number(model.world(), bank, "issued"), 10);
    assert_eq!(number(model.world(), bank, "destroyed"), 0);
    let events = model.take_events();
    let found = issues(&events);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].info.tick, 0);
    assert_eq!(found[0].info.source, Some(bank));
    assert_eq!(model.world().status(bank), Ok(Status::Active));

    // No starting money, no event.
    let manifest = world_of(
        vec![holders("household", 2, 0)],
        policy("household", 1, "day"),
    );
    let mut model = Model::start(manifest, &all).unwrap();
    let bank = model.world().entity_ids().next().unwrap();
    assert_eq!(number(model.world(), bank, "issued"), 0);
    assert!(issues(&model.take_events()).is_empty());
}

thread_local! {
    static DRAWN: std::cell::Cell<i64> = const { std::cell::Cell::new(-1) };
}

/// Stands in for `issued_money` (same id, same process name, so the same random stream) and
/// records what `tick.random("issue").between(0, 2)` gives on day 1.
fn probe() -> econlab_model::Module {
    let mut stand_in = common::module(
        "issued_money",
        vec![Category::Finance, Category::Institutions],
        vec![],
        vec![],
        |setup| {
            setup.add_process(common::daily("policy", "policy", |tick| {
                if tick.number() == 1 {
                    let u = tick.random("issue").between(0, 2)?;
                    DRAWN.with(|drawn| drawn.set(u));
                }
                Ok(())
            }));
            Ok(())
        },
    );
    stand_in.parameters = catalogue()
        .into_iter()
        .find(|m| m.id == "issued_money")
        .map(|m| m.parameters)
        .unwrap_or_default();
    stand_in
}

/// The draw of day 1 for this seed, as the public random stream gives it.
fn draw_on_day_1(seed: u64) -> i64 {
    let mut manifest = world_of(
        vec![holders("household", 3, 0)],
        policy("household", 7, "day"),
    );
    manifest.seed = seed;
    let mut model = Model::start(manifest, &[probe()]).unwrap();
    model.step().unwrap();
    DRAWN.with(|drawn| drawn.get())
}

#[test]
fn issuing_7_to_three_holders_shares_it_by_the_draw_and_records_one_issue_event() {
    let expected = [[2, 2, 3], [2, 3, 2], [3, 2, 2]];
    let mut seen = [false; 3];
    for seed in 0..200_u64 {
        let u = draw_on_day_1(seed) as usize;
        if seen[u] {
            continue;
        }
        seen[u] = true;
        let mut manifest = world_of(
            vec![holders("household", 3, 0)],
            policy("household", 7, "day"),
        );
        manifest.seed = seed;
        let mut model = Model::start(manifest, &catalogue()).unwrap();
        model.take_events();
        assert_eq!(model.step(), Ok(1), "u {u}");
        let ids: Vec<_> = model.world().entity_ids().collect();
        let bank = ids[0];
        let money: Vec<i64> = ids[1..]
            .iter()
            .map(|id| number(model.world(), *id, "money"))
            .collect();
        assert_eq!(money, expected[u], "u {u}");
        assert_eq!(number(model.world(), bank, "issued"), 7, "u {u}");
        assert_eq!(number(model.world(), bank, "destroyed"), 0, "u {u}");
        let events = model.take_events();
        assert_eq!(events.len(), 1, "u {u}: {events:?}");
        let event = &events[0];
        assert_eq!(event.info.kind, "issue", "u {u}");
        assert_eq!(event.info.source, Some(bank), "u {u}");
        assert_eq!(event.info.tick, 1, "u {u}");
        let mut changes: Vec<(econlab_kernel::EntityId, String, Value, Value)> = event
            .changes
            .iter()
            .map(|change| match change {
                Change::Property {
                    entity,
                    name,
                    before,
                    after,
                } => (*entity, name.clone(), before.clone(), after.clone()),
                other => panic!("u {u}: unexpected change {other:?}"),
            })
            .collect();
        let mut wanted: Vec<_> = (1..=3)
            .map(|i| {
                (
                    ids[i],
                    "money".to_string(),
                    Value::Integer(0),
                    Value::Integer(expected[u][i - 1]),
                )
            })
            .collect();
        wanted.push((
            bank,
            "issued".to_string(),
            Value::Integer(0),
            Value::Integer(7),
        ));
        changes.sort_by_key(|c| (c.0, c.1.clone()));
        wanted.sort_by_key(|c| (c.0, c.1.clone()));
        assert_eq!(changes, wanted, "u {u}");
    }
    assert_eq!(seen, [true; 3], "every u should occur within 200 seeds");
}
