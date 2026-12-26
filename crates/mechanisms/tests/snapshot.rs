//! The `snapshot` module copies a property into another on each period's first tick (ticket 77).

use econlab_kernel::{Value, ValueType};
use econlab_mechanisms::catalogue;
use econlab_model::{EntityGroup, Manifest, Model, Module, ModuleUse};

mod common;
use common::number;
use common::population::id;
use common::pricing::{Firm, world_with_workers};
use common::search::snapshot_world;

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
