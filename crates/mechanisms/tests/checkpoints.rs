//! Saving a model as text and loading it again carries on exactly as if it had never stopped.

use econlab_kernel::{EntityType, Property, StepError, Value, ValueType};
use econlab_mechanisms::{catalogue, money_village, village};
use econlab_model::{Category, EntityGroup, Manifest, Model};

mod common;

const DAYS: u64 = 365;

fn show(v: &Value) -> String {
    match v {
        Value::Float(f) => format!("Float({:016x})", f.to_bits()),
        other => format!("{other:?}"),
    }
}

/// Everything observable about a model, floats by their bits.
fn observe(model: &Model) -> Vec<String> {
    let w = model.world();
    let resources: Vec<&str> = model
        .manifest()
        .resources
        .iter()
        .map(|r| r.name.as_str())
        .collect();
    let mut out = vec![
        format!("tick {}", model.tick()),
        format!("{:?}", w.check_stocks()),
        format!("{:?}", model.manifest()),
    ];
    for e in w.entity_ids() {
        let kind = w.type_name(e).unwrap();
        let props: Vec<String> = w
            .entity_type(kind)
            .unwrap()
            .properties
            .iter()
            .map(|p| show(&w.property(e, &p.name).unwrap()))
            .collect();
        let stocks: Vec<String> = resources
            .iter()
            .map(|r| format!("{:?}", w.stock(e, r)))
            .collect();
        out.push(format!(
            "{e:?} {kind} {} {:?} {props:?} {stocks:?}",
            w.created_at(e).unwrap(),
            w.status(e).unwrap(),
        ));
    }
    for r in &resources {
        out.push(format!("{r} {:?}", w.stock_flow(r)));
    }
    out
}

type Day = (Vec<String>, String);

/// The uninterrupted run: what each day from 0 to 365 looked like, events taken every day.
fn uninterrupted(manifest: &Manifest) -> Vec<Day> {
    let mut model = Model::start(manifest.clone(), &catalogue()).unwrap();
    let mut days = vec![(observe(&model), format!("{:?}", model.take_events()))];
    for day in 1..=DAYS {
        assert_eq!(model.step(), Ok(day));
        days.push((observe(&model), format!("{:?}", model.take_events())));
    }
    days
}

fn step_and_compare(model: &mut Model, day: u64, expected: &[Day], name: &str) {
    assert_eq!(model.step(), Ok(day), "{name}");
    assert_eq!(
        observe(model),
        expected[day as usize].0,
        "{name}: state on day {day}"
    );
    assert_eq!(
        format!("{:?}", model.take_events()),
        expected[day as usize].1,
        "{name}: events on day {day}"
    );
}

fn check_text(text: &str, name: &str) {
    let (first, rest) = text
        .split_once('\n')
        .unwrap_or_else(|| panic!("{name}: one line"));
    let sum = first
        .strip_prefix("econlab-checkpoint 1 ")
        .unwrap_or_else(|| panic!("{name}: first line {first:?}"));
    assert!(
        sum.len() == 16 && sum.chars().all(|c| matches!(c, '0'..='9' | 'a'..='f')),
        "{name}: checksum {sum:?}"
    );
    assert!(!rest.is_empty(), "{name}");
}

/// Saves, checks the text, loads it, and checks the loaded model starts without events.
fn save_and_load(model: &Model, name: &str) -> Model {
    let text = model.save().unwrap();
    check_text(&text, name);
    assert_eq!(model.save().unwrap(), text, "{name}: saving twice");
    let mut loaded = Model::load(&text, &catalogue()).unwrap();
    assert_eq!(loaded.tick(), model.tick(), "{name}");
    assert!(loaded.take_events().is_empty(), "{name}");
    assert_eq!(
        loaded.save().unwrap(),
        text,
        "{name}: loading and saving again"
    );
    loaded
}

