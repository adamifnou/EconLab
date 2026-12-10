use econlab_kernel::ValueType;
use econlab_model::{
    Interface, Manifest, ManifestError, Model, Module, ModuleUse, Parameter, Setup,
};

mod common;
use common::{Installed, bare_manifest, module};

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
    let catalogue = [made("cow", 52, &[], &[])];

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
    };
    let faulty = Module {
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
