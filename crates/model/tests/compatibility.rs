use econlab_kernel::{EntityType, Value, ValueType};
use econlab_model::{
    Category, Interface, Manifest, ManifestError, Model, Module, ModuleUse, Parameter, Setup,
};

mod common;
use common::{ALL_CATEGORIES, Installed, bare_manifest, module};

fn nothing(_: &mut Setup<'_>) -> Installed {
    Ok(())
}

fn grid(version: u32) -> Interface {
    Interface {
        name: "power_grid".to_string(),
        version,
    }
}

fn water() -> Interface {
    Interface {
        name: "water_main".to_string(),
        version: 1,
    }
}

fn made(id: &str, version: u32, provides: &[Interface], requires: &[Interface]) -> Module {
    Module {
        description: Default::default(),
        repeatable: false,
        version,
        provides: provides.to_vec(),
        requires: requires.to_vec(),
        ..module(id, nothing)
    }
}

/// Starts the listed (id, version) modules, giving no parameters.
fn start(listed: &[(&str, u32)], catalogue: &[Module]) -> Option<ManifestError> {
    let manifest = Manifest {
        modules: listed
            .iter()
            .map(|(id, version)| ModuleUse {
                id: id.to_string(),
                version: *version,
                parameters: vec![],
            })
            .collect(),
        ..bare_manifest()
    };
    Model::start(manifest, catalogue).err()
}

fn mentions(error: &ManifestError, words: &[&str]) {
    let message = error.to_string();
    for word in words {
        assert!(message.contains(word), "{message} lacks {word}");
    }
}

#[test]
fn module_versions_must_match_exactly_and_each_module_is_listed_once() {
    let catalogue = [made("cow", 52, &[], &[]), made("pig", 1, &[], &[])];

    let below = start(&[("cow", 51)], &catalogue).unwrap();
    assert_eq!(
        below,
        ManifestError::WrongModuleVersion {
            module: "cow".to_string(),
            wanted: 51,
            available: 52,
        }
    );
    mentions(&below, &["cow", "51", "52"]);

    let above = start(&[("cow", 53)], &catalogue).unwrap();
    assert_eq!(
        above,
        ManifestError::WrongModuleVersion {
            module: "cow".to_string(),
            wanted: 53,
            available: 52,
        }
    );
    mentions(&above, &["cow", "53", "52"]);
    assert_ne!(below.to_string(), above.to_string());

    assert_eq!(start(&[("cow", 52)], &catalogue), None);

    let twice = start(&[("cow", 52), ("cow", 52)], &catalogue).unwrap();
    assert_eq!(twice, ManifestError::DuplicateModule("cow".to_string()));
    mentions(&twice, &["cow"]);
    let apart = start(&[("cow", 52), ("pig", 1), ("cow", 52)], &catalogue);
    assert_eq!(apart, Some(twice));
}

#[test]
fn a_required_interface_must_come_from_a_module_listed_earlier_at_that_version() {
    let missing = |module: &str, interface: Interface| {
        Some(ManifestError::MissingInterface {
            module: module.to_string(),
            interface,
        })
    };
    let user = || made("user", 1, &[], &[grid(7)]);
    let maker = || made("maker", 1, &[grid(7)], &[]);
    let filler = || made("filler", 1, &[], &[]);

    // Nobody provides it.
    let nobody = start(&[("user", 1)], &[user()]);
    assert_eq!(nobody, missing("user", grid(7)));
    mentions(nobody.as_ref().unwrap(), &["user", "power_grid", "7"]);

    // Provided at another version.
    let other = made("maker", 1, &[grid(8)], &[]);
    assert_eq!(
        start(&[("maker", 1), ("user", 1)], &[other, user()]),
        missing("user", grid(7))
    );

    // Provided only by a module listed later: refused, and fine once swapped.
    let catalogue = [user(), maker()];
    assert_eq!(
        start(&[("user", 1), ("maker", 1)], &catalogue),
        missing("user", grid(7))
    );
    assert_eq!(start(&[("maker", 1), ("user", 1)], &catalogue), None);

    // Only by itself.
    let selfish = made("selfish", 1, &[grid(7)], &[grid(7)]);
    assert_eq!(
        start(&[("selfish", 1)], &[selfish]),
        missing("selfish", grid(7))
    );

    // Two modules needing each other fail in either order.
    let p = made("p", 1, &[grid(7)], &[water()]);
    let q = made("q", 1, &[water()], &[grid(7)]);
    let catalogue = [p, q];
    assert_eq!(
        start(&[("p", 1), ("q", 1)], &catalogue),
        missing("p", water())
    );
    assert_eq!(
        start(&[("q", 1), ("p", 1)], &catalogue),
        missing("q", grid(7))
    );

    // Any earlier module will do, not only the previous one.
    let catalogue = [maker(), filler(), user()];
    assert_eq!(
        start(&[("maker", 1), ("filler", 1), ("user", 1)], &catalogue),
        None
    );

    // One of several provided interfaces.
    let several = made("several", 1, &[water(), grid(7)], &[]);
    assert_eq!(
        start(&[("several", 1), ("user", 1)], &[several, user()]),
        None
    );

    // Two earlier providers.
    let twin = made("twin", 1, &[grid(7)], &[]);
    let catalogue = [maker(), twin, user()];
    assert_eq!(
        start(&[("maker", 1), ("twin", 1), ("user", 1)], &catalogue),
        None
    );
}

