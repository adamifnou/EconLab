//! A world for the `employment` tests: one firm (entity 0) and workers (entities 1, 2, ...),
//! run by `employment` alone over a 21-day `month`.

use econlab_kernel::{EntityType, Period, Property, Value, ValueType};
use econlab_mechanisms::village;
use econlab_model::{Category, EntityGroup, Manifest, ModuleUse};

use super::population::id;
use super::{ALL_CATEGORIES, uses};

pub const MONTH: u64 = 21;

/// One worker: the hours of labour it has each day, and the number of its employer (if any).
pub struct Worker {
    pub hours: i64,
    pub employer: Option<u64>,
}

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

/// The firm, with this wage and money, and then these workers.
pub fn employment_manifest(wage: i64, money: i64, workers: &[Worker]) -> Manifest {
    let text = |name: &str, value: &str| (name.to_string(), Value::String(value.to_string()));
    let held = |name: &str, value: i64| (name.to_string(), Value::Integer(value).into());
    let mut module: ModuleUse = uses("employment");
    module.parameters = vec![
        text("worker", "worker"),
        text("firm", "firm"),
        text("labour", "labour"),
        text("money", "money"),
        text("every", "month"),
    ];
    let mut manifest = village();
    let mut fixed = uses("fixed_money");
    fixed.parameters = vec![text("property", "money")];
    manifest.modules = vec![fixed, module];
    manifest.absent = ALL_CATEGORIES
        .into_iter()
        .filter(|category| !matches!(category, Category::Behavior | Category::Finance))
        .collect();
    manifest.calendar.periods = vec![Period {
        name: "month".to_string(),
        ticks: MONTH,
    }];
    manifest.entity_types = vec![
        EntityType {
            name: "firm".to_string(),
            version: 1,
            properties: ["money", "wage", "employees", "vacancies", "usual_wage"]
                .map(whole)
                .to_vec(),
        },
        EntityType {
            name: "worker".to_string(),
            version: 1,
            properties: vec![
                whole("money"),
                whole("hours"),
                whole("worked"),
                whole("income"),
                Property {
                    name: "employer".to_string(),
                    value_type: ValueType::Reference,
                    optional: true,
                    default: Value::Null.into(),
                    unit: None,
                    mutable: true,
                },
                Property {
                    name: "jobless".to_string(),
                    value_type: ValueType::Boolean,
                    optional: false,
                    default: Value::Boolean(false).into(),
                    unit: None,
                    mutable: true,
                },
            ],
        },
    ];
    manifest.initial = vec![EntityGroup {
        entity_type: "firm".to_string(),
        count: 1,
        values: vec![
            held("money", money),
            held("wage", wage),
            held("usual_wage", wage),
        ],
        stocks: vec![],
    }];
    for worker in workers {
        let mut values = vec![held("hours", worker.hours)];
        if let Some(employer) = worker.employer {
            values.push((
                "employer".to_string(),
                Value::Reference(id(employer)).into(),
            ));
        }
        manifest.initial.push(EntityGroup {
            entity_type: "worker".to_string(),
            count: 1,
            values,
            stocks: vec![],
        });
    }
    manifest
}
