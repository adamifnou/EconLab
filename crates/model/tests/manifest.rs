use econlab_kernel::{Calendar, Period, engine_version};
use econlab_model::{Category, Manifest, Model};

const ALL_CATEGORIES: [Category; 9] = [
    Category::Behavior,
    Category::Information,
    Category::Demographics,
    Category::Production,
    Category::Allocation,
    Category::Finance,
    Category::Ownership,
    Category::Institutions,
    Category::ExternalSector,
];

/// A manifest with no modules, every category absent and nothing else in it.
fn bare_manifest() -> Manifest {
    Manifest {
        name: "bare".to_string(),
        version: 1,
        engine: engine_version().to_string(),
        modules: vec![],
        absent: ALL_CATEGORIES.to_vec(),
        entity_types: vec![],
        resources: vec![],
        initial: vec![],
        calendar: Calendar {
            unit: "day".to_string(),
            periods: vec![Period {
                name: "week".to_string(),
                ticks: 7,
            }],
        },
        phases: ["first", "second"].map(String::from).to_vec(),
        seed: 42,
    }
}

#[test]
fn a_manifest_with_no_modules_and_every_category_absent_starts_and_steps() {
    let manifest = bare_manifest();
    let mut model = Model::start(manifest.clone(), &[]).unwrap();

    assert_eq!(model.step(), Ok(1));
    assert_eq!(model.step(), Ok(2));
    assert_eq!(model.seed(), 42);
    assert!(model.world().events().is_empty());
    assert_eq!(model.manifest(), &manifest);
}
