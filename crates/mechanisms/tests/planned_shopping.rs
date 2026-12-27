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

/// Sets seller B's (entity 3) price to 5 on the first tick, in phase `planning`.
fn install_pricer(setup: &mut econlab_model::Setup<'_>) -> common::Installed {
    setup.add_process(common::daily("pricer", "planning", |tick| {
        if tick.number() == 1 {
            let mut tx = tick.begin("pricer", None, &[], &[])?;
            tx.set_property(id(3), "price", Value::Integer(5))?;
            common::finish(tx)?;
        }
        Ok(())
    }));
    Ok(())
}

/// `world(true)`: household 1 is linked (link 2) to firm 0, price 10; firm 3 asks 20, so a
/// price search does not move the link, until the `pricer` module (listed before
/// `planned_shopping`, in `planning`) cuts it to 5 on the first tick. The search is monthly and
/// finds the one unknown seller at once, moving if the new price is at most the old. With
/// `observer`, `snapshot` (listed last, in `planning`) copies the link's seller to `seen`.
fn searching(observer: bool) -> (Manifest, Vec<econlab_model::Module>) {
    let mut manifest = world(true);
    let mut seller = manifest.initial[0].clone();
    seller.stocks.clear();
    for (name, value) in &mut seller.values {
        if name == "price" {
            *value = Value::Integer(20).into();
        }
    }
    manifest.initial.push(seller);
    let mut seen = manifest.entity_types[2].properties[1].clone();
    seen.name = "seen".to_string();
    manifest.entity_types[2].properties.push(seen);
    let at = manifest
        .modules
        .iter()
        .position(|m| m.id == "planned_shopping")
        .unwrap();
    manifest.modules.insert(at, uses("pricer"));
    let shopping = &mut manifest.modules[at + 1];
    shopping.parameters.extend([
        text("search_period", "month"),
        ("price_search_ppm".to_string(), Value::Integer(1_000_000)),
        ("switch_percent".to_string(), Value::Integer(0)),
    ]);
    if observer {
        let mut snapshot = uses("snapshot");
        snapshot.parameters = vec![
            text("type", "link"),
            text("from", "seller"),
            text("to", "seen"),
            text("every", "month"),
            text("at", "start"),
        ];
        manifest.modules.push(snapshot);
    }
    let mut modules = catalogue();
    modules.push(common::module(
        "pricer",
        vec![],
        vec![],
        vec![],
        install_pricer,
    ));
    (manifest, modules)
}

fn seller(model: &Model, property: &str) -> Value {
    model.world().property(id(2), property).unwrap()
}

#[test]
fn a_search_on_the_months_first_tick_sees_prices_set_earlier_in_that_ticks_planning() {
    let (manifest, modules) = searching(false);
    let mut model = Model::start(manifest, &modules).unwrap();
    assert_eq!(model.step_days(1).1, None);
    // Seller 3's price 20 is not below 10, so only its cut to 5 can move the link.
    assert_eq!(seller(&model, "seller"), Value::Reference(id(3)));
}

#[test]
fn the_search_runs_in_planning_so_a_later_planning_module_sees_its_result_the_same_tick() {
    let (manifest, modules) = searching(true);
    let mut model = Model::start(manifest, &modules).unwrap();
    assert_eq!(model.step_days(1).1, None);
    assert_eq!(seller(&model, "seller"), Value::Reference(id(3)));
    assert_eq!(seller(&model, "seen"), Value::Reference(id(3)));
}
