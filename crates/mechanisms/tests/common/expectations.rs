//! The village of households that run `adaptive_expectations`, shared by its test files.

use econlab_kernel::{EntityId, Period, Property, Value, ValueType};
use econlab_model::{Category, Manifest, Model, ModuleUse};

use super::{bakery, household, set_parameter, village_of};

pub fn whole(name: &str, max: Option<i64>) -> Property {
    Property {
        name: name.to_string(),
        value_type: ValueType::Integer { min: Some(0), max },
        optional: false,
        default: Value::Integer(0).into(),
        unit: None,
        mutable: true,
    }
}

pub fn whole_of(model: &Model, id: EntityId, name: &str) -> i64 {
    let Ok(Value::Integer(n)) = model.world().property(id, name) else {
        panic!("{name}");
    };
    n
}

/// A village of households with these (observed, expected, speed), carry 0, running the module.
pub fn manifest_of(settings: &[(i64, i64, i64)]) -> Manifest {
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

    manifest
}

/// One household observing `observed`, expecting `expected` (hundredths), at this speed, with a
/// 21-tick `month`, `every: month` and `sum` kept in `total`; `at` is set only if given.
pub fn monthly(observed: i64, expected: i64, speed: i64, at: Option<&str>) -> Manifest {
    let mut manifest = manifest_of(&[(observed, expected, speed)]);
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
    let mut parameters = vec![("every", "month"), ("sum", "total")];
    parameters.extend(at.map(|at| ("at", at)));
    for (name, value) in parameters {
        set_parameter(
            &mut manifest,
            "adaptive_expectations",
            name,
            Value::String(value.to_string()),
        );
    }
    manifest
}
