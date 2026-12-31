//! `business` closes a business that cannot pay one hour of the lowest posted wage, after
//! `idle_days` runs in a row (one a day here) (ticket 47).

use econlab_kernel::{EntityType, Property, Status, Value, ValueType};
use econlab_model::{EntityGroup, Manifest, ManifestError, Model};

mod common;
use common::business::{Bakery, Plan, business_manifest};
use common::population::id;
use common::{Installed, daily, market_modules, module, set_parameter, uses};

/// Gives each labourer one hour of labour every day, which nobody buys: no module here lets
/// labourers sell it, so it stays unsold when `business` runs.
fn install_unsold_labour(setup: &mut econlab_model::Setup<'_>) -> Installed {
    setup.add_process(daily("offer", "demographics", |tick| {
        let ids: Vec<_> = tick.entity_ids().skip(3).collect();
        let mut tx = tick.begin("offer", None, &[], &[])?;
        for id in ids {
            tx.add(id, "labour", 1)?;
        }
        common::finish(tx)
    }));
    Ok(())
}

/// Gives the bakery (entity 1) 12 money on day 2, before `business` runs: a sale's takings.
fn install_windfall(setup: &mut econlab_model::Setup<'_>) -> Installed {
    setup.add_process(daily("windfall", "demographics", |tick| {
        if tick.number() == 2 {
            let bakery = tick.entity_ids().nth(1).unwrap();
            let money = match tick.property(bakery, "money")? {
                Value::Integer(money) => money,
                other => panic!("{other:?}"),
            };
            let mut tx = tick.begin("windfall", None, &[], &[])?;
            tx.set_property(bakery, "money", Value::Integer(money + 12))?;
            common::finish(tx)?;
        }
        Ok(())
    }));
    Ok(())
}

fn modules() -> Vec<econlab_model::Module> {
    let mut modules = market_modules();
    modules.push(module(
        "unsold_labour",
        vec![],
        vec![],
        vec![],
        install_unsold_labour,
    ));
    modules.push(module("windfall", vec![], vec![], vec![], install_windfall));
    modules
}

fn whole_property(name: &str, min: i64, default: i64) -> Property {
    Property {
        name: name.to_string(),
        value_type: ValueType::Integer {
            min: Some(min),
            max: None,
        },
        optional: false,
        default: Value::Integer(default).into(),
        unit: None,
        mutable: true,
    }
}

/// The bakery (entity 1) holds 8 money, no bread and 10 capital, and is owned by the household
/// (entity 0); the state is entity 2; two labourers (entities 3, 4) ask 10 and 12.
fn world() -> Manifest {
    world_with(0)
}

/// The same world where the bakery holds this many loaves.
fn world_with(bread: i64) -> Manifest {
    let plan = Plan {
        hours_per_capital: 2,
        labour_per_capital: 2,
        invest: 25,
    };
    let bakery = Bakery {
        money: 8,
        bread,
        capital: 10,
    };
    let mut manifest = business_manifest(&plan, &bakery);
    manifest.modules.push(uses("unsold_labour"));
    for (name, value) in [
        ("worker", Value::String("labourer".to_string())),
        ("wage", Value::String("wage".to_string())),
        ("idle", Value::String("idle".to_string())),
        ("idle_days", Value::Integer(3)),
    ] {
        set_parameter(&mut manifest, "business", name, value);
    }
    manifest.entity_types[1]
        .properties
        .push(whole_property("idle", 0, 0));
    manifest.initial[1]
        .values
        .push(("owner".to_string(), Value::Reference(id(0)).into()));
    manifest.entity_types.push(EntityType {
        name: "labourer".to_string(),
        version: 1,
        properties: vec![whole_property("wage", 1, 1)],
    });
    for wage in [10, 12] {
        manifest.initial.push(EntityGroup {
            entity_type: "labourer".to_string(),
            count: 1,
            values: vec![("wage".to_string(), Value::Integer(wage).into())],
            stocks: vec![],
        });
    }
    manifest
}

#[test]
fn a_business_that_cannot_pay_the_lowest_wage_for_idle_days_in_a_row_closes_and_passes_on_all_it_holds()
 {
    let mut model = Model::start(world(), &modules()).unwrap();
    let ids: Vec<_> = model.world().entity_ids().collect();
    let (household, bakery, state) = (ids[0], ids[1], ids[2]);

    for day in 1..=3 {
        model.step().unwrap();
        let world = model.world();
        assert_eq!(
            world.property(bakery, "idle"),
            Ok(Value::Integer(day)),
            "day {day}"
        );
        let status = if day < 3 {
            Status::Active
        } else {
            Status::Ended
        };
        assert_eq!(world.status(bakery), Ok(status), "day {day}");
    }
    let world = model.world();
    assert_eq!(world.property(household, "money"), Ok(Value::Integer(8)));
    assert_eq!(world.property(bakery, "money"), Ok(Value::Integer(0)));
    assert_eq!(world.stock(state, "capital"), Ok(10));
    assert_eq!(world.stock(bakery, "capital"), Ok(0));
}

