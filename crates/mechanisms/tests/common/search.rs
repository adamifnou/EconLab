//! A world for the `job_search` tests: worker 0 and firms 1, 2, ..., run over a 21-day `month`.

use econlab_kernel::{EntityType, Period, Property, Value, ValueType};
use econlab_mechanisms::village;
use econlab_model::{Category, EntityGroup, Manifest};

use super::uses;

const MONTH: u64 = 21;

fn whole(name: &str) -> Property {
    Property {
        name: name.to_string(),
        value_type: ValueType::Integer {
            min: Some(0),
            max: None,
        },
        optional: false,
        default: Value::Integer(0).into(),
        unit: None,
        mutable: true,
    }
}

/// Worker 0 (no employer, reservation wage `omega`), then firms 1, 2, ... given as (wage,
/// vacancies); `job_search` is listed only if `searching`, with `sample` firms drawn.
pub fn world(omega: i64, firms: &[(i64, i64)], sample: i64, searching: bool) -> Manifest {
    let mut manifest = village();
    manifest.modules = vec![];
    if searching {
        let mut module = uses("job_search");
        module.parameters = [
            ("worker", "worker"),
            ("firm", "firm"),
            ("every", "month"),
            ("at", "start"),
        ]
        .map(|(name, value)| (name.to_string(), Value::String(value.to_string())))
        .to_vec();
        module
            .parameters
            .push(("sample".to_string(), Value::Integer(sample)));
        manifest.modules.push(module);
    }
    manifest.absent = super::ALL_CATEGORIES
        .into_iter()
        .filter(|category| *category != Category::Behavior)
        .collect();
    manifest.calendar.periods = vec![Period {
        name: "month".to_string(),
        ticks: MONTH,
    }];
    manifest.entity_types = vec![
        EntityType {
            name: "firm".to_string(),
            version: 1,
            properties: vec![whole("wage"), whole("vacancies")],
        },
        EntityType {
            name: "worker".to_string(),
            version: 1,
            properties: vec![
                whole("reservation_wage"),
                Property {
                    name: "employer".to_string(),
                    value_type: ValueType::Reference,
                    optional: true,
                    default: Value::Null.into(),
                    unit: None,
                    mutable: true,
                },
            ],
        },
    ];
    manifest.initial = vec![EntityGroup {
        entity_type: "worker".to_string(),
        count: 1,
        values: vec![("reservation_wage".to_string(), Value::Integer(omega).into())],
        stocks: vec![],
    }];
    for (wage, vacancies) in firms {
        manifest.initial.push(EntityGroup {
            entity_type: "firm".to_string(),
            count: 1,
            values: vec![
                ("wage".to_string(), Value::Integer(*wage).into()),
                ("vacancies".to_string(), Value::Integer(*vacancies).into()),
            ],
            stocks: vec![],
        });
    }
    manifest.resources = vec![];
    manifest
}

/// Worker 0 and firm 1 (wage 50, price 5, price_start 0) with `snapshot` copying each firm's
/// `price` into `price_start` on every month's first tick; no category is used.
pub fn snapshot_world() -> Manifest {
    let mut manifest = world(0, &[(50, 1)], 1, false);
    let whole_price = |name: &str| Property {
        name: name.to_string(),
        value_type: ValueType::Integer {
            min: None,
            max: None,
        },
        ..whole(name)
    };
    manifest.entity_types[0]
        .properties
        .extend([whole_price("price"), whole_price("price_start")]);
    manifest.initial[1]
        .values
        .push(("price".to_string(), Value::Integer(5).into()));
    let mut snapshot = uses("snapshot");
    snapshot.parameters = [
        ("type", "firm"),
        ("from", "price"),
        ("to", "price_start"),
        ("every", "month"),
        ("at", "start"),
    ]
    .map(|(name, value)| (name.to_string(), Value::String(value.to_string())))
    .to_vec();
    manifest.modules = vec![snapshot];
    manifest.absent = super::ALL_CATEGORIES.to_vec();
    manifest
}