#[test]
fn a_module_is_checked_version_then_interface_then_parameters_and_in_manifest_order() {
    let needs_cap = Parameter {
        name: "cap".to_string(),
        value_type: ValueType::Integer {
            min: None,
            max: None,
        },
        default: None,
        unit: None,
        per_agent: false,
    };
    let faulty = Module {
        description: Default::default(),
        repeatable: false,
        parameters: vec![needs_cap],
        ..made("faulty", 2, &[], &[grid(7)])
    };
    let wrong_version = ManifestError::WrongModuleVersion {
        module: "faulty".to_string(),
        wanted: 1,
        available: 2,
    };
    let missing_interface = ManifestError::MissingInterface {
        module: "faulty".to_string(),
        interface: grid(7),
    };
    let missing_parameter = ManifestError::MissingParameter {
        module: "faulty".to_string(),
        parameter: "cap".to_string(),
    };
    let catalogue = [faulty, made("cow", 52, &[], &[])];

    assert_eq!(start(&[("faulty", 1)], &catalogue), Some(wrong_version));
    assert_eq!(start(&[("faulty", 2)], &catalogue), Some(missing_interface));
    let provider = made("grid_maker", 1, &[grid(7)], &[]);
    let catalogue = [catalogue.to_vec(), vec![provider]].concat();
    assert_eq!(
        start(&[("grid_maker", 1), ("faulty", 2)], &catalogue),
        Some(missing_parameter.clone())
    );

    // The first module's fault comes before the second's.
    assert_eq!(
        start(&[("grid_maker", 1), ("faulty", 2), ("cow", 99)], &catalogue),
        Some(missing_parameter)
    );
}

fn conflicting(id: &str, with: &[&str]) -> Module {
    Module {
        description: Default::default(),
        repeatable: false,
        conflicts: with.iter().map(|id| id.to_string()).collect(),
        ..made(id, 1, &[], &[])
    }
}

fn listed(modules: &[&str]) -> Vec<ModuleUse> {
    modules
        .iter()
        .map(|id| ModuleUse {
            id: id.to_string(),
            version: 1,
            parameters: vec![],
        })
        .collect()
}

fn conflict(module: &str, with: &str) -> Option<ManifestError> {
    Some(ManifestError::Conflict {
        module: module.to_string(),
        with: with.to_string(),
    })
}

#[test]
fn two_listed_modules_may_not_conflict_whichever_declares_it() {
    let alpha = || conflicting("alpha", &["beta"]);
    let beta = || conflicting("beta", &[]);
    let beta_declares = || conflicting("beta", &["alpha"]);
    let alpha_quiet = || conflicting("alpha", &[]);
    let filler = || conflicting("filler", &[]);
    let run = |modules: &[&str], catalogue: &[Module]| {
        let manifest = Manifest {
            modules: listed(modules),
            ..bare_manifest()
        };
        Model::start(manifest, catalogue).err()
    };

    // The error names the earlier listed module, then the later.
    let found = run(&["alpha", "beta"], &[alpha(), beta()]);
    assert_eq!(found, conflict("alpha", "beta"));
    mentions(found.as_ref().unwrap(), &["alpha", "beta"]);
    assert_eq!(
        run(&["beta", "alpha"], &[alpha(), beta()]),
        conflict("beta", "alpha")
    );
    assert_eq!(
        run(&["alpha", "beta"], &[alpha_quiet(), beta_declares()]),
        conflict("alpha", "beta")
    );
    assert_eq!(
        run(&["beta", "alpha"], &[alpha_quiet(), beta_declares()]),
        conflict("beta", "alpha")
    );
    // Not next to each other.
    assert_eq!(
        run(&["alpha", "filler", "beta"], &[alpha(), beta(), filler()]),
        conflict("alpha", "beta")
    );
    // Declared against a module that is not listed.
    assert_eq!(
        run(&["alpha", "filler"], &[alpha(), beta(), filler()]),
        None
    );
    assert_eq!(run(&["alpha"], &[conflicting("alpha", &["ghost"])]), None);
}

fn using(id: &str, categories: &[Category]) -> Module {
    Module {
        description: Default::default(),
        repeatable: false,
        categories: categories.to_vec(),
        ..made(id, 1, &[], &[])
    }
}

/// Words only, so "ExternalSector" matches however the message spells it.
fn squashed(text: &str) -> String {
    text.chars()
        .filter(|c| c.is_alphanumeric())
        .collect::<String>()
        .to_lowercase()
}