/// The bakery's `idle` and status after each of `days` days.
fn idle_after_each_day(manifest: Manifest, days: usize) -> Vec<(i64, Status)> {
    let mut model = Model::start(manifest, &modules()).unwrap();
    let bakery = model.world().entity_ids().nth(1).unwrap();
    (0..days)
        .map(|_| {
            model.step().unwrap();
            let world = model.world();
            let Ok(Value::Integer(idle)) = world.property(bakery, "idle") else {
                panic!("idle")
            };
            (idle, world.status(bakery).unwrap())
        })
        .collect()
}

#[test]
fn a_sale_that_lifts_money_above_the_lowest_wage_resets_idle_and_prevents_the_close() {
    let mut manifest = world();
    manifest.modules.push(uses("windfall"));
    let days = idle_after_each_day(manifest, 3);
    assert_eq!(
        days,
        vec![
            (1, Status::Active),
            (0, Status::Active),
            (0, Status::Active)
        ]
    );
}

#[test]
fn holding_one_loaf_keeps_idle_at_0_and_the_business_open() {
    let days = idle_after_each_day(world_with(1), 4);
    assert_eq!(days, vec![(0, Status::Active); 4]);
}

#[test]
fn no_worker_holding_labour_keeps_idle_at_0_and_the_business_open() {
    let mut manifest = world();
    manifest.modules.retain(|used| used.id != "unsold_labour");
    let days = idle_after_each_day(manifest, 4);
    assert_eq!(days, vec![(0, Status::Active); 4]);
}

/// Asserts that `business` refuses `manifest` with a message containing every word.
fn assert_refused_naming(manifest: Manifest, case: &str, words: &[&str]) {
    match Model::start(manifest, &modules()) {
        Err(ManifestError::Install { module, reason }) => {
            assert_eq!(module, "business", "{case}: {reason}");
            for word in words {
                assert!(reason.contains(word), "{case}: {reason:?} lacks {word:?}");
            }
        }
        Err(other) => panic!("{case}: expected an install refusal, got {other:?}"),
        Ok(_) => panic!("{case}: installed"),
    }
}

#[test]
fn idle_days_above_0_refuses_when_worker_wage_or_idle_is_missing_naming_each() {
    for missing in [
        &["worker"][..],
        &["wage"],
        &["idle"],
        &["worker", "wage", "idle"],
    ] {
        let mut manifest = world();
        for name in missing {
            set_parameter(&mut manifest, "business", name, Value::Null);
        }
        assert_refused_naming(manifest, &missing.join("+"), missing);
    }
}

#[test]
fn idle_days_above_0_with_worker_wage_and_idle_all_missing_names_all_three() {
    let mut manifest = world();
    for name in ["worker", "wage", "idle"] {
        set_parameter(&mut manifest, "business", name, Value::Null);
    }
    match Model::start(manifest, &modules()) {
        Err(ManifestError::Install { module, reason }) => {
            assert_eq!(module, "business");
            assert_eq!(reason, "idle_days needs worker, wage, idle");
        }
        other => panic!("expected an install refusal, got {:?}", other.map(|_| ())),
    }
}

/// A refusal case: what is wrong, the word the refusal must contain, and the change.
type Case = (&'static str, &'static str, Box<dyn Fn(&mut Manifest)>);

