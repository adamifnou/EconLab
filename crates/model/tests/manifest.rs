use econlab_kernel::{Calendar, Period, engine_version};
use econlab_model::{Category, Manifest, ManifestError, Model};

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

#[test]
fn the_model_name_and_engine_version_are_checked_first() {
    let running = engine_version();
    let start = |name: &str, engine: &str| {
        let manifest = Manifest {
            name: name.to_string(),
            engine: engine.to_string(),
            ..bare_manifest()
        };
        Model::start(manifest, &[]).err()
    };

    let empty = start("", running).unwrap();
    assert_eq!(empty, ManifestError::EmptyName);

    let wrong = start("bare", "999.0.0").unwrap();
    assert_eq!(
        wrong,
        ManifestError::WrongEngine {
            wanted: "999.0.0".to_string(),
            running: running.to_string(),
        }
    );

    assert_eq!(start("", "999.0.0"), Some(ManifestError::EmptyName));
    assert_eq!(start("bare", running), None);

    let empty_message = empty.to_string();
    let wrong_message = wrong.to_string();
    assert!(!empty_message.is_empty());
    assert_ne!(empty_message, wrong_message);
    assert!(wrong_message.contains("999.0.0"), "{wrong_message}");
    assert!(wrong_message.contains(running), "{wrong_message}");
    let _: &dyn std::error::Error = &wrong;
}
