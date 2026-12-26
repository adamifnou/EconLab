//! The `snapshot` module copies a property into another on each period's first tick (ticket 77).

use econlab_kernel::{Value, ValueType};
use econlab_mechanisms::catalogue;
use econlab_model::{EntityGroup, Manifest, Model, Module, ModuleUse};

mod common;
use common::population::id;
use common::pricing::{Firm, world_with_workers};
use common::search::snapshot_world;
use common::{number, observe};

/// Each day, after `planning`, sets firm 1's price to 7 times the tick number.
fn reprice() -> Module {
    common::module("reprice", vec![], vec![], vec![], |setup| {
        setup.add_process(common::daily("reprice", "production", |tick| {
            let price = 7 * tick.number() as i64;
            let mut tx = tick.begin("reprice", None, &[], &[])?;
            tx.set_property(id(1), "price", Value::Integer(price))?;
            common::finish(tx)?;
            Ok(())
        }));
        Ok(())
    })
}

fn price_start(model: &Model) -> Value {
    model.world().property(id(1), "price_start").unwrap()
}

#[test]
fn snapshot_copies_a_property_on_each_periods_first_tick_and_keeps_it_for_the_period() {
    let mut manifest = snapshot_world();
    manifest.modules.push(common::uses("reprice"));
    let mut modules = catalogue();
    modules.push(reprice());
    let mut model = Model::start(manifest, &modules).unwrap();

    // Month 1 (ticks 1 to 21): the first tick copies the starting price, before `reprice` runs.
    assert_eq!(model.step_days(21).1, None);
    assert_eq!(price_start(&model), Value::Integer(5));
    assert_eq!(
        model.world().property(id(1), "price").unwrap(),
        Value::Integer(7 * 21)
    );

    // Month 2's first tick copies the price month 1 ended on.
    assert_eq!(model.step_days(1).1, None);
    assert_eq!(price_start(&model), Value::Integer(7 * 21));
    assert_eq!(model.step_days(20).1, None);
    assert_eq!(price_start(&model), Value::Integer(7 * 21));
}

/// A copy of the first property of `entity_type` under another name and the given type.
fn property(manifest: &mut Manifest, entity_type: &str, like: &str, name: &str) {
    let kind = manifest
        .entity_types
        .iter_mut()
        .find(|t| t.name == entity_type)
        .unwrap();
    let mut copy = kind
        .properties
        .iter()
        .find(|p| p.name == like)
        .unwrap()
        .clone();
    copy.name = name.to_string();
    kind.properties.push(copy);
}

fn copying(entity_type: &str, from: &str, to: &str) -> ModuleUse {
    let mut used = common::uses("snapshot");
    used.parameters = [
        ("type", entity_type),
        ("from", from),
        ("to", to),
        ("every", "month"),
        ("at", "start"),
    ]
    .map(|(name, value)| (name.to_string(), Value::String(value.to_string())))
    .to_vec();
    used
}

/// Firms 0, 1 and 2 each hold too little bread, so each opens 1 vacancy; worker 3 already works
/// for firm 0 and workers 4 and 5 have no job. Search fills two of the three vacancies. The
/// snapshots sit between the hire decision and search, so they show three vacancies and two
/// jobless workers where the month's end shows one and none.
#[test]
fn snapshots_between_the_hire_decision_and_search_show_what_search_then_changes() {
    let firm = Firm {
        inventory: 24,
        price: 115,
    };
    let mut manifest = world_with_workers(&[firm.clone(), firm.clone(), firm], &[0]);
    for _ in 0..2 {
        manifest.initial.push(EntityGroup {
            entity_type: "worker".to_string(),
            count: 1,
            values: vec![("hours".to_string(), Value::Integer(8).into())],
            stocks: vec![],
        });
    }
    property(&mut manifest, "firm", "vacancies", "vacancies_seen");
    property(&mut manifest, "worker", "employer", "employer_seen");
    property(&mut manifest, "worker", "hours", "reservation_wage");
    let mut search = common::uses("job_search");
    search.parameters = [
        ("worker", "worker"),
        ("firm", "firm"),
        ("every", "month"),
        ("at", "start"),
    ]
    .map(|(name, value)| (name.to_string(), Value::String(value.to_string())))
    .to_vec();
    search
        .parameters
        .push(("sample".to_string(), Value::Integer(3)));
    manifest.modules.extend([
        copying("firm", "vacancies", "vacancies_seen"),
        copying("worker", "employer", "employer_seen"),
        search,
    ]);
    let mut model = Model::start(manifest, &catalogue()).unwrap();

    assert_eq!(model.step_days(21).1, None);

    let world = model.world();
    let sum = |name: &str| {
        (0..3)
            .map(|firm| number(world, id(firm), name))
            .sum::<i64>()
    };
    assert_eq!(sum("vacancies_seen"), 3);
    assert_eq!(sum("vacancies"), 1);
    let null_count = |name: &str| {
        (3..6)
            .filter(|worker| world.property(id(*worker), name).unwrap() == Value::Null)
            .count()
    };
    assert_eq!(null_count("employer_seen"), 2);
    assert_eq!(null_count("employer"), 0);
    assert_eq!(
        world.property(id(3), "employer_seen").unwrap(),
        Value::Reference(id(0))
    );
}

