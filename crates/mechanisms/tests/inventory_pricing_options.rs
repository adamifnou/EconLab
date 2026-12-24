//! The options on `inventory_pricing`: an employment target, a firing lag and a price-adoption chance.

use econlab_kernel::Value;
use econlab_mechanisms::catalogue;
use econlab_model::{Manifest, Model};

mod common;
use common::employment::MONTH;
use common::number;
use common::population::id;
use common::pricing::{Firm, world_with_workers};
use common::{daily, module, uses};

/// Firm 0 (i = 24, below the band) has two workers and a `target` property that starts at 0.
fn target_world() -> Manifest {
    let firms = [Firm {
        inventory: 24,
        price: 115,
    }];
    let mut manifest = world_with_workers(&firms, &[0, 0]);
    let kind = manifest
        .entity_types
        .iter_mut()
        .find(|t| t.name == "firm")
        .unwrap();
    let mut property = kind.properties[0].clone();
    property.name = "target".to_string();
    kind.properties.push(property);
    manifest.initial[0]
        .values
        .push(("target".to_string(), Value::Integer(0).into()));
    common::set_parameter(
        &mut manifest,
        "inventory_pricing",
        "target",
        Value::String("target".to_string()),
    );
    manifest
}

#[test]
fn with_a_target_the_first_period_start_sets_it_to_the_workers_and_a_hire_decision_raises_it_by_one()
{
    let mut model = Model::start(target_world(), &catalogue()).unwrap();
    assert_eq!(model.step_days(1).1, None);
    assert_eq!(number(model.world(), id(0), "target"), 3, "L* = l_f + 1");
    assert_eq!(number(model.world(), id(0), "vacancies"), 1);
}

#[test]
fn an_unfilled_vacancy_carries_over_to_the_next_period_inside_the_band() {
    // After tick 1 the firm's demand falls to 24, so at i = 24 it is inside the band from period 2.
    let mut manifest = target_world();
    manifest.modules.push(uses("shrink"));
    let shrink = module("shrink", vec![], vec![], vec![], |setup| {
        setup.add_process(daily("shrink", "settlement", |tick| {
            if tick.number() == 1 {
                let firm = tick.entity_ids().next().unwrap();
                let mut tx = tick.begin("shrink", None, &[], &[])?;
                tx.set_property(firm, "demand", Value::Integer(24))?;
                tx.commit()?;
            }
            Ok(())
        }));
        Ok(())
    });
    let mut modules = catalogue();
    modules.push(shrink);
    let mut model = Model::start(manifest, &modules).unwrap();
    assert_eq!(model.step_days(1).1, None);
    assert_eq!(number(model.world(), id(0), "vacancies"), 1, "period 1");
    // Period 2 starts on tick MONTH + 1.
    assert_eq!(model.step_days(MONTH as u32).1, None);
    assert_eq!(number(model.world(), id(0), "vacancies"), 1, "period 2");
    assert_eq!(number(model.world(), id(0), "target"), 3, "L* unchanged");
}

/// A firm inside its band (i = 50) with workers 1 and 2 and `target` 0; worker 1 quits on tick 5.
fn quit_world_and_modules() -> (Manifest, Vec<econlab_model::Module>) {
    let mut manifest = target_world();
    manifest.initial.truncate(1);
    manifest.initial = world_with_workers(
        &[Firm {
            inventory: 50,
            price: 115,
        }],
        &[0, 0],
    )
    .initial;
    manifest.initial[0]
        .values
        .push(("target".to_string(), Value::Integer(0).into()));
    manifest.modules.push(uses("quit"));
    let quit = module("quit", vec![], vec![], vec![], |setup| {
        setup.add_process(daily("quit", "settlement", |tick| {
            if tick.number() == 5 {
                let mut tx = tick.begin("quit", None, &[], &[])?;
                tx.set_property(id(1), "employer", Value::Null)?;
                tx.commit()?;
            }
            Ok(())
        }));
        Ok(())
    });
    let mut modules = catalogue();
    modules.push(quit);
    (manifest, modules)
}

#[test]
fn a_quit_raises_vacancies_by_one_at_the_next_period_start_and_leaves_the_target() {
    let (manifest, modules) = quit_world_and_modules();
    let mut model = Model::start(manifest, &modules).unwrap();
    assert_eq!(model.step_days(MONTH as u32).1, None);
    assert_eq!(number(model.world(), id(0), "vacancies"), 0, "period 1");
    assert_eq!(number(model.world(), id(0), "target"), 2, "L* = l_f at start");
    assert_eq!(model.step_days(1).1, None);
    assert_eq!(number(model.world(), id(0), "vacancies"), 1, "period 2");
    assert_eq!(number(model.world(), id(0), "target"), 2, "L* unchanged");
}

#[test]
fn a_quits_vacancy_is_counted_before_vacancy_wage_reads_it() {
    let (mut manifest, modules) = quit_world_and_modules();
    let kind = manifest
        .entity_types
        .iter_mut()
        .find(|t| t.name == "firm")
        .unwrap();
    let mut property = kind.properties[0].clone();
    property.name = "full_periods".to_string();
    kind.properties.push(property);
    manifest.initial[0]
        .values
        .push(("full_periods".to_string(), Value::Integer(0).into()));
    let mut wage = uses("vacancy_wage");
    wage.parameters = vec![
        common::wages::text("firm", "firm"),
        common::wages::text("every", "month"),
        common::wages::text("at", "start"),
        common::wages::whole("delta_ppm", 1_000_000),
        common::wages::whole("gamma", 100),
    ];
    let pricing = manifest
        .modules
        .iter()
        .position(|module| module.id == "inventory_pricing")
        .unwrap();
    manifest.modules.insert(pricing, wage);
    let mut model = Model::start(manifest, &modules).unwrap();
    assert_eq!(model.step_days(MONTH as u32).1, None);
    let before = number(model.world(), id(0), "wage");
    assert_eq!(model.step_days(1).1, None);
    assert!(
        number(model.world(), id(0), "wage") > before,
        "the quit's vacancy did not raise the wage"
    );
}