#[test]
fn idle_days_above_0_refuses_an_idle_or_wage_property_that_is_missing_or_wrong() {
    let cases: Vec<Case> = vec![
        (
            "idle missing from the producer",
            "idle",
            Box::new(|m| m.entity_types[1].properties.retain(|p| p.name != "idle")),
        ),
        (
            "idle with minimum 1",
            "idle",
            Box::new(|m| {
                m.entity_types[1].properties.retain(|p| p.name != "idle");
                m.entity_types[1]
                    .properties
                    .push(whole_property("idle", 1, 1));
            }),
        ),
        (
            "idle with no minimum",
            "idle",
            Box::new(|m| {
                let idle = m.entity_types[1]
                    .properties
                    .iter_mut()
                    .find(|p| p.name == "idle")
                    .unwrap();
                idle.value_type = ValueType::Integer {
                    min: None,
                    max: None,
                };
            }),
        ),
        (
            "idle not a whole number",
            "idle",
            Box::new(|m| {
                let idle = m.entity_types[1]
                    .properties
                    .iter_mut()
                    .find(|p| p.name == "idle")
                    .unwrap();
                idle.value_type = ValueType::String;
                idle.default = Value::String(String::new()).into();
            }),
        ),
        (
            "wage missing from the worker type",
            "wage",
            Box::new(|m| {
                m.entity_types[3].properties.clear();
                for group in &mut m.initial[3..] {
                    group.values.clear();
                }
            }),
        ),
        (
            "wage is text",
            "wage",
            Box::new(|m| {
                let wage = &mut m.entity_types[3].properties[0];
                wage.value_type = ValueType::String;
                wage.default = Value::String(String::new()).into();
                for group in &mut m.initial[3..] {
                    group.values = vec![("wage".to_string(), Value::String(String::new()).into())];
                }
            }),
        ),
        (
            "worker type unknown",
            "nowhere",
            Box::new(|m| {
                set_parameter(
                    m,
                    "business",
                    "worker",
                    Value::String("nowhere".to_string()),
                )
            }),
        ),
    ];
    for (case, word, change) in cases {
        let mut manifest = world();
        change(&mut manifest);
        assert_refused_naming(manifest, case, &[word]);
    }
}

/// Each day's events and observed state for `days` days, and the final save.
fn run_days(model: &mut Model, days: usize) -> (Vec<(String, Vec<String>)>, Vec<u8>) {
    let seen = (0..days)
        .map(|_| {
            model.step().unwrap();
            (format!("{:?}", model.take_events()), common::observe(model))
        })
        .collect();
    (seen, model.save().unwrap().into())
}

#[test]
fn money_and_capital_are_conserved_through_the_window_and_the_close() {
    let mut model = Model::start(world(), &modules()).unwrap();
    for day in 1..=5 {
        model.step().unwrap();
        let world = model.world();
        let capital: i64 = world
            .entity_ids()
            .map(|id| world.stock(id, "capital").unwrap())
            .sum();
        assert_eq!(
            common::everyones_money(world).iter().sum::<i64>(),
            8,
            "day {day}"
        );
        assert_eq!(capital, 10, "day {day}");
    }
}

#[test]
fn two_runs_of_a_closing_window_give_the_same_events_and_save() {
    let first = run_days(&mut Model::start(world(), &modules()).unwrap(), 5);
    let second = run_days(&mut Model::start(world(), &modules()).unwrap(), 5);
    assert_eq!(first, second);
}

#[test]
fn a_checkpoint_saved_in_the_middle_of_a_window_matches_an_uninterrupted_run() {
    let whole = run_days(&mut Model::start(world(), &modules()).unwrap(), 5);
    for saved_after in [1, 2] {
        let mut model = Model::start(world(), &modules()).unwrap();
        let (mut seen, _) = run_days(&mut model, saved_after);
        let mut loaded = Model::load(&model.save().unwrap(), &modules()).unwrap();
        let (rest, save) = run_days(&mut loaded, 5 - saved_after);
        seen.extend(rest);
        assert_eq!((seen, save), whole, "saved after day {saved_after}");
    }
}

/// Sets a starting value of the bakery (entity 1), replacing any it had.
fn bakery_starts_with(manifest: &mut Manifest, name: &str, value: i64) {
    let values = &mut manifest.initial[1].values;
    values.retain(|(known, _)| known != name);
    values.push((name.to_string(), Value::Integer(value).into()));
}

#[test]
fn a_business_is_unable_only_when_its_money_is_below_the_lowest_wage_asked() {
    // Asks of 10 and 12, in either order, so neither the first nor the highest is the one used.
    for (asks, money, idle) in [
        ([10, 12], 9, 1),
        ([10, 12], 10, 0),
        ([10, 12], 11, 0),
        ([12, 10], 9, 1),
        ([12, 10], 10, 0),
        ([12, 10], 11, 0),
    ] {
        let mut manifest = world();
        bakery_starts_with(&mut manifest, "money", money);
        for (group, ask) in manifest.initial[3..].iter_mut().zip(asks) {
            group.values = vec![("wage".to_string(), Value::Integer(ask).into())];
        }
        let days = idle_after_each_day(manifest, 1);
        assert_eq!(
            days,
            vec![(idle, Status::Active)],
            "asks {asks:?}, money {money}"
        );
    }
}

#[test]
fn an_idle_counter_that_cannot_grow_stops_the_run_with_an_error() {
    let mut manifest = world();
    bakery_starts_with(&mut manifest, "idle", i64::MAX);
    let mut model = Model::start(manifest, &modules()).unwrap();
    let failure = model.step().unwrap_err().to_string();
    assert!(failure.contains("too large"), "{failure}");
}
