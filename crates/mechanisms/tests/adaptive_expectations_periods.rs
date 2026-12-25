//! `adaptive_expectations` with `every` and `sum`: it updates once a period, from the period's total.

use econlab_kernel::{Period, Value};
use econlab_mechanisms::catalogue;
use econlab_model::Model;

mod common;
use common::expectations::{manifest_of, whole, whole_of};
use common::set_parameter;

#[test]
fn every_month_with_a_sum_the_expectation_updates_on_the_last_tick_from_the_months_total() {
    // Observed 2 each day, speed 100, starting expectation 0, month of 21 ticks, at defaulting to end.
    let mut manifest = manifest_of(&[(2, 0, 100)]);
    manifest.calendar.periods = vec![Period {
        name: "month".to_string(),
        ticks: 21,
    }];
    manifest
        .entity_types
        .iter_mut()
        .find(|entity| entity.name == "household")
        .unwrap()
        .properties
        .push(whole("total", None));
    for (name, value) in [("every", "month"), ("sum", "total")] {
        set_parameter(
            &mut manifest,
            "adaptive_expectations",
            name,
            Value::String(value.to_string()),
        );
    }
    let mut model = Model::start(manifest, &catalogue()).unwrap();
    let id = model.world().entity_ids().next().unwrap();
    for tick in 1..=41 {
        assert_eq!(model.step(), Ok(tick));
        // Ticks 1-20 hold 0; tick 21 sees 21 x 2 = 42, i.e. 4200 hundredths; 22-41 hold it.
        let expected = if tick < 21 { 0 } else { 4_200 };
        assert_eq!(whole_of(&model, id, "expected"), expected, "tick {tick}");
    }
}