#[test]
fn every_category_is_used_or_absent_but_not_both() {
    let absent_but = |used: Category| {
        ALL_CATEGORIES
            .into_iter()
            .filter(|category| *category != used)
            .collect::<Vec<_>>()
    };
    let run = |absent: Vec<Category>, modules: &[&str], catalogue: &[Module]| {
        let manifest = Manifest {
            modules: listed(modules),
            absent,
            ..bare_manifest()
        };
        Model::start(manifest, catalogue).err()
    };

    for category in ALL_CATEGORIES {
        let error = run(absent_but(category), &[], &[]);
        assert_eq!(error, Some(ManifestError::UndeclaredCategory(category)));
        assert!(
            squashed(&error.unwrap().to_string()).contains(&squashed(&format!("{category:?}"))),
            "{category:?}"
        );
    }

    let banker = using("banker", &[Category::Finance]);
    let used = run(
        ALL_CATEGORIES.to_vec(),
        &["banker"],
        std::slice::from_ref(&banker),
    );
    assert_eq!(
        used,
        Some(ManifestError::UsedCategory {
            category: Category::Finance,
            module: "banker".to_string(),
        })
    );
    let message = used.unwrap().to_string();
    assert!(message.contains("banker"), "{message}");
    assert!(squashed(&message).contains("finance"), "{message}");

    // Used and not absent; and shared by two modules.
    let absent = absent_but(Category::Finance);
    assert_eq!(
        run(absent.clone(), &["banker"], std::slice::from_ref(&banker)),
        None
    );
    let lender = using("lender", &[Category::Finance]);
    assert_eq!(run(absent, &["banker", "lender"], &[banker, lender]), None);
}

#[test]
fn conflicts_come_after_module_checks_and_before_category_and_registration_checks() {
    let needs_cap = Module {
        description: Default::default(),
        repeatable: false,
        parameters: vec![Parameter {
            name: "cap".to_string(),
            value_type: ValueType::Boolean,
            default: None,
            unit: None,
            per_agent: false,
        }],
        ..made("capped", 1, &[], &[])
    };
    let catalogue = [
        conflicting("alpha", &["beta"]),
        conflicting("beta", &[]),
        needs_cap,
    ];
    let duplicate_types = || {
        let entity_type = EntityType {
            name: "Pot".to_string(),
            version: 1,
            properties: vec![],
        };
        vec![entity_type.clone(), entity_type]
    };
    let without_finance = || {
        ALL_CATEGORIES
            .into_iter()
            .filter(|category| *category != Category::Finance)
            .collect::<Vec<_>>()
    };
    let run = |modules: &[&str], absent: Vec<Category>, entity_types: Vec<EntityType>| {
        let manifest = Manifest {
            modules: listed(modules),
            absent,
            entity_types,
            ..bare_manifest()
        };
        Model::start(manifest, &catalogue).err()
    };
    let all = || ALL_CATEGORIES.to_vec();

    // A later module's parameter fault, before an earlier pair's conflict.
    assert_eq!(
        run(&["alpha", "beta", "capped"], all(), vec![]),
        Some(ManifestError::MissingParameter {
            module: "capped".to_string(),
            parameter: "cap".to_string(),
        })
    );
    // A conflict, before a category fault.
    assert_eq!(
        run(&["alpha", "beta"], without_finance(), vec![]),
        conflict("alpha", "beta")
    );
    // A category fault, before a registration error.
    assert_eq!(
        run(&[], without_finance(), duplicate_types()),
        Some(ManifestError::UndeclaredCategory(Category::Finance))
    );
    assert!(matches!(
        run(&[], all(), duplicate_types()),
        Some(ManifestError::Registration(_))
    ));
}

#[test]
fn a_repeatable_module_may_be_listed_again_and_each_entry_installs_with_its_own_parameters() {
    fn install_named_by_n(setup: &mut Setup<'_>) -> Installed {
        let Some(Value::Integer(n)) = setup.parameter("n").cloned() else {
            return Err("n is not a whole number".into());
        };
        setup.add_process(common::process(
            &format!("run{n}"),
            "first",
            "day",
            0,
            |_| Ok(()),
        ));
        Ok(())
    }
    let copier = Module {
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
        ..module("copier", install_named_by_n)
    };
    let entry = |n: i64| ModuleUse {
        id: "copier".to_string(),
        version: 1,
        parameters: vec![("n".to_string(), Value::Integer(n))],
    };
    let manifest = Manifest {
        modules: vec![entry(1), entry(2)],
        ..bare_manifest()
    };

    let model = Model::start(manifest, &[copier]).unwrap();

    let names: Vec<String> = model
        .processes()
        .into_iter()
        .map(|(_, name)| name)
        .collect();
    assert_eq!(names, ["copier/run1", "copier/run2"]);
}
