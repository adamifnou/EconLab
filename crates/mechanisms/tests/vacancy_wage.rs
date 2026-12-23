//! The module `vacancy_wage`: a firm with an open vacancy raises its wage by a random step.

use econlab_kernel::Value;
use econlab_mechanisms::catalogue;
use econlab_model::{EntityGroup, Manifest, Model};

mod common;
use common::employment::{MONTH, employment_manifest};
use common::population::id;
use common::{number, uses};

const WAGE: i64 = 1_000_000;
const DELTA_PPM: i64 = 100_000;
const MONTHS: usize = 5;
const FIRMS_WITH_VACANCY: u32 = 5;

/// Firm 0 has no vacancy; firms 1 to 5 each have one. All pay `WAGE` and run `vacancy_wage`
/// monthly with δ = 10% and γ = 100, so no cut happens within the run.
fn world() -> Manifest {
    world_with(100, 1)
}

/// The same world with this γ, and this many vacancies at each of firms 1 to 5.
fn world_with(gamma: i64, vacancies: i64) -> Manifest {
    let mut manifest = employment_manifest(WAGE, 1_000, &[]);
    manifest.modules.retain(|module| module.id != "employment");
    let firm = manifest
        .entity_types
        .iter_mut()
        .find(|t| t.name == "firm")
        .unwrap();
    let mut property = firm.properties[0].clone();
    property.name = "full_periods".to_string();
    firm.properties.push(property);
    manifest.initial.push(EntityGroup {
        entity_type: "firm".to_string(),
        count: FIRMS_WITH_VACANCY,
        values: vec![
            ("money".to_string(), Value::Integer(1_000).into()),
            ("wage".to_string(), Value::Integer(WAGE).into()),
            ("vacancies".to_string(), Value::Integer(vacancies).into()),
        ],
        stocks: vec![],
    });
    let mut module = uses("vacancy_wage");
    module.parameters = vec![
        ("firm".to_string(), Value::String("firm".to_string())),
        ("every".to_string(), Value::String("month".to_string())),
        ("delta_ppm".to_string(), Value::Integer(DELTA_PPM)),
        ("gamma".to_string(), Value::Integer(gamma)),
    ];
    manifest.modules.push(module);
    manifest
}

/// The wages of firms 0 to 5 at the end of each of `MONTHS` months.
fn wages_by_month() -> Vec<Vec<i64>> {
    let mut model = Model::start(world(), &catalogue()).unwrap();
    (0..MONTHS)
        .map(|_| {
            for _ in 0..MONTH {
                model.step().unwrap();
            }
            (0..=u64::from(FIRMS_WITH_VACANCY))
                .map(|firm| number(model.world(), id(firm), "wage"))
                .collect()
        })
        .collect()
}

#[test]
fn a_firm_with_a_vacancy_raises_its_wage_by_a_step_up_to_delta_each_period_after_the_first() {
    let wages = wages_by_month();
    let mut steps = vec![];
    for firm in 1..=FIRMS_WITH_VACANCY as usize {
        // Nothing has ended in the first period, so nothing changes.
        assert_eq!(wages[0][firm], WAGE, "firm {firm} changed in period 1");
        for month in 1..MONTHS {
            let before = wages[month - 1][firm];
            let step = wages[month][firm] - before;
            assert!(
                (0..=before * DELTA_PPM / 1_000_000).contains(&step),
                "firm {firm}, period {}: step {step} from {before}",
                month + 1
            );
            steps.push(step);
        }
    }
    assert!(steps.iter().any(|step| *step > 0), "every step was 0");
    // The firm with no vacancy reads only its own state and stays put.
    assert!(wages.iter().all(|month| month[0] == WAGE));
}

/// Opens a vacancy at firms 1 to 5 on tick 90 (period 5) and closes it on tick 110 (period 6).
fn install_vacancy_toggle(setup: &mut econlab_model::Setup<'_>) -> common::Installed {
    setup.add_process(common::daily("toggle", "policy", |tick| {
        let open = match tick.number() {
            90 => 1,
            110 => 0,
            _ => return Ok(()),
        };
        let mut tx = tick.begin("toggle", None, &[], &[])?;
        for firm in 1..=u64::from(FIRMS_WITH_VACANCY) {
            tx.set_property(id(firm), "vacancies", Value::Integer(open))?;
        }
        common::finish(tx)?;
        Ok(())
    }));
    Ok(())
}

