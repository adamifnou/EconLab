//! The options on `inventory_pricing`: an employment target, a firing lag and a price-adoption chance.

use econlab_kernel::Value;
use econlab_mechanisms::catalogue;
use econlab_model::Model;

mod common;
use common::number;
use common::population::id;
use common::pricing::{Firm, world_with_workers};

#[test]
fn with_a_target_the_first_period_start_sets_it_to_the_workers_and_a_hire_decision_raises_it_by_one()
{
    // Firm 0 (i = 24, below the band) has two workers; its target starts at 0, not at 2.
    let firms = [Firm {
        inventory: 24,
        price: 115,
    }];
    let mut manifest = world_with_workers(&firms, &[0, 0]);
    let kind = manifest
        .entity_types
        .iter_mut()
        .find(|t| t.name == "firm")
        .unwrap();
    let mut property = kind.properties[0].clone();
    property.name = "target".to_string();
    kind.properties.push(property);
    manifest.initial[0]
        .values
        .push(("target".to_string(), Value::Integer(0).into()));
    common::set_parameter(
        &mut manifest,
        "inventory_pricing",
        "target",
        Value::String("target".to_string()),
    );
    let mut model = Model::start(manifest, &catalogue()).unwrap();
    assert_eq!(model.step_days(1).1, None);
    assert_eq!(number(model.world(), id(0), "target"), 3, "L* = l_f + 1");
    assert_eq!(number(model.world(), id(0), "vacancies"), 1);
}
