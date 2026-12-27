//! The world of the `planned_shopping` tests: a household paid by a firm that sells it goods.

use econlab_kernel::{EntityType, Property, Value, ValueType};
use econlab_model::{Category, EntityGroup, Manifest};

use super::employment::{Worker, employment_manifest};
use super::population::id;
use super::uses;

fn text(name: &str, value: &str) -> (String, Value) {
    (name.to_string(), Value::String(value.to_string()))
}

fn reference(name: &str) -> Property {
    Property {
        name: name.to_string(),
        value_type: ValueType::Reference,
        optional: true,
        default: Value::Null.into(),
        unit: None,
        mutable: true,
    }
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

/// Firm 0 (money 100, wage 30, price 10, 5 goods) and household 1 (money 300, plan 21 goods a
/// 21-day month, 3 hours of labour a day, employed at the firm), linked by link 2. The firm's
/// recipe makes 1 good from 1 hour. `shopping` adds `planned_shopping`.
pub fn world(shopping: bool) -> Manifest {
    let mut manifest = employment_manifest(
        30,
        100,
        &[Worker {
            hours: 3,
            employer: Some(0),
        }],
    );
    manifest.absent = super::ALL_CATEGORIES
        .into_iter()
        .filter(|category| {
            !matches!(
                category,
                Category::Behavior | Category::Finance | Category::Production
            ) && !(shopping && *category == Category::Allocation)
        })
        .collect();
    manifest.entity_types[0].properties.push(Property {
        value_type: ValueType::Integer {
            min: Some(1),
            max: None,
        },
        default: Value::Integer(1).into(),
        ..whole("price")
    });
    manifest.entity_types[1].properties.push(whole("plan"));
    manifest.entity_types.push(EntityType {
        name: "link".to_string(),
        version: 1,
        properties: vec![reference("buyer"), reference("seller")],
    });
    manifest.initial[0]
        .values
        .push(("price".to_string(), Value::Integer(10).into()));
    manifest.initial[0].stocks = vec![("bread".to_string(), 5)];
    manifest.initial[1].values.extend([
        ("money".to_string(), Value::Integer(300).into()),
        ("plan".to_string(), Value::Integer(21).into()),
    ]);
    manifest.initial.push(EntityGroup {
        entity_type: "link".to_string(),
        count: 1,
        values: vec![
            ("buyer".to_string(), Value::Reference(id(1)).into()),
            ("seller".to_string(), Value::Reference(id(0)).into()),
        ],
        stocks: vec![],
    });
    let mut recipe = uses("recipe");
    recipe.parameters = vec![
        text("producer", "firm"),
        text("labour", "labour"),
        text("good", "bread"),
        ("labour_per_batch".to_string(), Value::Integer(1)),
        ("good_per_batch".to_string(), Value::Integer(1)),
    ];
    manifest.modules.push(recipe);
    if shopping {
        let mut module = uses("planned_shopping");
        module.parameters = vec![
            text("household", "worker"),
            text("producer", "firm"),
            text("good", "bread"),
            text("money", "money"),
            text("link", "link"),
            text("plan", "plan"),
            text("plan_period", "month"),
            ("plan_scale".to_string(), Value::Integer(1)),
            ("visits".to_string(), Value::Integer(1)),
            ("known".to_string(), Value::Integer(1)),
            ("stop_percent".to_string(), Value::Integer(100)),
        ];
        manifest.modules.push(module);
    }
    manifest
}