#[test]
fn a_firm_with_no_vacancy_cuts_after_gamma_full_periods_and_a_vacancy_restarts_the_count() {
    let mut manifest = world_with(3, 0);
    manifest.modules.push(uses("toggle"));
    let mut modules = catalogue();
    modules.push(common::module(
        "toggle",
        vec![],
        vec![],
        vec![],
        install_vacancy_toggle,
    ));
    let mut model = Model::start(manifest, &modules).unwrap();
    // Each period's wage and full_periods count, per firm 1 to 5, at the period's end.
    let months: Vec<Vec<(i64, i64)>> = (0..9)
        .map(|_| {
            for _ in 0..MONTH {
                model.step().unwrap();
            }
            (1..=u64::from(FIRMS_WITH_VACANCY))
                .map(|firm| {
                    (
                        number(model.world(), id(firm), "wage"),
                        number(model.world(), id(firm), "full_periods"),
                    )
                })
                .collect()
        })
        .collect();
    // Periods 1 to 9 end with 0, 1, 2, 3, 4 full periods, then a raise (0), then 1, 2, 3 again.
    let counts = [0, 1, 2, 3, 4, 0, 1, 2, 3];
    // What each period's start did: hold, cut or raise.
    let action = [
        "hold", "hold", "hold", "cut", "cut", "raise", "hold", "hold", "cut",
    ];
    let mut moved = std::collections::BTreeMap::<&str, i64>::new();
    for (month, kind) in action.iter().enumerate() {
        for firm in 0..FIRMS_WITH_VACANCY as usize {
            let (wage, full) = months[month][firm];
            assert_eq!(
                full,
                counts[month],
                "firm {} full_periods, period {}",
                firm + 1,
                month + 1
            );
            let before = if month == 0 {
                WAGE
            } else {
                months[month - 1][firm].0
            };
            let room = before * DELTA_PPM / 1_000_000;
            match *kind {
                "hold" => assert_eq!(wage, before, "firm {} period {}", firm + 1, month + 1),
                "cut" => {
                    assert!(
                        (0..=room).contains(&(before - wage)),
                        "cut {before} -> {wage}"
                    );
                    *moved.entry("cut").or_default() += before - wage;
                }
                _ => {
                    assert!(
                        (0..=room).contains(&(wage - before)),
                        "raise {before} -> {wage}"
                    );
                    *moved.entry("raise").or_default() += wage - before;
                }
            }
        }
    }
    assert!(moved["cut"] > 0, "every cut was 0");
    assert!(moved["raise"] > 0, "every raise was 0");
}

#[test]
fn with_reset_a_firm_cuts_every_gamma_full_periods() {
    let mut manifest = world_with(3, 0);
    manifest
        .modules
        .last_mut()
        .unwrap()
        .parameters
        .push(("reset".to_string(), Value::Boolean(true)));
    let mut model = Model::start(manifest, &catalogue()).unwrap();
    let mut before = vec![WAGE; FIRMS_WITH_VACANCY as usize];
    let mut cut_total = 0;
    // Cuts at the start of periods 4, 7 and 10; the count restarts after each.
    let counts = [0, 1, 2, 0, 1, 2, 0, 1, 2, 0];
    for (month, count) in counts.iter().enumerate() {
        for _ in 0..MONTH {
            model.step().unwrap();
        }
        let cut_period = [3, 6, 9].contains(&month);
        for (index, was) in before.iter_mut().enumerate() {
            let firm = id(index as u64 + 1);
            let wage = number(model.world(), firm, "wage");
            assert_eq!(
                number(model.world(), firm, "full_periods"),
                *count,
                "period {}",
                month + 1
            );
            let room = *was * DELTA_PPM / 1_000_000;
            if cut_period {
                assert!((0..=room).contains(&(*was - wage)), "cut {was} -> {wage}");
                cut_total += *was - wage;
            } else {
                assert_eq!(wage, *was, "firm {} period {}", index + 1, month + 1);
            }
            *was = wage;
        }
    }
    assert!(cut_total > 0, "every cut was 0");
}

/// Every tick's world, from tick `from` to tick `to`.
fn history(model: &mut Model, from: u64, to: u64) -> Vec<Vec<String>> {
    (from..=to)
        .map(|tick| {
            assert_eq!(model.step(), Ok(tick));
            common::observe(model)
        })
        .collect()
}

