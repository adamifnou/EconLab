//! A village for the monthly seller search tests.

use econlab_kernel::{EntityType, Property, Value, ValueType};
use econlab_model::{EntityGroup, Manifest};

use super::{adjusting_manifest, set_parameter};

fn text(value: &str) -> Value {
    Value::String(value.to_string())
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

/// `households` households (each 1,000 money, plan 1 a day) and four bakeries (price 5, the
/// given stocks), a 21-tick `month` as `search_period`, `shortfall_sum` kept in the link's
/// `total`, and quantity search at `ppm`. Each household knows the first two bakeries (ids
/// `households` and `households` + 1); the last two are unknown. Nobody switches on price.
pub fn monthly_search(households: usize, stocks: [i64; 4], ppm: i64, seed: u64) -> Manifest {
    let buyers = vec![(0, 1000, 0, 1); households];
    let bakeries: Vec<_> = stocks.iter().map(|bread| (0, *bread, 5)).collect();
    let mut manifest = adjusting_manifest((0, 0), seed, &buyers, &bakeries);
    manifest.calendar.periods = vec![econlab_kernel::Period {
        name: "month".to_string(),
        ticks: 21,
    }];
    let reference = |name: &str| Property {
        name: name.to_string(),
        value_type: ValueType::Reference,
        optional: true,
        default: Value::Null.into(),
        unit: None,
        mutable: true,
    };
    manifest.entity_types.push(EntityType {
        name: "link".to_string(),
        version: 1,
        properties: vec![
            reference("buyer"),
            reference("seller"),
            whole("short"),
            whole("total"),
        ],
    });
    manifest
        .entity_types
        .iter_mut()
        .find(|entity| entity.name == "household")
        .unwrap()
        .properties
        .push(whole("plan"));
    for household in &mut manifest.initial[..households] {
        household
            .values
            .push(("plan".to_string(), Value::Integer(1).into()));
    }
    for buyer in 0..households {
        for seller in [households, households + 1] {
            manifest.initial.push(EntityGroup {
                entity_type: "link".to_string(),
                count: 1,
                values: vec![
                    (
                        "buyer".to_string(),
                        Value::Reference(super::population::id(buyer as u64)).into(),
                    ),
                    (
                        "seller".to_string(),
                        Value::Reference(super::population::id(seller as u64)).into(),
                    ),
                ],
                stocks: vec![],
            });
        }
    }
    let used = "adjusting_prices";
    for (name, value) in [
        ("link", text("link")),
        ("known", Value::Integer(2)),
        ("switch_ppm", Value::Integer(1_000_000)),
        ("visits", Value::Integer(1)),
        ("plan", text("plan")),
        ("plan_period", text("day")),
        ("shortfall", text("short")),
        ("shortfall_sum", text("total")),
        ("search_period", text("month")),
        ("quantity_search_ppm", Value::Integer(ppm)),
    ] {
        set_parameter(&mut manifest, used, name, value);
    }
    manifest
}
