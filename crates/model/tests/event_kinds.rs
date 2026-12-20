mod common;
use common::{Installed, bare_manifest, module, uses};
use econlab_model::{Model, Setup};

fn declares_work_consume(setup: &mut Setup<'_>) -> Installed {
    setup.declare_events(&["work", "consume"]);
    Ok(())
}

fn declares_consume_produce(setup: &mut Setup<'_>) -> Installed {
    setup.declare_events(&["consume", "produce"]);
    Ok(())
}

fn declares_nothing(_: &mut Setup<'_>) -> Installed {
    Ok(())
}

#[test]
fn event_kinds_are_the_sorted_union_of_declared_and_built_in_kinds() {
    let mut manifest = bare_manifest();
    manifest.modules = vec![uses("a"), uses("b")];
    let catalogue = [
        module("a", declares_work_consume),
        module("b", declares_consume_produce),
    ];
    let model = Model::start(manifest, &catalogue).unwrap();
    assert_eq!(
        model.event_kinds(),
        ["consume", "expire", "produce", "rules", "setup", "work"]
    );

    let mut manifest = bare_manifest();
    manifest.modules = vec![uses("n")];
    let model = Model::start(manifest, &[module("n", declares_nothing)]).unwrap();
    assert_eq!(model.event_kinds(), ["expire", "rules", "setup"]);
}
