//! The module `fixed_money`: SRS 6.2's fixed supply, row by row.

use std::cell::Cell;

use econlab_kernel::{
    EntityId, EntityType, Property, Resource, ResourceNature, Status, StepError, Transaction,
    Value, ValueType,
};
use econlab_mechanisms::{catalogue, village};
use econlab_model::{Category, EntityGroup, Interface, Manifest, ManifestError, Model, Parameter};

mod common;
use common::{ALL_CATEGORIES, Installed, daily, module};

type Row = fn(&mut Transaction<'_>, EntityId, EntityId, EntityId) -> Installed;

enum Expect {
    /// Money of A, B and C afterwards, D's if one was created, and whether A was ended.
    Accepted {
        money: [i64; 3],
        d: Option<i64>,
        a_ended: bool,
    },
    /// Whether the supply check refuses it, and what its reason must mention.
    Refused {
        by_supply: bool,
        mentions: &'static [&'static str],
    },
}
use Expect::{Accepted, Refused};

fn money(tx: &Transaction<'_>, id: EntityId) -> i64 {
    match tx.property(id, "money") {
        Ok(Value::Integer(n)) => n,
        other => panic!("{other:?}"),
    }
}

fn set(tx: &mut Transaction<'_>, id: EntityId, amount: i64) -> Installed {
    tx.set_property(id, "money", Value::Integer(amount))?;
    Ok(())
}

fn change(tx: &mut Transaction<'_>, id: EntityId, by: i64) -> Installed {
    let now = money(tx, id);
    set(tx, id, now + by)
}

fn pay(tx: &mut Transaction<'_>, from: EntityId, to: EntityId, amount: i64) -> Installed {
    change(tx, from, -amount)?;
    change(tx, to, amount)
}

fn new_purse(
    tx: &mut Transaction<'_>,
    amount: i64,
) -> Result<EntityId, Box<dyn std::error::Error>> {
    let id = tx.create_entity("purse", &[("money", Value::Integer(amount))])?;
    tx.set_status(id, Status::Active)?;
    Ok(id)
}

fn pay_b_4(tx: &mut Transaction<'_>, a: EntityId, b: EntityId, _: EntityId) -> Installed {
    pay(tx, a, b, 4)
}

fn pay_b_4_and_c_6(tx: &mut Transaction<'_>, a: EntityId, b: EntityId, c: EntityId) -> Installed {
    pay(tx, a, b, 4)?;
    pay(tx, a, c, 6)
}

fn pay_b_11(tx: &mut Transaction<'_>, a: EntityId, b: EntityId, _: EntityId) -> Installed {
    pay(tx, a, b, 11)
}

fn a_gains_1(tx: &mut Transaction<'_>, a: EntityId, _: EntityId, _: EntityId) -> Installed {
    change(tx, a, 1)
}

fn a_loses_1(tx: &mut Transaction<'_>, a: EntityId, _: EntityId, _: EntityId) -> Installed {
    change(tx, a, -1)
}

fn pay_new_d_5(tx: &mut Transaction<'_>, a: EntityId, _: EntityId, _: EntityId) -> Installed {
    change(tx, a, -5)?;
    new_purse(tx, 5)?;
    Ok(())
}

fn new_d_5(tx: &mut Transaction<'_>, _: EntityId, _: EntityId, _: EntityId) -> Installed {
    new_purse(tx, 5)?;
    Ok(())
}

fn end_a(tx: &mut Transaction<'_>, a: EntityId, _: EntityId, _: EntityId) -> Installed {
    tx.set_status(a, Status::Ended)?;
    Ok(())
}

fn pay_b_10_and_end_a(
    tx: &mut Transaction<'_>,
    a: EntityId,
    b: EntityId,
    _: EntityId,
) -> Installed {
    pay(tx, a, b, 10)?;
    tx.set_status(a, Status::Ended)?;
    Ok(())
}

