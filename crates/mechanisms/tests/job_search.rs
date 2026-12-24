//! The module `job_search`: unemployed workers sample vacancies and take the best acceptable wage.

use econlab_kernel::{EntityType, Period, Property, Value, ValueType};
use econlab_mechanisms::{catalogue, village};
use econlab_model::{Category, EntityGroup, Manifest, Model};

mod common;
use common::population::id;
use common::{number, uses};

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
fn world(omega: i64, firms: &[(i64, i64)], sample: i64, searching: bool) -> Manifest {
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
    manifest.absent = common::ALL_CATEGORIES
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

/// Reservation wage 100. Firm 1 pays 90 (below it), firm 2 pays 150, firm 3 pays 200 but has no
/// vacancy, firm 4 pays 120 with two vacancies.
const FIRMS: [(i64, i64); 4] = [(90, 1), (150, 1), (200, 0), (120, 2)];

#[test]
fn an_unemployed_worker_takes_the_highest_wage_it_accepts_among_firms_with_vacancies() {
    for seed in 0..8 {
        let mut manifest = world(100, &FIRMS, 10, true);
        manifest.seed = seed;
        let mut model = Model::start(manifest, &catalogue()).unwrap();
        model.step().unwrap();
        let world = model.world();
        assert_eq!(
            world.property(id(0), "employer"),
            Ok(Value::Reference(id(2))),
            "seed {seed}"
        );
        let vacancies: Vec<i64> = (1..=4)
            .map(|firm| number(world, id(firm), "vacancies"))
            .collect();
        assert_eq!(vacancies, [1, 0, 0, 2], "seed {seed}");
    }
}
