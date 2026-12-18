//! `adaptive_expectations`: each agent's expectation moves a share of the way to what it observed.

use econlab_kernel::{Property, Value, ValueType};
use econlab_mechanisms::catalogue;
use econlab_model::{Category, Model, ModuleUse};

mod common;
use common::{bakery, household, set_parameter, village_of};

fn whole(name: &str, max: Option<i64>) -> Property {
    Property {
        name: name.to_string(),
        value_type: ValueType::Integer { min: Some(0), max },
        optional: false,
        default: Value::Integer(0).into(),
        unit: None,
        mutable: true,
    }
}

/// One household with this observed value, starting expectation (hundredths) and speed, carry 0:
/// its `expected` after each of `days` days.
fn expected_history(observed: i64, expected: i64, speed: i64, days: usize) -> Vec<i64> {
    histories(&[(observed, expected, speed)], days).remove(0)
}

/// Households with these (observed, expected, speed) together: each one's `expected` after each
/// of `days` days.
fn histories(settings: &[(i64, i64, i64)], days: usize) -> Vec<Vec<i64>> {
    let mut groups: Vec<_> = settings
        .iter()
        .map(|(observed, expected, speed)| {
            let mut agent = household(3, 0, 0);
            for (name, value) in [
                ("observed", *observed),
                ("expected", *expected),
                ("carry", 0),
                ("speed", *speed),
            ] {
                agent
                    .values
                    .push((name.to_string(), Value::Integer(value).into()));
            }
            agent
        })
        .collect();
    groups.push(bakery(0));
    let mut manifest = village_of(groups);
    let household_type = manifest
        .entity_types
        .iter_mut()
        .find(|entity| entity.name == "household")
        .unwrap();
    household_type.properties.extend([
        whole("observed", None),
        whole("expected", None),
        whole("carry", None),
        whole("speed", Some(100)),
    ]);
    manifest
        .absent
        .retain(|category| *category != Category::Information);
    manifest.modules.push(ModuleUse {
        id: "adaptive_expectations".to_string(),
        version: 1,
        parameters: vec![],
    });
    for name in ["agent", "observed", "expected", "carry", "speed"] {
        let value = if name == "agent" { "household" } else { name };
        set_parameter(
            &mut manifest,
            "adaptive_expectations",
            name,
            Value::String(value.to_string()),
        );
    }

    let mut model = Model::start(manifest, &catalogue()).unwrap();
    let ids: Vec<_> = model.world().entity_ids().take(settings.len()).collect();
    let mut history = vec![vec![]; ids.len()];
    for _ in 0..days {
        let (_, failure) = model.step_days(1);
        assert_eq!(failure, None);
        for (id, column) in ids.iter().zip(&mut history) {
            let Ok(Value::Integer(expected)) = model.world().property(*id, "expected") else {
                panic!("expected");
            };
            column.push(expected);
        }
    }
    history
}

#[test]
fn a_step_in_what_is_observed_pulls_the_expectation_up_by_the_speed_share_each_day() {
    // Observing 200, expecting 100.00 (10000 hundredths), speed 25%.
    for (at, expected) in expected_history(200, 10_000, 25, 20)
        .into_iter()
        .enumerate()
    {
        let day = at as i32 + 1;
        let reference = 100.0 * (200.0 - 100.0 * 0.75_f64.powi(day));
        assert!(
            (expected as f64 - reference).abs() <= 1.0,
            "day {day}: {expected} vs {reference}"
        );
        match day {
            1 => assert_eq!(expected, 12_500),
            2 => assert_eq!(expected, 14_375),
            _ => {}
        }
    }
}

#[test]
fn with_constant_input_the_expectation_reaches_it_exactly_from_either_side_and_stays() {
    // Observed 10 is 1000 hundredths.
    for (speed, start, days) in [(50, 900, 30), (50, 1100, 30), (1, 999, 200), (1, 1001, 200)] {
        let history = expected_history(10, start, speed, days);
        let first = history.iter().position(|e| *e == 1000);
        let first = first.unwrap_or_else(|| panic!("speed {speed} from {start}: {history:?}"));
        assert!(
            history[first..].iter().all(|e| *e == 1000),
            "speed {speed} from {start}: left 1000 after day {}",
            first + 1
        );
    }
}

#[test]
fn each_household_follows_only_its_own_observed_expected_and_speed() {
    let (a, b) = ((200, 10_000, 25), (50, 9_000, 80));
    let together = histories(&[a, b], 20);
    assert_eq!(together[0], expected_history(a.0, a.1, a.2, 20));
    assert_eq!(together[1], expected_history(b.0, b.1, b.2, 20));
}