/// The ticket's Scope 3 table, starting from A 10, B 5 and C 0.
static ROWS: &[(&str, Row, Expect)] = &[
    (
        "A pays B 4",
        pay_b_4,
        Accepted {
            money: [6, 9, 0],
            d: None,
            a_ended: false,
        },
    ),
    (
        "A pays B 4 and C 6",
        pay_b_4_and_c_6,
        Accepted {
            money: [0, 9, 6],
            d: None,
            a_ended: false,
        },
    ),
    (
        "A pays B 11",
        pay_b_11,
        Refused {
            by_supply: false,
            mentions: &[],
        },
    ),
    (
        "A gains 1",
        a_gains_1,
        Refused {
            by_supply: true,
            mentions: &["+1"],
        },
    ),
    (
        "A loses 1",
        a_loses_1,
        Refused {
            by_supply: true,
            mentions: &["-1"],
        },
    ),
    (
        "A pays 5 to a new D",
        pay_new_d_5,
        Accepted {
            money: [5, 5, 0],
            d: Some(5),
            a_ended: false,
        },
    ),
    (
        "D is created holding 5",
        new_d_5,
        Refused {
            by_supply: true,
            mentions: &["+5"],
        },
    ),
    (
        "A is ended",
        end_a,
        Refused {
            by_supply: true,
            mentions: &["10"],
        },
    ),
    (
        "A pays B 10 and is ended",
        pay_b_10_and_end_a,
        Accepted {
            money: [0, 15, 0],
            d: None,
            a_ended: true,
        },
    ),
];

fn purse_type() -> EntityType {
    EntityType {
        name: "purse".to_string(),
        version: 1,
        properties: vec![Property {
            name: "money".to_string(),
            value_type: ValueType::Integer {
                min: Some(0),
                max: None,
            },
            optional: false,
            default: Value::Integer(0).into(),
            unit: None,
            mutable: true,
        }],
    }
}

/// A test module whose tick-1 process runs the row chosen by its parameter `row`.
fn payer() -> econlab_model::Module {
    let mut payer = module("payer", vec![], vec![], vec![], |setup| {
        let Some(Value::Integer(row)) = setup.parameter("row") else {
            return Err("row must be a whole number".into());
        };
        let run = ROWS[*row as usize].1;
        setup.add_process(daily("pay", "settlement", move |tick| {
            if tick.number() == 1 {
                let ids: Vec<EntityId> = tick.entity_ids().collect();
                let mut tx = tick.begin("pay", None, &[], &[])?;
                run(&mut tx, ids[0], ids[1], ids[2])?;
                tx.commit()?;
            }
            Ok(())
        }));
        Ok(())
    });
    payer.parameters = vec![Parameter {
        name: "row".to_string(),
        value_type: ValueType::Integer {
            min: Some(0),
            max: None,
        },
        default: None,
        unit: None,
        per_agent: false,
    }];
    payer
}

/// Purses A 10, B 5 and C 0, with `fixed_money` guarding "money" and the payer running `row`.
fn manifest(row: usize) -> Manifest {
    let purse = |amount: i64| EntityGroup {
        entity_type: "purse".to_string(),
        count: 1,
        values: vec![("money".to_string(), Value::Integer(amount).into())],
        stocks: vec![],
    };
    let mut modules = vec![common::uses("fixed_money"), common::uses("payer")];
    modules[0].parameters = vec![("property".to_string(), Value::String("money".to_string()))];
    modules[1].parameters = vec![("row".to_string(), Value::Integer(row as i64))];
    Manifest {
        modules,
        absent: ALL_CATEGORIES
            .into_iter()
            .filter(|category| *category != Category::Finance)
            .collect(),
        entity_types: vec![purse_type()],
        resources: vec![],
        initial: vec![purse(10), purse(5), purse(0)],
        ..village()
    }
}

fn money_of(model: &Model, id: EntityId) -> i64 {
    match model.world().property(id, "money") {
        Ok(Value::Integer(n)) => n,
        other => panic!("{other:?}"),
    }
}