/// Ten firms priced 100 and short of bread, so each hires and may raise its price. A snapshot of
/// `price` listed before `inventory_pricing` keeps the old price, and one listed after keeps the
/// new one.
#[test]
fn a_snapshot_listed_before_inventory_pricing_keeps_the_price_it_had_before_the_decision() {
    let firm = Firm {
        inventory: 24,
        price: 100,
    };
    let mut manifest = world_with_workers(&vec![firm; 10], &[]);
    common::set_parameter(
        &mut manifest,
        "inventory_pricing",
        "raise_ppm",
        Value::Integer(1_000_000),
    );
    property(&mut manifest, "firm", "price", "price_start");
    property(&mut manifest, "firm", "price", "price_after");
    let at = manifest
        .modules
        .iter()
        .position(|used| used.id == "inventory_pricing")
        .unwrap();
    manifest
        .modules
        .insert(at, copying("firm", "price", "price_start"));
    manifest
        .modules
        .push(copying("firm", "price", "price_after"));
    let mut model = Model::start(manifest, &catalogue()).unwrap();

    assert_eq!(model.step_days(21).1, None);

    let read = |firm: u64, name: &str| number(model.world(), id(firm), name);
    let mut raised = 0;
    for firm in 0..10 {
        assert_eq!(read(firm, "price_start"), 100, "firm {firm} before");
        assert_eq!(
            read(firm, "price_after"),
            read(firm, "price"),
            "firm {firm} after"
        );
        raised += usize::from(read(firm, "price") > 100);
    }
    assert!(raised > 0, "no firm raised its price");
}

/// `snapshot_world` with the firm's `price` copied into `to`, after `change` to its manifest.
fn refusal(change: impl FnOnce(&mut Manifest)) -> String {
    let mut manifest = snapshot_world();
    change(&mut manifest);
    Model::start(manifest, &catalogue())
        .err()
        .unwrap()
        .to_string()
}

#[test]
fn it_refuses_a_target_of_another_value_type_than_its_source() {
    let message = refusal(|manifest| {
        property(manifest, "firm", "price", "flag");
        let flag = manifest.entity_types[0].properties.last_mut().unwrap();
        flag.value_type = ValueType::Boolean;
        flag.default = Value::Boolean(false).into();
        manifest.modules[0].parameters[2].1 = Value::String("flag".to_string());
    });
    assert!(message.contains("flag"), "{message}");
}

/// `snapshot_world` copying firm `from` into `to` instead, after `change`; whether it starts.
fn start_copying(from: &str, to: &str, change: impl FnOnce(&mut Manifest)) -> Result<(), String> {
    let mut manifest = snapshot_world();
    change(&mut manifest);
    manifest.modules[0].parameters[1].1 = Value::String(from.to_string());
    manifest.modules[0].parameters[2].1 = Value::String(to.to_string());
    Model::start(manifest, &catalogue())
        .map(|_| ())
        .map_err(|error| error.to_string())
}

/// `wage` holds whole numbers from 0, `price` and `price_start` any whole number, and `opt` is a
/// whole number that may be null.
fn with_optional(manifest: &mut Manifest) {
    property(manifest, "firm", "price", "opt");
    manifest.entity_types[0]
        .properties
        .last_mut()
        .unwrap()
        .optional = true;
}

#[test]
fn it_refuses_a_target_that_cannot_hold_every_value_of_its_source_and_accepts_a_wider_one() {
    let narrower = start_copying("price", "wage", |_| {}).unwrap_err();
    assert!(narrower.contains("wage"), "{narrower}");
    let required = start_copying("opt", "price_start", with_optional).unwrap_err();
    assert!(required.contains("price_start"), "{required}");

    assert_eq!(start_copying("wage", "price_start", |_| {}), Ok(()));
    assert_eq!(start_copying("price", "opt", with_optional), Ok(()));
}

#[test]
fn it_refuses_at_null_at_end_and_no_at() {
    for at in [Value::Null, Value::String("end".to_string())] {
        let message = refusal(|manifest| manifest.modules[0].parameters[4].1 = at.clone());
        assert!(!message.is_empty(), "{at:?}");
    }
    let message = refusal(|manifest| {
        manifest.modules[0].parameters.pop();
    });
    assert!(!message.is_empty());
}

#[test]
fn two_entries_copying_into_the_same_property_of_a_type_are_refused() {
    let message = refusal(|manifest| {
        let again = manifest.modules[0].clone();
        manifest.modules.push(again);
    });
    assert!(message.contains("price_start"), "{message}");
}

