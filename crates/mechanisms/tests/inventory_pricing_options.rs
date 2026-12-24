//! The options on `inventory_pricing`: an employment target, a firing lag and a price-adoption chance.

use econlab_kernel::Value;
use econlab_mechanisms::catalogue;
use econlab_model::{Manifest, Model};

mod common;
use common::employment::MONTH;
use common::number;
use common::population::id;
use common::pricing::{Firm, WAGE, world_with_workers};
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

/// Lists `vacancy_wage` (δ = 100%) before `inventory_pricing`, with the firm's `full_periods`.
fn add_vacancy_wage(manifest: &mut Manifest) {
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
}

/// A firm with i = `inventory` (50 is inside its band) with workers 1 and 2 and `target` 0; worker 1
/// quits on tick 5.
fn quit_world_and_modules(inventory: i64) -> (Manifest, Vec<econlab_model::Module>) {
    let mut manifest = target_world();
    manifest.initial.truncate(1);
    manifest.initial = world_with_workers(
        &[Firm {
            inventory,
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
    let (manifest, modules) = quit_world_and_modules(50);
    let mut model = Model::start(manifest, &modules).unwrap();
    assert_eq!(model.step_days(MONTH as u32).1, None);
    assert_eq!(number(model.world(), id(0), "vacancies"), 0, "period 1");
    assert_eq!(
        number(model.world(), id(0), "target"),
        2,
        "L* = l_f at start"
    );
    assert_eq!(model.step_days(1).1, None);
    assert_eq!(number(model.world(), id(0), "vacancies"), 1, "period 2");
    assert_eq!(number(model.world(), id(0), "target"), 2, "L* unchanged");
}

#[test]
fn a_quits_vacancy_is_counted_before_vacancy_wage_reads_it() {
    let (mut manifest, modules) = quit_world_and_modules(50);
    add_vacancy_wage(&mut manifest);
    let mut model = Model::start(manifest, &modules).unwrap();
    assert_eq!(model.step_days(MONTH as u32).1, None);
    let before = number(model.world(), id(0), "wage");
    assert_eq!(model.step_days(1).1, None);
    assert!(
        number(model.world(), id(0), "wage") > before,
        "the quit's vacancy did not raise the wage"
    );
}

/// Firm 0 (i = `inventory`, demand 100, rich) has workers 1 and 2, `employment`, `target` and `marked`.
fn fire_world(inventory: i64) -> Manifest {
    let firms = [Firm {
        inventory,
        price: 102,
    }];
    let mut manifest = world_with_workers(&firms, &[0, 0]);
    let worker_employer = manifest
        .entity_types
        .iter()
        .find(|t| t.name == "worker")
        .unwrap()
        .properties
        .iter()
        .find(|p| p.name == "employer")
        .unwrap()
        .clone();
    let kind = manifest
        .entity_types
        .iter_mut()
        .find(|t| t.name == "firm")
        .unwrap();
    for name in ["target", "marked"] {
        let mut property = if name == "marked" {
            worker_employer.clone()
        } else {
            kind.properties[0].clone()
        };
        property.name = name.to_string();
        kind.properties.push(property);
    }
    let firm = &mut manifest.initial[0].values;
    firm.retain(|(name, _)| name != "money");
    firm.push(("money".to_string(), Value::Integer(100_000_000).into()));
    firm.push(("target".to_string(), Value::Integer(0).into()));
    for (name, value) in [("target", "target"), ("marked", "marked")] {
        common::set_parameter(
            &mut manifest,
            "inventory_pricing",
            name,
            Value::String(value.to_string()),
        );
    }
    let mut employment = uses("employment");
    employment.parameters = ["worker", "firm", "labour", "money"]
        .map(|name| common::wages::text(name, if name == "money" { "money" } else { name }))
        .into_iter()
        .chain([common::wages::text("every", "month")])
        .collect();
    let pricing = manifest
        .modules
        .iter()
        .position(|module| module.id == "inventory_pricing")
        .unwrap();
    manifest.modules.insert(pricing, employment);
    manifest
}

#[test]
fn a_fire_decision_marks_a_worker_who_is_paid_this_period_and_is_unlinked_at_the_next_start() {
    // Firm 0 (i = 101) is above the band. After tick 1 its demand rises to 101, so it is inside the
    // band in period 2 and decides nothing more.
    let mut manifest = fire_world(101);
    manifest.modules.push(uses("shrink"));
    let shrink = module("shrink", vec![], vec![], vec![], |setup| {
        setup.add_process(daily("shrink", "settlement", |tick| {
            if tick.number() == 1 {
                let mut tx = tick.begin("shrink", None, &[], &[])?;
                tx.set_property(id(0), "demand", Value::Integer(101))?;
                tx.commit()?;
            }
            Ok(())
        }));
        Ok(())
    });
    let mut modules = catalogue();
    modules.push(shrink);
    let mut model = Model::start(manifest, &modules).unwrap();
    let read = |model: &Model, entity, name: &str| model.world().property(entity, name).unwrap();

    assert_eq!(model.step_days(1).1, None);
    let Value::Reference(marked) = read(&model, id(0), "marked") else {
        panic!("no worker marked after tick 1");
    };
    assert!([id(1), id(2)].contains(&marked), "{marked:?}");
    let other = if marked == id(1) { id(2) } else { id(1) };
    assert_eq!(read(&model, marked, "employer"), Value::Reference(id(0)));

    assert_eq!(model.step_days(MONTH as u32 - 1).1, None);
    for worker in [marked, other] {
        assert_eq!(
            number(model.world(), worker, "money"),
            WAGE,
            "paid at period 1's end"
        );
    }

    assert_eq!(model.step_days(1).1, None);
    assert_eq!(read(&model, marked, "employer"), Value::Null, "unlinked");
    assert_eq!(read(&model, other, "employer"), Value::Reference(id(0)));
    assert_eq!(read(&model, id(0), "marked"), Value::Null);
    assert_eq!(number(model.world(), id(0), "target"), 1, "L* fell by 1");
}

#[test]
fn a_marked_worker_who_quits_before_the_cut_costs_a_target_step_and_opens_no_vacancy() {
    // Firm 0 is above the band in period 1 (demand 101 from tick 2 keeps it quiet in period 2).
    // Whoever is marked quits on tick 5.
    let mut manifest = fire_world(101);
    manifest.modules.push(uses("quitter"));
    let quitter = module("quitter", vec![], vec![], vec![], |setup| {
        setup.add_process(daily("quitter", "settlement", |tick| {
            let marked = tick.property(id(0), "marked").unwrap();
            match (tick.number(), marked) {
                (1, _) => {
                    let mut tx = tick.begin("shrink", None, &[], &[])?;
                    tx.set_property(id(0), "demand", Value::Integer(101))?;
                    tx.commit()?;
                }
                (5, Value::Reference(worker)) => {
                    let mut tx = tick.begin("quit", None, &[], &[])?;
                    tx.set_property(worker, "employer", Value::Null)?;
                    tx.commit()?;
                }
                _ => {}
            }
            Ok(())
        }));
        Ok(())
    });
    let mut modules = catalogue();
    modules.push(quitter);
    let mut model = Model::start(manifest, &modules).unwrap();
    assert_eq!(model.step_days(1).1, None);
    let Value::Reference(marked) = model.world().property(id(0), "marked").unwrap() else {
        panic!("no worker marked after tick 1");
    };
    let other = if marked == id(1) { id(2) } else { id(1) };
    assert_eq!(model.step_days(4).1, None);
    assert_eq!(
        model.world().property(marked, "employer").unwrap(),
        Value::Null
    );
    assert_eq!(
        number(model.world(), id(0), "target"),
        2,
        "L* unchanged by the quit until the next start"
    );
    assert_eq!(model.step_days(MONTH as u32 - 4).1, None);
    let read = |entity, name: &str| model.world().property(entity, name).unwrap();
    assert_eq!(number(model.world(), id(0), "target"), 1, "L* fell by 1");
    assert_eq!(number(model.world(), id(0), "vacancies"), 0);
    assert_eq!(read(other, "employer"), Value::Reference(id(0)));
    assert_eq!(read(id(0), "marked"), Value::Null);
}

#[test]
fn a_firm_makes_at_most_one_decision_a_period_never_a_hire_and_a_fire_together() {
    // Demand cycles by period over i = 50 (inside the band): 300 puts the firm below it, 20 above it.
    let mut manifest = fire_world(50);
    manifest.modules.push(uses("swing"));
    let mut modules = catalogue();
    modules.push(swing_module());
    let mut model = Model::start(manifest, &modules).unwrap();
    let state = |model: &Model| {
        let target = number(model.world(), id(0), "target");
        let marked = model.world().property(id(0), "marked").unwrap() != Value::Null;
        (target, marked)
    };
    // The first period's start sees demand 100 and i = 50: inside the band, no decision.
    let (mut last_target, _) = {
        model.step_days(1);
        state(&model)
    };
    let mut rises = 0;
    let mut marks = 0;
    for period in 1..6 {
        model.step_days(MONTH as u32 - 1);
        model.step_days(1);
        let (target, marked) = state(&model);
        let rise = target - last_target;
        assert!(rise <= 1, "period {}: L* rose by {rise}", period + 1);
        assert!(
            !(rise == 1 && marked),
            "period {}: a hire and a fire",
            period + 1
        );
        rises += i64::from(rise == 1);
        marks += i64::from(marked);
        last_target = target;
    }
    assert!(rises > 0 && marks > 0, "both bands were never crossed");
}

#[test]
fn with_one_vacancy_a_second_hire_decision_while_one_is_open_adds_none() {
    // Firm 0 (i = 24, below the band every period) has two workers and hires nobody.
    let mut manifest = target_world();
    common::set_parameter(
        &mut manifest,
        "inventory_pricing",
        "one_vacancy",
        Value::Boolean(true),
    );
    let mut model = Model::start(manifest, &catalogue()).unwrap();
    assert_eq!(model.step_days(1).1, None);
    assert_eq!(number(model.world(), id(0), "target"), 3, "period 1");
    assert_eq!(number(model.world(), id(0), "vacancies"), 1, "period 1");
    assert_eq!(model.step_days(MONTH as u32).1, None);
    assert_eq!(number(model.world(), id(0), "target"), 3, "period 2");
    assert_eq!(number(model.world(), id(0), "vacancies"), 1, "period 2");
}

/// How many of 1,000 firms with this stock (24 is below the band, 101 above it) change their price
/// at θ = 3/4. A price of 10^8 and a step of 0 to nearly 10^6 ppm make a step round to 0 with
/// chance about 10^-6, so a price that did not move was not adopted. The wage puts the price
/// well inside the bound that lets the firm raise (24) or cut (101).
fn adopted_of_1000(inventory: i64, wage: i64, step: &str) -> i64 {
    const PRICE: i64 = 100_000_000;
    let firms = vec![
        Firm {
            inventory,
            price: PRICE,
        };
        1_000
    ];
    let mut manifest = world_with_workers(&firms, &[]);
    for group in &mut manifest.initial {
        group.values.retain(|(name, _)| name != "wage");
        group
            .values
            .push(("wage".to_string(), Value::Integer(wage).into()));
    }
    for (name, value) in [(step, 999_999), ("adopt_ppm", 750_000)] {
        common::set_parameter(
            &mut manifest,
            "inventory_pricing",
            name,
            Value::Integer(value),
        );
    }
    let mut model = Model::start(manifest, &catalogue()).unwrap();
    assert_eq!(model.step_days(1).1, None);
    (0..1_000u64)
        .filter(|firm| number(model.world(), id(*firm), "price") != PRICE)
        .count() as i64
}

// Mean 750, standard deviation sqrt(1000 * 0.75 * 0.25) = 13.7; four of them is 55.
#[test]
fn with_adopt_ppm_three_quarters_about_three_quarters_of_called_for_raises_are_adopted() {
    let adopted = adopted_of_1000(24, 6_300_000_000_000, "raise_ppm");
    assert!(
        (695..=805).contains(&adopted),
        "{adopted} of 1000, expected 750 +- 55"
    );
}

#[test]
fn with_adopt_ppm_three_quarters_about_three_quarters_of_called_for_cuts_are_adopted() {
    let adopted = adopted_of_1000(101, 1_000_000_000_000, "cut_ppm");
    assert!(
        (695..=805).contains(&adopted),
        "{adopted} of 1000, expected 750 +- 55"
    );
}

/// Sets firm 0's demand on the ticks given: 1 and 64 to 300 (below the band at i = 50), 22 and 85
/// to 20 (above it), 43 and 106 to 100 (inside it).
fn swing_module() -> econlab_model::Module {
    module("swing", vec![], vec![], vec![], |setup| {
        setup.add_process(daily("swing", "settlement", |tick| {
            let demand = match tick.number() {
                1 | 64 => 300,
                22 | 85 => 20,
                43 | 106 => 100,
                _ => return Ok(()),
            };
            let mut tx = tick.begin("swing", None, &[], &[])?;
            tx.set_property(id(0), "demand", Value::Integer(demand))?;
            tx.commit()?;
            Ok(())
        }));
        Ok(())
    })
}

#[test]
fn a_vacancy_opened_on_a_periods_first_tick_raises_the_wage_of_the_next_period_not_this_one() {
    // Firm 0 is inside the band in period 1 and below it from period 2 on, with `vacancy_wage`
    // listed before `inventory_pricing`.
    let mut manifest = target_world();
    manifest.initial[0].stocks = vec![("bread".to_string(), 50)];
    add_vacancy_wage(&mut manifest);
    manifest.modules.push(uses("swing"));
    let mut modules = catalogue();
    modules.push(swing_module());
    let mut model = Model::start(manifest, &modules).unwrap();
    assert_eq!(model.step_days(22).1, None);
    assert_eq!(
        number(model.world(), id(0), "vacancies"),
        1,
        "hire decision"
    );
    assert_eq!(
        number(model.world(), id(0), "wage"),
        WAGE,
        "same-tick vacancy"
    );
    assert_eq!(model.step_days(MONTH as u32).1, None);
    assert!(number(model.world(), id(0), "wage") > WAGE, "next period");
}

/// Firm 0 above or below its band by period, with every option on.
fn all_options() -> Manifest {
    let mut manifest = fire_world(50);
    for (name, value) in [
        ("one_vacancy", Value::Boolean(true)),
        ("adopt_ppm", Value::Integer(500_000)),
        ("raise_ppm", Value::Integer(50_000)),
        ("cut_ppm", Value::Integer(50_000)),
    ] {
        common::set_parameter(&mut manifest, "inventory_pricing", name, value);
    }
    manifest.modules.push(uses("swing"));
    manifest
}

#[test]
fn a_run_with_every_option_on_repeats_and_resumes_from_a_checkpoint_across_a_pending_fire() {
    let mut modules = catalogue();
    modules.push(swing_module());
    let finish = |model: &mut Model| {
        assert_eq!(model.step_days(130).1, None);
        (model.save().unwrap(), format!("{:?}", model.take_events()))
    };
    let mut whole = Model::start(all_options(), &modules).unwrap();
    let expected = finish(&mut whole);
    let mut again = Model::start(all_options(), &modules).unwrap();
    assert_eq!(finish(&mut again), expected, "two identical runs");

    // Period 3 starts on tick 43 with the firm above its band: a worker is marked, not yet cut.
    let mut first = Model::start(all_options(), &modules).unwrap();
    assert_eq!(first.step_days(43).1, None);
    assert_ne!(
        first.world().property(id(0), "marked").unwrap(),
        Value::Null
    );
    let text = first.save().unwrap();
    let mut loaded = Model::load(&text, &modules).unwrap();
    loaded.take_events();
    assert_eq!(loaded.step_days(130 - 43).1, None);
    assert_eq!(loaded.save().unwrap(), expected.0, "resumed state");
}

#[test]
fn install_refuses_bad_option_parameters() {
    type Edit = fn(&mut Manifest);
    fn set(manifest: &mut Manifest, name: &str, value: Value) {
        common::set_parameter(manifest, "inventory_pricing", name, value);
    }
    fn frozen(manifest: &mut Manifest, property: &str) {
        let kind = manifest
            .entity_types
            .iter_mut()
            .find(|t| t.name == "firm")
            .unwrap();
        kind.properties
            .iter_mut()
            .find(|p| p.name == property)
            .unwrap()
            .mutable = false;
    }
    let cases: [(&str, Edit); 9] = [
        ("one_vacancy without target", |m| {
            let firms = [Firm {
                inventory: 24,
                price: 115,
            }];
            *m = world_with_workers(&firms, &[0]);
            set(m, "one_vacancy", Value::Boolean(true));
        }),
        ("target missing", |m| {
            set(m, "target", Value::String("nope".into()))
        }),
        ("target not whole", |m| {
            let kind = m
                .entity_types
                .iter_mut()
                .find(|t| t.name == "firm")
                .unwrap();
            let mut flag = kind.properties[0].clone();
            flag.name = "flag".to_string();
            flag.value_type = econlab_kernel::ValueType::Boolean;
            flag.default = Value::Boolean(false).into();
            kind.properties.push(flag);
            set(m, "target", Value::String("flag".into()));
        }),
        ("target immutable", |m| frozen(m, "target")),
        ("marked missing", |m| {
            set(m, "marked", Value::String("nope".into()))
        }),
        ("marked not a reference", |m| {
            set(m, "marked", Value::String("money".into()))
        }),
        ("marked immutable", |m| frozen(m, "marked")),
        ("adopt_ppm above 1,000,000", |m| {
            set(m, "adopt_ppm", Value::Integer(1_000_001))
        }),
        ("adopt_ppm below 0", |m| {
            set(m, "adopt_ppm", Value::Integer(-1))
        }),
    ];
    let mut accepted = vec![];
    for (label, edit) in cases {
        let mut manifest = fire_world(101);
        edit(&mut manifest);
        if Model::start(manifest, &catalogue()).is_ok() {
            accepted.push(label);
        }
    }
    assert!(accepted.is_empty(), "accepted: {accepted:?}");
}

#[test]
fn without_marked_an_immediate_fire_lowers_the_target_at_once_and_opens_no_vacancy() {
    // Firm 0 (i = 101, above the band) has two workers and L* = 2 at the start. After tick 1 its
    // demand rises to 101, so it is inside the band in period 2.
    let mut manifest = target_world();
    manifest.initial[0].stocks = vec![("bread".to_string(), 101)];
    manifest.modules.push(uses("shrink"));
    let shrink = module("shrink", vec![], vec![], vec![], |setup| {
        setup.add_process(daily("shrink", "settlement", |tick| {
            if tick.number() == 1 {
                let mut tx = tick.begin("shrink", None, &[], &[])?;
                tx.set_property(id(0), "demand", Value::Integer(101))?;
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
    assert_eq!(number(model.world(), id(0), "target"), 1, "L* fell at once");
    assert_eq!(model.step_days(MONTH as u32).1, None);
    assert_eq!(number(model.world(), id(0), "vacancies"), 0, "period 2");
    assert_eq!(number(model.world(), id(0), "target"), 1, "period 2");
}

#[test]
fn with_one_vacancy_a_quit_while_a_vacancy_is_open_leaves_one_vacancy_and_a_target_one_above_the_workers()
 {
    // Firm 0 (i = 24, below the band) hires nobody: L* = 3 and one vacancy open. Worker 1 quits on
    // tick 5, so at period 2's start L* - l_f = 2, capped at 1.
    let (mut manifest, modules) = quit_world_and_modules(24);
    common::set_parameter(
        &mut manifest,
        "inventory_pricing",
        "one_vacancy",
        Value::Boolean(true),
    );
    let mut model = Model::start(manifest, &modules).unwrap();
    assert_eq!(model.step_days(MONTH as u32 + 1).1, None);
    assert_eq!(number(model.world(), id(0), "vacancies"), 1);
    assert_eq!(number(model.world(), id(0), "target"), 2, "l_f + 1");
}

#[test]
fn a_cut_with_an_open_vacancy_leaves_the_vacancy_open_and_the_target_one_above_the_workers() {
    // Firm 0 (i = 24, demand 100) is below the band in period 1 (L* = 3, one vacancy, nobody
    // hired), above it in period 2 (demand 20: a worker is marked) and inside it in period 3
    // (demand 24), when the cut leaves L* = 2 and l_f = 1.
    let mut manifest = fire_world(24);
    manifest.modules.push(uses("script"));
    let script = module("script", vec![], vec![], vec![], |setup| {
        setup.add_process(daily("script", "settlement", |tick| {
            let demand = match tick.number() {
                1 => 20,
                22 => 24,
                _ => return Ok(()),
            };
            let mut tx = tick.begin("script", None, &[], &[])?;
            tx.set_property(id(0), "demand", Value::Integer(demand))?;
            tx.commit()?;
            Ok(())
        }));
        Ok(())
    });
    let mut modules = catalogue();
    modules.push(script);
    let mut model = Model::start(manifest, &modules).unwrap();
    assert_eq!(model.step_days(22).1, None);
    let Value::Reference(marked) = model.world().property(id(0), "marked").unwrap() else {
        panic!("no worker marked at period 2's start");
    };
    assert_eq!(number(model.world(), id(0), "target"), 3);
    assert_eq!(model.step_days(MONTH as u32).1, None);
    assert_eq!(
        number(model.world(), id(0), "target"),
        2,
        "L* after the cut"
    );
    assert_eq!(number(model.world(), id(0), "vacancies"), 1, "l_f = 1");
    assert_eq!(
        model.world().property(marked, "employer").unwrap(),
        Value::Null
    );
}

#[test]
fn a_marked_worker_hired_by_another_firm_before_the_cut_stays_with_it() {
    // Firm 0 (i = 101) marks a worker in period 1. That worker quits on tick 5 and joins firm 3
    // (inside its band) on tick 6; the cut at period 2's start must not touch the new link.
    let mut manifest = fire_world(101);
    manifest.initial.push(econlab_model::EntityGroup {
        entity_type: "firm".to_string(),
        count: 1,
        values: vec![
            ("money".to_string(), Value::Integer(100_000_000).into()),
            ("wage".to_string(), Value::Integer(WAGE).into()),
            ("price".to_string(), Value::Integer(102).into()),
            ("demand".to_string(), Value::Integer(100).into()),
        ],
        stocks: vec![("bread".to_string(), 50)],
    });
    manifest.modules.push(uses("mover"));
    let mover = module("mover", vec![], vec![], vec![], |setup| {
        setup.add_process(daily("mover", "settlement", |tick| {
            let marked = tick.property(id(0), "marked").unwrap();
            let (name, entity, property, value) = match (tick.number(), marked) {
                (1, _) => ("shrink", id(0), "demand", Value::Integer(101)),
                (5, Value::Reference(worker)) => ("quit", worker, "employer", Value::Null),
                (6, _) => {
                    let worker = [id(1), id(2)]
                        .into_iter()
                        .find(|w| tick.property(*w, "employer").unwrap() == Value::Null);
                    let Some(worker) = worker else { return Ok(()) };
                    ("join", worker, "employer", Value::Reference(id(3)))
                }
                _ => return Ok(()),
            };
            let mut tx = tick.begin(name, None, &[], &[])?;
            tx.set_property(entity, property, value)?;
            tx.commit()?;
            Ok(())
        }));
        Ok(())
    });
    let mut modules = catalogue();
    modules.push(mover);
    let mut model = Model::start(manifest, &modules).unwrap();
    assert_eq!(model.step_days(6).1, None);
    let employers: Vec<Value> = [id(1), id(2)]
        .map(|w| model.world().property(w, "employer").unwrap())
        .to_vec();
    assert!(
        employers.contains(&Value::Reference(id(3))),
        "{employers:?}"
    );
    assert_eq!(model.step_days(MONTH as u32 - 5).1, None);
    let employers: Vec<Value> = [id(1), id(2)]
        .map(|w| model.world().property(w, "employer").unwrap())
        .to_vec();
    assert!(
        employers.contains(&Value::Reference(id(3))),
        "{employers:?}"
    );
    assert_eq!(
        model.world().property(id(0), "marked").unwrap(),
        Value::Null
    );
}