#[test]
fn every_row_of_the_example_table_gives_the_result_shown() {
    let mut modules = catalogue();
    modules.push(payer());
    for (index, (label, _, expect)) in ROWS.iter().enumerate() {
        let mut model = Model::start(manifest(index), &modules)
            .unwrap_or_else(|error| panic!("{label}: {error}"));
        let ids: Vec<EntityId> = model.world().entity_ids().collect();
        assert_eq!(ids.len(), 3, "{label}");
        let result = model.step();
        let ids_after: Vec<EntityId> = model.world().entity_ids().collect();
        match (expect, result) {
            (Accepted { money, d, a_ended }, Ok(1)) => {
                for (id, expected) in ids.iter().zip(money) {
                    assert_eq!(money_of(&model, *id), *expected, "{label}");
                }
                assert_eq!(ids_after.len(), 3 + usize::from(d.is_some()), "{label}");
                if let Some(held) = d {
                    assert_eq!(money_of(&model, ids_after[3]), *held, "{label}");
                }
                let expected_status = if *a_ended {
                    Status::Ended
                } else {
                    Status::Active
                };
                assert_eq!(model.world().status(ids[0]), Ok(expected_status), "{label}");
            }
            (
                Refused {
                    by_supply,
                    mentions,
                },
                Err(StepError::Process {
                    tick: 1, reason, ..
                }),
            ) => {
                assert_eq!(
                    reason.contains("fixed_money/supply"),
                    *by_supply,
                    "{label}: {reason}"
                );
                for word in *mentions {
                    assert!(reason.contains(word), "{label}: {reason}");
                }
                assert_eq!(ids_after, ids, "{label}");
                for (id, expected) in ids.iter().zip([10, 5, 0]) {
                    assert_eq!(money_of(&model, *id), expected, "{label}");
                    assert_eq!(model.world().status(*id), Ok(Status::Active), "{label}");
                }
                assert_eq!(model.tick(), 0, "{label}");
            }
            (_, other) => panic!("{label}: unexpected outcome {other:?}"),
        }
    }
}

#[test]
fn fixed_money_declares_version_1_category_finance_and_provides_money_1() {
    let all = catalogue();
    let money = all
        .iter()
        .find(|m| m.id == "fixed_money")
        .expect("in the catalogue");
    assert_eq!(money.version, 1);
    assert_eq!(money.categories, [Category::Finance]);
    assert_eq!(
        money.provides,
        [Interface {
            name: "money".to_string(),
            version: 1
        }]
    );
}

const CASH: &str = "purse_cash";

fn cash(value_type: ValueType, optional: bool, mutable: bool, default: Value) -> Property {
    Property {
        name: CASH.to_string(),
        value_type,
        optional,
        default: default.into(),
        unit: None,
        mutable,
    }
}

fn whole_from(min: Option<i64>, max: Option<i64>) -> ValueType {
    ValueType::Integer { min, max }
}

/// The accepted shape: a required, mutable whole number from 0 with no maximum.
fn good_cash() -> Property {
    cash(whole_from(Some(0), None), false, true, Value::Integer(0))
}

fn kind(name: &str, properties: Vec<Property>) -> EntityType {
    EntityType {
        name: name.to_string(),
        version: 1,
        properties,
    }
}

fn holders(kind: &str, count: u32, amount: i64) -> EntityGroup {
    EntityGroup {
        entity_type: kind.to_string(),
        count,
        values: vec![(CASH.to_string(), Value::Integer(amount).into())],
        stocks: vec![],
    }
}

/// Only `fixed_money`, guarding `purse_cash`, over these types and entities.
fn install(types: Vec<EntityType>, initial: Vec<EntityGroup>) -> Result<Model, ManifestError> {
    let mut money = common::uses("fixed_money");
    money.parameters = vec![("property".to_string(), Value::String(CASH.to_string()))];
    let manifest = Manifest {
        modules: vec![money],
        absent: ALL_CATEGORIES
            .into_iter()
            .filter(|category| *category != Category::Finance)
            .collect(),
        entity_types: types,
        resources: vec![],
        initial,
        ..village()
    };
    Model::start(manifest, &catalogue())
}

fn assert_refused_mentioning(
    case: &str,
    types: Vec<EntityType>,
    initial: Vec<EntityGroup>,
    mentions: &[&str],
) {
    match install(types, initial).err() {
        Some(ManifestError::Install { module, reason }) => {
            assert_eq!(module, "fixed_money", "{case}: {reason}");
            for word in mentions {
                assert!(reason.contains(word), "{case}: {reason:?} lacks {word:?}");
            }
        }
        other => panic!("{case}: expected an install refusal, got {other:?}"),
    }
}

