//! Branching a model from a checkpoint under a seed.

use econlab_kernel::{EntityType, Resource, ResourceNature};
use econlab_model::{
    Category, EntityGroup, Manifest, Model, Module, ModuleUse, Setup, standard_phases,
};

mod common;
use common::{ALL_CATEGORIES, Installed, bare_manifest, module, process};

// Every day each farm gets a random 1 to 1000 grain.
fn install_rain(setup: &mut Setup<'_>) -> Installed {
    setup.add_process(process("rain", "production", "day", 0, |tick| {
        let random = tick.random("rain");
        let ids: Vec<_> = tick.entity_ids().collect();
        let mut tx = tick.begin("rain", None, &[], &[])?;
        for id in ids {
            tx.add(id, "grain", random.for_entity(id).between(1, 1000)?)?;
        }
        tx.commit()?;
        Ok(())
    }));
    Ok(())
}

fn catalogue() -> Vec<Module> {
    vec![Module {
        description: Default::default(),
        categories: vec![Category::ExternalSector],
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
