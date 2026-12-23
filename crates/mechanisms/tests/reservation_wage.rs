//! The module `reservation_wage`: a jobless worker lowers its reservation wage; a better income raises it.

use econlab_kernel::Value;
use econlab_mechanisms::catalogue;
use econlab_model::Model;

mod common;
use common::employment::{MONTH, Worker, employment_manifest};
use common::population::id;
use common::{number, uses};

#[test]
fn a_worker_with_no_employer_cuts_its_reservation_wage_by_kappa_each_month() {
    // Worker 1 has no employer, reservation wage 100, κ = 10%: 100 -> 90 -> 81.
    let mut manifest = employment_manifest(
        60,
        0,
        &[Worker {
            hours: 8,
            employer: None,
        }],
    );
    let worker = manifest
        .entity_types
        .iter_mut()
        .find(|t| t.name == "worker")
        .unwrap();
    let mut property = worker.properties[0].clone();
    property.name = "reservation_wage".to_string();
    worker.properties.push(property);
    manifest.initial[1]
        .values
        .push(("reservation_wage".to_string(), Value::Integer(100).into()));
    let mut module = uses("reservation_wage");
    module.parameters = vec![
        ("worker".to_string(), Value::String("worker".to_string())),
        ("every".to_string(), Value::String("month".to_string())),
        ("cut_pct".to_string(), Value::Integer(10)),
    ];
    manifest.modules.push(module);

    let mut model = Model::start(manifest, &catalogue()).unwrap();
    assert_eq!(number(model.world(), id(1), "reservation_wage"), 100);
    for expected in [90, 81] {
        for _ in 0..MONTH {
            model.step().unwrap();
        }
        assert_eq!(number(model.world(), id(1), "reservation_wage"), expected);
    }
}