#[test]
fn fixed_money_refuses_to_install_when_the_property_or_the_total_is_unsuitable() {
    let unrelated = || kind("plain", vec![]);
    assert_refused_mentioning("no types", vec![], vec![], &[CASH]);
    assert_refused_mentioning("no type has it", vec![unrelated()], vec![], &[CASH]);

    // The second of two types is the bad one; the message names it too.
    let bad_shapes = [
        (
            "not a whole number",
            cash(ValueType::String, false, true, Value::String(String::new())),
        ),
        (
            "float",
            cash(
                ValueType::Float {
                    min: Some(0.0),
                    max: None,
                },
                false,
                true,
                Value::Float(0.0),
            ),
        ),
        (
            "optional",
            cash(whole_from(Some(0), None), true, true, Value::Null),
        ),
        (
            "immutable",
            cash(whole_from(Some(0), None), false, false, Value::Integer(0)),
        ),
        (
            "no minimum",
            cash(whole_from(None, None), false, true, Value::Integer(0)),
        ),
        (
            "minimum -1",
            cash(whole_from(Some(-1), None), false, true, Value::Integer(0)),
        ),
        (
            "minimum 1",
            cash(whole_from(Some(1), None), false, true, Value::Integer(1)),
        ),
        (
            "a maximum",
            cash(
                whole_from(Some(0), Some(100)),
                false,
                true,
                Value::Integer(0),
            ),
        ),
    ];
    for (case, bad) in bad_shapes {
        assert_refused_mentioning(
            case,
            vec![kind("sound", vec![good_cash()]), kind("flawed", vec![bad])],
            vec![],
            &[CASH, "flawed"],
        );
    }

    // Too much money: i64::MAX and 1, and several i64::MAX (beyond u64 as well).
    let sound = || vec![kind("sound", vec![good_cash()])];
    assert_refused_mentioning(
        "MAX and 1",
        sound(),
        vec![holders("sound", 1, i64::MAX), holders("sound", 1, 1)],
        &[CASH],
    );
    assert_refused_mentioning(
        "three MAX",
        sound(),
        vec![holders("sound", 3, i64::MAX)],
        &[CASH],
    );
}

#[test]
fn fixed_money_installs_with_exactly_the_most_money_no_entities_or_other_types() {
    let sound = || kind("sound", vec![good_cash()]);
    let plain = || kind("plain", vec![]);
    assert!(install(vec![sound()], vec![]).is_ok());
    assert!(install(vec![plain(), sound()], vec![]).is_ok());
    assert!(install(vec![sound()], vec![holders("sound", 1, i64::MAX)]).is_ok());
    assert!(
        install(
            vec![sound()],
            vec![holders("sound", 1, i64::MAX - 1), holders("sound", 1, 1)]
        )
        .is_ok()
    );
    let plain_holder = EntityGroup {
        entity_type: "plain".to_string(),
        count: 2,
        values: vec![],
        stocks: vec![],
    };
    assert!(
        install(
            vec![sound(), plain()],
            vec![plain_holder, holders("sound", 1, 7)]
        )
        .is_ok()
    );
}