#[test]
fn a_cut_never_takes_a_wage_below_1() {
    // δ = 100% and γ = 1: every period after the first cuts. Firm 0 starts at 0, so only the floor
    // can lift it to 1; firms 1 to 5 start at 2 and add little.
    let mut manifest = world_with(1, 0);
    common::set_parameter(
        &mut manifest,
        "vacancy_wage",
        "delta_ppm",
        Value::Integer(1_000_000),
    );
    for group in [0, 1] {
        manifest.initial[group]
            .values
            .retain(|(name, _)| name != "wage");
        let wage = if group == 0 { 0 } else { 2 };
        manifest.initial[group]
            .values
            .push(("wage".to_string(), Value::Integer(wage).into()));
    }
    let mut model = Model::start(manifest, &catalogue()).unwrap();
    for month in 1..=12 {
        for _ in 0..MONTH {
            model.step().unwrap();
        }
        for firm in 0..=u64::from(FIRMS_WITH_VACANCY) {
            let wage = number(model.world(), id(firm), "wage");
            assert!(
                month == 1 || wage >= 1,
                "firm {firm}, period {month}: wage {wage}"
            );
        }
    }
}

#[test]
fn two_runs_with_the_same_seed_are_identical() {
    let mut first = Model::start(world_with(3, 0), &catalogue()).unwrap();
    let mut second = Model::start(world_with(3, 0), &catalogue()).unwrap();
    assert_eq!(
        history(&mut first, 1, 8 * MONTH),
        history(&mut second, 1, 8 * MONTH)
    );
}

#[test]
fn a_checkpoint_between_the_count_and_the_cut_resumed_matches_the_uninterrupted_run() {
    // Period 3 starts on tick 43 with a count of 2; the first cut is the start of period 4.
    let mut whole = Model::start(world_with(3, 0), &catalogue()).unwrap();
    let expected = history(&mut whole, 1, 6 * MONTH);
    let mut model = Model::start(world_with(3, 0), &catalogue()).unwrap();
    history(&mut model, 1, 50);
    let mut resumed = Model::load(&model.save().unwrap(), &catalogue()).unwrap();
    assert_eq!(history(&mut resumed, 51, 6 * MONTH), expected[50..]);
}

/// The reason `vacancy_wage` refused to install, for a manifest it must refuse.
fn refusal(manifest: Manifest) -> String {
    match Model::start(manifest, &catalogue()).err() {
        Some(econlab_model::ManifestError::Install { module, reason }) => {
            assert_eq!(module, "vacancy_wage");
            reason
        }
        other => panic!("expected an install refusal, got {other:?}"),
    }
}

#[test]
fn vacancy_wage_refuses_a_delta_over_1_000_000_ppm() {
    let mut manifest = world_with(3, 0);
    common::set_parameter(
        &mut manifest,
        "vacancy_wage",
        "delta_ppm",
        Value::Integer(1_000_001),
    );
    assert!(refusal(manifest).contains("delta_ppm"));
}

#[test]
fn vacancy_wage_refuses_a_gamma_of_0() {
    let mut manifest = world_with(0, 0);
    common::set_parameter(&mut manifest, "vacancy_wage", "gamma", Value::Integer(0));
    match Model::start(manifest, &catalogue()).err() {
        Some(econlab_model::ManifestError::InvalidParameter {
            module, parameter, ..
        }) => assert_eq!(
            (module.as_str(), parameter.as_str()),
            ("vacancy_wage", "gamma")
        ),
        other => panic!("expected gamma to be refused, got {other:?}"),
    }
}

#[test]
fn vacancy_wage_refuses_to_run_at_the_end_of_the_period() {
    let mut manifest = world_with(3, 0);
    common::set_parameter(
        &mut manifest,
        "vacancy_wage",
        "at",
        Value::String("end".to_string()),
    );
    assert!(refusal(manifest).contains("end"));
}

#[test]
fn vacancy_wage_refuses_a_firm_type_without_full_periods() {
    let mut manifest = world_with(3, 0);
    common::without_property(&mut manifest, "firm", "full_periods");
    assert!(refusal(manifest).contains("full_periods"));
}

#[test]
fn vacancy_wage_refuses_a_full_periods_that_is_not_writable() {
    let mut manifest = world_with(3, 0);
    common::change_property(&mut manifest, "firm", "full_periods", |p| p.mutable = false);
    assert!(refusal(manifest).contains("full_periods"));
}

#[test]
fn vacancy_wage_refuses_a_firm_type_without_vacancies() {
    let mut manifest = world_with(3, 0);
    common::without_property(&mut manifest, "firm", "vacancies");
    for group in &mut manifest.initial {
        group.values.retain(|(name, _)| name != "vacancies");
    }
    assert!(refusal(manifest).contains("vacancies"));
}

#[test]
fn vacancy_wage_refuses_an_at_that_is_neither_start_nor_null() {
    let mut manifest = world_with(3, 0);
    common::set_parameter(
        &mut manifest,
        "vacancy_wage",
        "at",
        Value::String("middle".to_string()),
    );
    assert!(refusal(manifest).contains("middle"));
}
