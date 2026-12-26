//! Branching a model from a checkpoint under a seed.

use econlab_kernel::{EntityType, Resource, ResourceNature, Value, ValueType};
use econlab_model::{
    Category, EntityGroup, LoadError, Manifest, Model, Module, ModuleUse, Parameter,
    ParameterChange, Setup, standard_phases,
};

mod common;
use common::{ALL_CATEGORIES, Installed, bare_manifest, module, process};

// Every day each farm gets a random 1 to `max` grain.
fn install_rain(setup: &mut Setup<'_>) -> Installed {
    let Some(Value::Integer(max)) = setup.parameter("max").cloned() else {
        return Err("max".into());
    };
    setup.add_process(process("rain", "production", "day", 0, move |tick| {
        let random = tick.random("rain");
        let ids: Vec<_> = tick.entity_ids().collect();
        let mut tx = tick.begin("rain", None, &[], &[])?;
        for id in ids {
            tx.add(id, "grain", random.for_entity(id).between(1, max)?)?;
        }
        tx.commit()?;
        Ok(())
    }));
    Ok(())
}

fn catalogue() -> Vec<Module> {
    vec![Module {
        description: Default::default(),
        repeatable: false,
        categories: vec![Category::ExternalSector],
        parameters: vec![Parameter {
            name: "max".to_string(),
            value_type: ValueType::Integer {
                min: Some(1),
                max: None,
            },
            default: Some(Value::Integer(1000)),
            unit: None,
            per_agent: false,
        }],
        ..module("rain", install_rain)
    }]
}

fn manifest(seed: u64) -> Manifest {
    Manifest {
        absent: ALL_CATEGORIES
            .into_iter()
            .filter(|category| *category != Category::ExternalSector)
            .collect(),
        modules: vec![ModuleUse {
            id: "rain".to_string(),
            version: 1,
            parameters: vec![],
        }],
        entity_types: vec![EntityType {
            name: "Farm".to_string(),
            version: 1,
            properties: vec![],
        }],
        resources: vec![Resource {
            name: "grain".to_string(),
            unit: "kg".to_string(),
            nature: ResourceNature::Consumable,
            storable: true,
            transformable: true,
            transferable: true,
            location_dependent: false,
        }],
        initial: vec![EntityGroup {
            entity_type: "Farm".to_string(),
            count: 3,
            values: vec![],
            stocks: vec![("grain".to_string(), 10)],
        }],
        phases: standard_phases(),
        seed,
        ..bare_manifest()
    }
}

#[test]
fn a_branch_under_the_checkpoints_own_seed_matches_the_uninterrupted_run() {
    let mut whole = Model::start(manifest(7), &catalogue()).unwrap();
    whole.step_days(3);
    let checkpoint = whole.save().unwrap();
    whole.step_days(5);

    let mut branch = Model::branch(&checkpoint, &catalogue(), 7).unwrap();
    assert_eq!(branch.step_days(5).1, None);

    assert_eq!(branch.save().unwrap(), whole.save().unwrap());
}

#[test]
fn branches_under_different_seeds_are_equal_at_the_branch_tick_and_differ_after_it() {
    let mut whole = Model::start(manifest(7), &catalogue()).unwrap();
    whole.step_days(3);
    let checkpoint = whole.save().unwrap();

    let mut first = Model::branch(&checkpoint, &catalogue(), 100).unwrap();
    let mut second = Model::branch(&checkpoint, &catalogue(), 200).unwrap();
    assert_eq!(first.tick(), 3);
    assert_eq!(second.tick(), 3);
    assert_eq!(first.snapshot(), second.snapshot());

    first.step_days(5);
    second.step_days(5);
    assert_ne!(first.snapshot(), second.snapshot());
}