#[test]
fn a_saved_and_loaded_model_matches_an_uninterrupted_run_every_day() {
    // Five workers make 20 loaves a day for 30 wanted.
    let mut groups: Vec<_> = (0..5).map(|_| common::household(6, 8, 0)).collect();
    groups.push(common::bakery(0));
    let short = common::village_of(groups);
    // Households start with unequal money and keep a bread reserve, so money and bread stay
    // with them overnight and day 100 differs from day 0.
    let mut overnight = money_village();
    let template = overnight.initial[0].clone();
    let households: Vec<_> = (0..10)
        .map(|i| {
            let mut group = template.clone();
            group.count = 1;
            for (name, value) in &mut group.values {
                if name == "money" {
                    *value = Value::Integer(5 * i);
                }
            }
            group
        })
        .collect();
    overnight.initial.splice(0..1, households);
    common::set_parameter(&mut overnight, "subsistence", "reserve", Value::Integer(2));
    let table = [
        ("village", village()),
        (
            "money village with money and bread kept overnight",
            overnight,
        ),
        ("money_village", money_village()),
        ("short of bread", short),
    ];
    for (name, manifest) in table {
        let expected = uninterrupted(&manifest);
        if name.starts_with("money village with") {
            let mut model = Model::start(manifest.clone(), &catalogue()).unwrap();
            let money = |model: &Model| -> Vec<String> {
                let w = model.world();
                w.entity_ids()
                    .map(|e| show(&w.property(e, "money").unwrap()))
                    .collect()
            };
            let at_start = money(&model);
            for _ in 0..100 {
                model.step().unwrap();
            }
            assert_ne!(money(&model), at_start);
            let w = model.world();
            assert!(
                w.entity_ids()
                    .any(|e| w.stock(e, "bread").unwrap() > 0 && w.property(e, "need").is_ok())
            );
        }
        if name == "short of bread" {
            let mut probe = Model::start(manifest.clone(), &catalogue()).unwrap();
            probe.step().unwrap();
            let w = probe.world();
            let went_short = w
                .entity_ids()
                .any(|e| matches!(w.property(e, "unmet"), Ok(Value::Integer(n)) if n > 0));
            assert!(went_short, "someone should go short");
        }

        // Saved and loaded after day 100.
        let mut model = Model::start(manifest.clone(), &catalogue()).unwrap();
        for day in 1..=100 {
            assert_eq!(model.step(), Ok(day));
        }
        assert_eq!(observe(&model), expected[100].0, "{name}");
        let mut loaded = save_and_load(&model, name);
        assert_eq!(observe(&loaded), expected[100].0, "{name}: loaded");
        for day in 101..=DAYS {
            step_and_compare(&mut loaded, day, &expected, name);
        }

        // Saved and loaded at day 0.
        let model = Model::start(manifest.clone(), &catalogue()).unwrap();
        let mut loaded = save_and_load(&model, name);
        for day in 1..=DAYS {
            step_and_compare(&mut loaded, day, &expected, name);
        }

        // Saved and loaded after every one of the first 30 days.
        let mut model = Model::start(manifest, &catalogue()).unwrap();
        model.take_events();
        for day in 1..=30 {
            step_and_compare(&mut model, day, &expected, name);
            model = save_and_load(&model, name);
        }
    }
}

/// A test module whose process, on day 5, tries to create 5 money out of nothing.
fn money_maker() -> econlab_model::Module {
    common::module("maker", vec![], vec![], vec![], |setup| {
        setup.add_process(common::daily("make", "settlement", |tick| {
            if tick.number() == 5 {
                let mut tx = tick.begin("make", None, &[], &[])?;
                tx.create_entity("purse", &[("money", Value::Integer(5))])?;
                tx.commit()?;
            }
            Ok(())
        }));
        Ok(())
    })
}

fn purse_manifest() -> Manifest {
    let purse = |amount: i64| EntityGroup {
        entity_type: "purse".to_string(),
        count: 1,
        values: vec![("money".to_string(), Value::Integer(amount))],
        stocks: vec![],
    };
    let mut modules = vec![common::uses("fixed_money"), common::uses("maker")];
    modules[0].parameters = vec![("property".to_string(), Value::String("money".to_string()))];
    Manifest {
        modules,
        absent: common::ALL_CATEGORIES
            .into_iter()
            .filter(|category| *category != Category::Finance)
            .collect(),
        entity_types: vec![EntityType {
            name: "purse".to_string(),
            version: 1,
            properties: vec![Property {
                name: "money".to_string(),
                value_type: ValueType::Integer {
                    min: Some(0),
                    max: None,
                },
                optional: false,
                default: Value::Integer(0),
                unit: None,
                mutable: true,
            }],
        }],
        resources: vec![],
        initial: vec![purse(10), purse(5)],
        ..village()
    }
}

#[test]
fn fixed_money_still_refuses_to_make_money_after_loading() {
    let mut modules = catalogue();
    modules.push(money_maker());
    let mut model = Model::start(purse_manifest(), &modules).unwrap();
    for day in 1..=3 {
        assert_eq!(model.step(), Ok(day));
    }
    let text = model.save().unwrap();
    assert_eq!(model.step(), Ok(4));
    let uninterrupted = model.step();
    let Err(StepError::Process {
        tick: 5, reason, ..
    }) = &uninterrupted
    else {
        panic!("expected the supply check to stop day 5: {uninterrupted:?}");
    };
    assert!(reason.contains("fixed_money/supply"), "{reason}");

    let mut loaded = Model::load(&text, &modules).unwrap();
    assert_eq!(loaded.step(), Ok(4));
    assert_eq!(loaded.step(), uninterrupted);
    assert_eq!(loaded.tick(), 4);
    assert_eq!(loaded.world().entity_ids().count(), 2);
}
