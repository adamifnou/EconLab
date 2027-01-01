//! `bank` is in the catalogue and refuses to be listed beside `fixed_money`.

use econlab_kernel::Value;
use econlab_mechanisms::catalogue;
use econlab_model::{ManifestError, Model};

mod common;
use common::bank::bank_world;
use common::uses;

#[test]
fn bank_is_listed_and_conflicts_with_fixed_money() {
    assert!(catalogue().iter().any(|module| module.id == "bank"));

    // `fixed_money` in place of `issued_money`, so that nothing but `bank` can conflict with it.
    let mut manifest = bank_world();
    let mut fixed = uses("fixed_money");
    fixed.parameters = vec![("property".to_string(), Value::String("money".to_string()))];
    manifest.modules[0] = fixed;
    let refused = Model::start(manifest, &catalogue()).err();
    assert!(
        matches!(&refused, Some(ManifestError::Conflict { module, with })
            if (module == "bank" && with == "fixed_money")
                || (module == "fixed_money" && with == "bank")),
        "{refused:?}"
    );
}