/// A run saved in the middle of a month keeps its copies and copies again on the next month's
/// first tick, as an uninterrupted run does.
#[test]
fn a_saved_run_keeps_its_copies_and_copies_again_when_the_next_month_starts() {
    let mut manifest = snapshot_world();
    manifest.modules.push(common::uses("reprice"));
    let mut modules = catalogue();
    modules.push(reprice());
    let mut model = Model::start(manifest, &modules).unwrap();
    assert_eq!(model.step_days(10).1, None);
    assert_eq!(price_start(&model), Value::Integer(5));

    let mut loaded = Model::load(&model.save().unwrap(), &modules).unwrap();
    assert_eq!(price_start(&loaded), Value::Integer(5), "kept by the save");

    assert_eq!(loaded.step_days(11).1, None);
    assert_eq!(
        price_start(&loaded),
        Value::Integer(5),
        "kept to month's end"
    );
    assert_eq!(loaded.step_days(1).1, None);
    assert_eq!(
        price_start(&loaded),
        Value::Integer(7 * 21),
        "copied again on month 2's first tick"
    );
    assert_eq!(model.step_days(12).1, None);
    assert_eq!(observe(&loaded), observe(&model));
}

/// Adds a firm property `name` of this type, starting at `default`.
fn add(manifest: &mut Manifest, name: &str, value_type: ValueType, default: Value) {
    property(manifest, "firm", "price", name);
    let added = manifest.entity_types[0].properties.last_mut().unwrap();
    added.value_type = value_type;
    added.default = default.into();
}

fn whole_to(min: Option<i64>, max: Option<i64>) -> ValueType {
    ValueType::Integer { min, max }
}

fn float_to(min: f64, max: f64) -> ValueType {
    ValueType::Float {
        min: Some(min),
        max: Some(max),
    }
}

fn kinds(allowed: &[&str]) -> ValueType {
    ValueType::Enumeration {
        allowed: allowed.iter().map(|name| name.to_string()).collect(),
    }
}

/// Starts a copy of `a` (typed `from`) into `b` (typed `to`).
fn typed_copy(from: ValueType, to: ValueType, start: Value) -> Result<(), String> {
    start_copying("a", "b", |manifest| {
        add(manifest, "a", from, start.clone());
        add(manifest, "b", to, start);
    })
}

#[test]
fn it_refuses_a_target_with_a_lower_max_or_a_narrower_float_range_or_fewer_allowed_values() {
    let zero = Value::Integer(0);
    assert!(
        typed_copy(
            whole_to(None, Some(10)),
            whole_to(None, Some(5)),
            zero.clone()
        )
        .is_err()
    );
    assert_eq!(
        typed_copy(whole_to(None, Some(5)), whole_to(None, Some(10)), zero),
        Ok(())
    );

    let half = Value::Float(0.5);
    assert!(typed_copy(float_to(0.0, 1.0), float_to(0.0, 0.5), half.clone()).is_err());
    assert!(typed_copy(float_to(0.0, 1.0), float_to(0.25, 1.0), half.clone()).is_err());
    assert_eq!(
        typed_copy(float_to(0.25, 0.75), float_to(0.0, 1.0), half),
        Ok(())
    );

    let wind = Value::Enumeration("wind".to_string());
    assert!(typed_copy(kinds(&["wind", "water"]), kinds(&["wind"]), wind.clone()).is_err());
    assert_eq!(
        typed_copy(kinds(&["wind"]), kinds(&["wind", "water"]), wind),
        Ok(())
    );
}

#[test]
fn it_refuses_an_immutable_target_and_an_every_that_is_not_a_period_at_start() {
    let immutable = start_copying("price", "price_start", |manifest| {
        manifest.entity_types[0]
            .properties
            .iter_mut()
            .find(|p| p.name == "price_start")
            .unwrap()
            .mutable = false;
    })
    .unwrap_err();
    assert!(immutable.contains("price_start"), "{immutable}");

    let every = refusal(|manifest| {
        manifest.modules[0].parameters[3].1 = Value::String("fortnight".to_string());
    });
    assert!(every.contains("fortnight"), "{every}");
}

/// On the first tick, before `planning`, switches firm 2 off.
fn retire() -> Module {
    common::module("retire", vec![], vec![], vec![], |setup| {
        setup.add_process(common::daily("retire", "demographics", |tick| {
            if tick.number() == 1 {
                let mut tx = tick.begin("retire", None, &[], &[])?;
                tx.set_status(id(2), econlab_kernel::Status::Inactive)?;
                common::finish(tx)?;
            }
            Ok(())
        }));
        Ok(())
    })
}

#[test]
fn it_copies_only_active_entities() {
    let mut manifest = snapshot_world();
    let mut second = manifest.initial[1].clone();
    second.values[2].1 = Value::Integer(9).into();
    manifest.initial.push(second);
    manifest.modules.push(common::uses("retire"));
    let mut modules = catalogue();
    modules.push(retire());
    let mut model = Model::start(manifest, &modules).unwrap();
    assert_eq!(number(model.world(), id(2), "price"), 9);

    assert_eq!(model.step_days(1).1, None);

    assert_eq!(number(model.world(), id(1), "price_start"), 5);
    assert_eq!(number(model.world(), id(2), "price_start"), 0);
}
