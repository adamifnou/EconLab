//! The module `planned_shopping` beside `employment` and `recipe` (ticket 82): the economist's
//! worked example.

use econlab_kernel::{Property, Value, ValueType};
use econlab_mechanisms::catalogue;
use econlab_model::{Manifest, ManifestError, Model};

mod common;
use common::{number, uses};

fn text(name: &str, value: &str) -> (String, Value) {
    (name.to_string(), Value::String(value.to_string()))
}
use common::planned_shopping::world;
use common::population::id;

#[test]
fn a_household_buys_its_monthly_plan_from_the_firm_that_pays_it_and_nothing_else_moves() {
    let mut model = Model::start(world(true), &catalogue()).unwrap();
    let mut kinds = vec![];
    for _ in 0..21 {
        model.step().unwrap();
        kinds.extend(model.take_events().into_iter().map(|e| e.info.kind));
    }
    let world = model.world();
    // 5 + 63 made - 21 sold.
    assert_eq!(world.stock(id(0), "bread"), Ok(47));
    // 300 - 21 x 10 + 30 wage.
    assert_eq!(number(world, id(1), "money"), 120);
    // 100 + 210 sales - 30 wage, so +180.
    assert_eq!(number(world, id(0), "money"), 280);
    assert_eq!(
        number(world, id(0), "money") + number(world, id(1), "money"),
        400
    );
    assert_eq!(number(world, id(0), "price"), 10);
    assert!(
        !kinds.iter().any(|kind| kind == "hire" || kind == "reprice"),
        "{kinds:?}"
    );
}

/// The error of starting this manifest; the test fails if it starts.
fn refusal(manifest: Manifest) -> ManifestError {
    match Model::start(manifest, &catalogue()) {
        Ok(_) => panic!("the manifest started"),
        Err(error) => error,
    }
}

fn conflicts_between(error: ManifestError, a: &str, b: &str) -> bool {
    matches!(error, ManifestError::Conflict { module, with }
        if (module == a && with == b) || (module == b && with == a))
}

#[test]
fn planned_shopping_refuses_to_install_beside_the_three_markets_it_replaces() {
    // The world itself starts.
    assert!(Model::start(world(true), &catalogue()).is_ok());
    for other in [
        "adjusting_prices",
        "posted_prices",
        "administrative_allocation",
    ] {
        // A stub provides the `household_demand` that these modules require, so that nothing
        // but the conflict can refuse them.
        // `employment` also refuses `adjusting_prices` and `posted_prices`, so it is left out.
        let mut manifest = world(true);
        manifest.modules.retain(|m| m.id != "employment");
        manifest.modules.push(uses("demand_stub"));
        let mut module = uses(other);
        if other == "administrative_allocation" {
            module.version = 2;
        }
        module.parameters = vec![
            text("household", "worker"),
            text("producer", "firm"),
            text("labour", "labour"),
            text("good", "bread"),
        ];
        let extra: &[(&str, i64)] = match other {
            "adjusting_prices" => &[("wage_change", 1), ("price_change", 1)],
            "posted_prices" => &[("wage", 1), ("price", 1)],
            _ => &[],
        };
        module.parameters.extend(
            extra
                .iter()
                .map(|(name, value)| (name.to_string(), Value::Integer(*value))),
        );
        if other != "administrative_allocation" {
            module.parameters.push(text("money", "money"));
        }
        manifest.modules.push(module);
        let mut modules = catalogue();
        modules.push(common::demand_stub(2));
        let error = match Model::start(manifest, &modules) {
            Ok(_) => panic!("{other} installed"),
            Err(error) => error,
        };
        let shown = format!("{error:?}");
        assert!(
            conflicts_between(error, "planned_shopping", other),
            "{other}: {shown}"
        );
    }
}

/// `employment`'s world with `random_need` on its workers, which gain the properties it needs.
fn needy_workers(employment: bool) -> Manifest {
    let mut manifest = world(false);
    if !employment {
        manifest.modules.retain(|m| m.id != "employment");
    }
    let mut module = uses("random_need");
    module.parameters = vec![
        text("household", "worker"),
        text("labour", "labour"),
        text("good", "bread"),
        ("variation".to_string(), Value::Integer(1)),
    ];
    manifest.modules.push(module);
    for name in ["need", "need_today", "wanted", "urgent", "unmet"] {
        manifest.entity_types[1].properties.push(Property {
            name: name.to_string(),
            value_type: ValueType::Integer {
                min: Some(0),
                max: None,
            },
            optional: false,
            default: Value::Integer(0).into(),
            unit: None,
            mutable: true,
        });
    }
    manifest
}

#[test]
fn employment_and_random_need_refuse_each_other() {
    // Without employment the same world starts, so the conflict is the only fault.
    assert!(Model::start(needy_workers(false), &catalogue()).is_ok());
    assert!(
        conflicts_between(refusal(needy_workers(true)), "employment", "random_need"),
        "employment and random_need installed together"
    );
}