type Scenario = fn(&mut Transaction<'_>, &[EntityId]) -> Installed;

thread_local! {
    static SCENARIO: Cell<Option<Scenario>> = const { Cell::new(None) };
}

/// A test module whose tick-1 process runs the scenario chosen before the model starts.
fn scenario_module() -> econlab_model::Module {
    module("scenario", vec![], vec![], vec![], |setup| {
        let run = SCENARIO.get().expect("a scenario was chosen");
        setup.add_process(daily("go", "settlement", move |tick| {
            if tick.number() == 1 {
                let ids: Vec<EntityId> = tick.entity_ids().collect();
                let mut tx = tick.begin("go", None, &[], &[])?;
                run(&mut tx, &ids)?;
                tx.commit()?;
            }
            Ok(())
        }));
        Ok(())
    })
}

fn purse_group(amount: i64) -> EntityGroup {
    EntityGroup {
        entity_type: "purse".to_string(),
        count: 1,
        values: vec![("money".to_string(), Value::Integer(amount).into())],
        stocks: vec![],
    }
}

fn rock_type() -> EntityType {
    kind(
        "rock",
        vec![Property {
            name: "weight".to_string(),
            value_type: whole_from(None, None),
            optional: false,
            default: Value::Integer(0).into(),
            unit: None,
            mutable: true,
        }],
    )
}

fn gold() -> Resource {
    Resource {
        name: "gold".to_string(),
        unit: "g".to_string(),
        nature: ResourceNature::Durable,
        storable: true,
        transformable: true,
        transferable: true,
        location_dependent: false,
    }
}

/// Starts `fixed_money` (guarding "money") and the scenario over these entities, runs one step.
fn run_scenario(
    types: Vec<EntityType>,
    initial: Vec<EntityGroup>,
    run: Scenario,
) -> (Model, Result<u64, StepError>) {
    run_after(None, types, initial, run)
}

/// Like `run_scenario`, with a module listed after `fixed_money` (and before the scenario).
fn run_after(
    late: Option<econlab_model::Module>,
    types: Vec<EntityType>,
    initial: Vec<EntityGroup>,
    run: Scenario,
) -> (Model, Result<u64, StepError>) {
    SCENARIO.set(Some(run));
    let mut manifest = manifest(0);
    manifest.modules[1] = common::uses("scenario");
    if let Some(late) = &late {
        manifest.modules.insert(1, common::uses(&late.id));
    }
    manifest.entity_types = types;
    manifest.resources = vec![gold()];
    manifest.initial = initial;
    let mut modules = catalogue();
    modules.extend(late);
    modules.push(scenario_module());
    let mut model = Model::start(manifest, &modules).unwrap();
    let result = model.step();
    (model, result)
}

fn all_money(model: &Model) -> Vec<i64> {
    model
        .world()
        .entity_ids()
        .filter_map(|id| match model.world().property(id, "money") {
            Ok(Value::Integer(n)) => Some(n),
            _ => None,
        })
        .collect()
}

fn accepted(types: Vec<EntityType>, initial: Vec<EntityGroup>, run: Scenario) -> Model {
    let (model, result) = run_scenario(types, initial, run);
    assert_eq!(result, Ok(1));
    model
}

/// Refused by the supply check, leaving `money` as it was.
fn refused_by_supply(initial: Vec<EntityGroup>, run: Scenario, mentions: &[&str], money: &[i64]) {
    let (model, result) = run_scenario(vec![purse_type()], initial, run);
    let Err(StepError::Process { reason, .. }) = result else {
        panic!("expected a refusal, got {result:?}");
    };
    assert!(reason.contains("fixed_money/supply"), "{reason}");
    for word in mentions {
        assert!(reason.contains(word), "{reason}");
    }
    assert_eq!(all_money(&model), money);
}

fn first_two(ids: &[EntityId]) -> (EntityId, EntityId) {
    (ids[0], ids[1])
}

#[test]
fn several_changes_to_one_entity_count_only_overall() {
    let start = || vec![purse_group(10), purse_group(5)];

    // A 10 -> 3 -> 8 is -2, B 5 -> 7 is +2.
    let model = accepted(vec![purse_type()], start(), |tx, ids| {
        let (a, b) = first_two(ids);
        set(tx, a, 3)?;
        set(tx, a, 8)?;
        set(tx, b, 7)
    });
    assert_eq!(all_money(&model), [8, 7]);

    // The same on A alone is a net -2.
    refused_by_supply(
        start(),
        |tx, ids| {
            set(tx, ids[0], 3)?;
            set(tx, ids[0], 8)
        },
        &["-2"],
        &[10, 5],
    );

    // A created entity changed afterwards, up and down, and one paid up, then ended at 0.
    let model = accepted(vec![purse_type()], start(), |tx, ids| {
        set(tx, ids[0], 5)?;
        let d = new_purse(tx, 0)?;
        set(tx, d, 3)?;
        set(tx, d, 5)
    });
    assert_eq!(all_money(&model), [5, 5, 5]);
    let model = accepted(vec![purse_type()], start(), |tx, _| {
        let d = new_purse(tx, 5)?;
        set(tx, d, 0)
    });
    assert_eq!(all_money(&model), [10, 5, 0]);
    let model = accepted(vec![purse_type()], start(), |tx, ids| {
        let (a, b) = first_two(ids);
        let n = new_purse(tx, 0)?;
        set(tx, a, 5)?;
        set(tx, n, 5)?;
        set(tx, n, 0)?;
        set(tx, b, 10)?;
        tx.set_status(n, Status::Ended)?;
        Ok(())
    });
    assert_eq!(all_money(&model), [5, 10, 0]);
    let n = model.world().entity_ids().last().unwrap();
    assert_eq!(model.world().status(n), Ok(Status::Ended));
}

fn rocks(tx: &mut Transaction<'_>, ids: &[EntityId]) -> Installed {
    let r = ids[2];
    tx.set_property(r, "weight", Value::Integer(9))?;
    tx.add(r, "gold", 3)?;
    tx.remove(r, "gold", 3)?;
    let n = tx.create_entity("rock", &[("weight", Value::Integer(4))])?;
    tx.set_status(n, Status::Active)?;
    tx.add(n, "gold", 2)?;
    tx.remove(n, "gold", 2)?;
    tx.set_status(n, Status::Ended)?;
    tx.set_status(r, Status::Ended)?;
    Ok(())
}

#[test]
fn entities_without_the_money_property_are_unaffected_alone_or_beside_payments() {
    let types = || vec![purse_type(), rock_type()];
    let start = || {
        let rock = EntityGroup {
            entity_type: "rock".to_string(),
            count: 1,
            values: vec![("weight".to_string(), Value::Integer(1).into())],
            stocks: vec![],
        };
        vec![purse_group(10), purse_group(5), rock]
    };
    let check = |model: &Model, money: &[i64]| {
        let world = model.world();
        let ids: Vec<EntityId> = world.entity_ids().collect();
        assert_eq!(all_money(model), money);
        assert_eq!(ids.len(), 4);
        assert_eq!(world.property(ids[2], "weight"), Ok(Value::Integer(9)));
        assert_eq!(world.status(ids[2]), Ok(Status::Ended));
        assert_eq!(world.status(ids[3]), Ok(Status::Ended));
        assert_eq!(world.property(ids[3], "weight"), Ok(Value::Integer(4)));
    };
    check(&accepted(types(), start(), rocks), &[10, 5]);
    let mixed = accepted(types(), start(), |tx, ids| {
        rocks(tx, ids)?;
        set(tx, ids[0], 7)?;
        set(tx, ids[1], 8)
    });
    check(&mixed, &[7, 8]);
}

#[test]
fn money_near_the_i64_limit_never_overflows_and_can_be_paid_in_full() {
    let model = accepted(
        vec![purse_type()],
        vec![purse_group(i64::MAX), purse_group(0)],
        |tx, ids| {
            set(tx, ids[0], 0)?;
            set(tx, ids[1], i64::MAX)
        },
    );
    assert_eq!(all_money(&model), [0, i64::MAX]);
    let model = accepted(
        vec![purse_type()],
        vec![purse_group(0), purse_group(i64::MAX)],
        |tx, ids| {
            set(tx, ids[1], 0)?;
            set(tx, ids[0], i64::MAX)
        },
    );
    assert_eq!(all_money(&model), [i64::MAX, 0]);

    let start = || {
        vec![
            purse_group(i64::MAX),
            purse_group(0),
            purse_group(0),
            purse_group(0),
        ]
    };
    let unchanged = [i64::MAX, 0, 0, 0];
    // Many entities each gaining i64::MAX: the sum is far beyond i64.
    refused_by_supply(
        start(),
        |tx, ids| {
            for id in &ids[1..] {
                set(tx, *id, i64::MAX)?;
            }
            Ok(())
        },
        &[],
        &unchanged,
    );
    // The same while the holder loses all of it: still a net gain of 2 * i64::MAX.
    refused_by_supply(
        start(),
        |tx, ids| {
            set(tx, ids[0], 0)?;
            for id in &ids[1..] {
                set(tx, *id, i64::MAX)?;
            }
            Ok(())
        },
        &[],
        &unchanged,
    );
    // Ten entities created holding i64::MAX each.
    refused_by_supply(
        start(),
        |tx, _| {
            for _ in 0..10 {
                new_purse(tx, i64::MAX)?;
            }
            Ok(())
        },
        &[],
        &unchanged,
    );
}

fn late_money(min: i64, optional: bool, default: Value) -> Property {
    Property {
        name: "money".to_string(),
        value_type: whole_from(Some(min), None),
        optional,
        default: default.into(),
        unit: None,
        mutable: true,
    }
}

/// Registers type "late" during its install, after `fixed_money` has installed, and creates
/// one entity of it (with its default money) in its own transaction at tick 0.
fn register_late(setup: &mut econlab_model::Setup<'_>, property: Property) -> Installed {
    let world = setup.world();
    world.register_type(kind("late", vec![property]))?;
    let mut tx = world.begin(econlab_kernel::TransactionInfo {
        kind: "late".to_string(),
        tick: 0,
        source: None,
        related: vec![],
        causes: vec![],
    })?;
    tx.create_entity("late", &[])?;
    tx.commit()?;
    Ok(())
}

fn install_late_optional(setup: &mut econlab_model::Setup<'_>) -> Installed {
    register_late(setup, late_money(0, true, Value::Null))
}

fn install_late_debt(setup: &mut econlab_model::Setup<'_>) -> Installed {
    register_late(setup, late_money(-1000, false, Value::Integer(0)))
}

fn late(install: fn(&mut econlab_model::Setup<'_>) -> Installed) -> econlab_model::Module {
    module("late_types", vec![], vec![], vec![], install)
}

/// Runs the scenario over purses A 10 and B 5 and the late entity (ids in that order).
fn late_run(
    install: fn(&mut econlab_model::Setup<'_>) -> Installed,
    run: Scenario,
) -> (Model, Result<u64, StepError>) {
    let start = vec![purse_group(10), purse_group(5)];
    run_after(Some(late(install)), vec![purse_type()], start, run)
}

/// Refused by the supply check, leaving everything as it was: `money` held, 3 entities.
fn late_refused(
    install: fn(&mut econlab_model::Setup<'_>) -> Installed,
    run: Scenario,
    mentions: &[&str],
    money: &[i64],
) {
    let (model, result) = late_run(install, run);
    let Err(StepError::Process { reason, .. }) = result else {
        panic!("expected a refusal, got {result:?}");
    };
    assert!(reason.contains("fixed_money/supply"), "{reason}");
    for word in mentions {
        assert!(reason.contains(word), "{reason}");
    }
    assert_eq!(all_money(&model), money);
    assert_eq!(model.world().entity_ids().count(), 3);
}

#[test]
fn the_guard_counts_null_as_zero_for_an_optional_property_of_a_late_type() {
    // Null -> 100 in a later transaction than the creation.
    late_refused(
        install_late_optional,
        |tx, ids| {
            tx.set_property(ids[2], "money", Value::Integer(100))?;
            Ok(())
        },
        &["+100"],
        &[10, 5],
    );
    // Created directly at 100.
    late_refused(
        install_late_optional,
        |tx, _| {
            tx.create_entity("late", &[("money", Value::Integer(100))])?;
            Ok(())
        },
        &["+100"],
        &[10, 5],
    );
    // A pays it 4: A 10 -> 6, null -> 4.
    let (model, result) = late_run(install_late_optional, |tx, ids| {
        set(tx, ids[0], 6)?;
        tx.set_property(ids[2], "money", Value::Integer(4))?;
        Ok(())
    });
    assert_eq!(result, Ok(1));
    assert_eq!(all_money(&model), [6, 5, 4]);
}

#[test]
fn the_guard_refuses_debt_in_a_late_type_even_when_the_sum_is_zero() {
    // An entity made at 0 at tick 0 goes to -5 while A gains 5.
    late_refused(
        install_late_debt,
        |tx, ids| {
            tx.set_property(ids[2], "money", Value::Integer(-5))?;
            set(tx, ids[0], 15)
        },
        &[],
        &[10, 5, 0],
    );
    // Created directly at -5, with A gaining 5.
    late_refused(
        install_late_debt,
        |tx, ids| {
            tx.create_entity("late", &[("money", Value::Integer(-5))])?;
            set(tx, ids[0], 15)
        },
        &[],
        &[10, 5, 0],
    );
}