#[test]
fn branch_changed_with_nothing_changed_is_a_plain_branch_and_with_a_parameter_changed_differs_after_load()
 {
    let mut whole = Model::start(manifest(7), &catalogue()).unwrap();
    whole.step_days(3);
    let checkpoint = whole.save().unwrap();
    let same = Model::load(&checkpoint, &catalogue())
        .unwrap()
        .manifest()
        .clone();

    let mut plain = Model::branch(&checkpoint, &catalogue(), 100).unwrap();
    let (mut unchanged, differences) =
        Model::branch_changed(&checkpoint, &catalogue(), 100, &same).unwrap();
    assert_eq!(differences, vec![]);
    assert_eq!(unchanged.snapshot(), plain.snapshot());

    let mut changed = same.clone();
    changed.modules[0].parameters = vec![("max".to_string(), Value::Integer(5))];
    let (mut other, differences) =
        Model::branch_changed(&checkpoint, &catalogue(), 100, &changed).unwrap();
    assert_eq!(
        differences,
        vec![ParameterChange {
            module: "rain".to_string(),
            parameter: "max".to_string(),
            from: Some(Value::Integer(1000)),
            to: Some(Value::Integer(5)),
        }]
    );
    assert_eq!(other.snapshot(), plain.snapshot());

    plain.step_days(5);
    unchanged.step_days(5);
    other.step_days(5);
    assert_eq!(unchanged.snapshot(), plain.snapshot());
    assert_ne!(other.snapshot(), plain.snapshot());
}

#[test]
fn branch_changed_refuses_any_change_but_module_parameter_values() {
    let mut whole = Model::start(manifest(7), &catalogue()).unwrap();
    whole.step_days(3);
    let checkpoint = whole.save().unwrap();
    let same = Model::load(&checkpoint, &catalogue())
        .unwrap()
        .manifest()
        .clone();

    let mut seed = same.clone();
    seed.seed = 8;
    let mut version = same.clone();
    version.modules[0].version = 2;
    let mut added = same.clone();
    added.modules.push(ModuleUse {
        id: "other".to_string(),
        version: 1,
        parameters: vec![],
    });
    let mut removed = same.clone();
    removed.modules.clear();
    let mut farms = same.clone();
    farms.initial[0].count = 4;

    for (what, changed) in [
        ("seed", seed),
        ("version", version),
        ("added", added),
        ("removed", removed),
        ("farms", farms),
    ] {
        let refused = Model::branch_changed(&checkpoint, &catalogue(), 100, &changed);
        assert!(
            matches!(refused, Err(LoadError::NotAParameterChange)),
            "{what} was not refused"
        );
    }

    let mut parameter = same;
    parameter.modules[0].parameters = vec![("max".to_string(), Value::Integer(5))];
    assert!(Model::branch_changed(&checkpoint, &catalogue(), 100, &parameter).is_ok());
}

// A repeatable module whose process is named after its parameter `n`.
fn install_tally(setup: &mut Setup<'_>) -> Installed {
    let Some(Value::Integer(n)) = setup.parameter("n").cloned() else {
        return Err("n".into());
    };
    setup.add_process(process(&format!("run{n}"), "production", "day", 0, |_| {
        Ok(())
    }));
    Ok(())
}

#[test]
fn branch_changed_compares_each_entry_of_a_repeatable_module_with_the_same_numbered_old_entry() {
    let tally = Module {
        repeatable: true,
        parameters: vec![Parameter {
            name: "n".to_string(),
            value_type: ValueType::Integer {
                min: None,
                max: None,
            },
            default: None,
            unit: None,
            per_agent: false,
        }],
        ..module("tally", install_tally)
    };
    let entry = |n: i64| ModuleUse {
        id: "tally".to_string(),
        version: 1,
        parameters: vec![("n".to_string(), Value::Integer(n))],
    };
    let mut start = manifest(7);
    start.absent = ALL_CATEGORIES.to_vec();
    start.modules = vec![entry(1), entry(2)];
    let mut model = Model::start(start.clone(), std::slice::from_ref(&tally)).unwrap();
    model.step_days(3);
    let checkpoint = model.save().unwrap();

    let (_, differences) =
        Model::branch_changed(&checkpoint, std::slice::from_ref(&tally), 100, &start).unwrap();
    assert_eq!(differences, vec![]);

    let mut changed = start.clone();
    changed.modules[1] = entry(3);
    let (_, differences) = Model::branch_changed(&checkpoint, &[tally], 100, &changed).unwrap();
    assert_eq!(
        differences,
        vec![ParameterChange {
            module: "tally".to_string(),
            parameter: "n".to_string(),
            from: Some(Value::Integer(2)),
            to: Some(Value::Integer(3)),
        }]
    );
}
