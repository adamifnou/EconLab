//! `vacancy_wage` and `employment` (with `cut = "period"`) together: a raise survives the cut.

use econlab_kernel::{Change, Value};
use econlab_mechanisms::catalogue;
use econlab_model::{Manifest, Model};

mod common;
use common::employment::{MONTH, Worker, employment_manifest};
use common::wages::{text, whole};
use common::{number, uses};

/// With this seed the firm's first draw at delta_ppm = 19,000 is k = 19,000, the top of the range.
/// It was found by scanning seeds until a firm of wage 1000 with a vacancy came out of its first raise at
/// 1019 (a step of 19 needs k of at least 19,000, and delta caps k there), so k is fixed by the seed and
/// not by `employment`.
const SEED_FOR_K_19_000: u64 = 9_418;

/// Firm 0: wage 1000, money 8000, a vacancy open throughout; ten workers linked to it.
/// `employment` cuts for this period only; `vacancy_wage` runs at the start with delta 19,000 ppm.
fn world(vacancy_first: bool) -> Manifest {
    world_with(vacancy_first, 1, 100)
}

/// The same world with this many vacancies and this γ.
fn world_with(vacancy_first: bool, vacancies: i64, gamma: i64) -> Manifest {
    let worker = || Worker {
        hours: 8,
        employer: Some(0),
    };
    let workers: Vec<Worker> = (0..10).map(|_| worker()).collect();
    let mut manifest = employment_manifest(1_000, 8_000, &workers);
    manifest.seed = SEED_FOR_K_19_000;
    common::set_parameter(
        &mut manifest,
        "employment",
        "cut",
        Value::String("period".to_string()),
    );
    let firm = manifest
        .entity_types
        .iter_mut()
        .find(|t| t.name == "firm")
        .unwrap();
    let mut count = firm.properties[0].clone();
    count.name = "full_periods".to_string();
    firm.properties.push(count);
    manifest.initial[0]
        .values
        .push(("vacancies".to_string(), Value::Integer(vacancies).into()));
    let mut raise = uses("vacancy_wage");
    raise.parameters = vec![
        text("firm", "firm"),
        text("every", "month"),
        text("at", "start"),
        whole("delta_ppm", 19_000),
        whole("gamma", gamma),
    ];
    if vacancy_first {
        manifest.modules.insert(1, raise);
    } else {
        manifest.modules.push(raise);
    }
    manifest
}

/// The (before, after) of the firm's wage in each `wage_cut` event since events were last taken.
fn wage_cuts(model: &mut Model) -> Vec<(Value, Value)> {
    model
        .take_events()
        .iter()
        .filter(|event| event.info.kind == "wage_cut")
        .filter_map(|event| {
            // Only the first change: the cut may be set back to the old wage in the same event.
            event.changes.iter().find_map(|change| match change {
                Change::Property {
                    name,
                    before,
                    after,
                    ..
                } if name == "wage" => Some((before.clone(), after.clone())),
                _ => None,
            })
        })
        .collect()
}

#[test]
fn a_raise_in_the_period_after_a_cut_gives_1019_whichever_module_is_listed_first() {
    for vacancy_first in [true, false] {
        let mut model = Model::start(world(vacancy_first), &catalogue()).unwrap();
        for _ in 0..MONTH {
            model.step().unwrap();
        }
        let workers =
            || (1..=10).map(|w| number(model.world(), common::population::id(w), "money"));
        assert!(workers().all(|m| m == 800), "vacancy_first {vacancy_first}");
        assert_eq!(
            wage_cuts(&mut model),
            [(Value::Integer(1_000), Value::Integer(800))],
            "vacancy_first {vacancy_first}"
        );
        assert_eq!(
            number(model.world(), common::population::id(0), "wage"),
            1_000,
            "wage after the cut tick, vacancy_first {vacancy_first}"
        );
        // Period 2's first tick: the vacancy raises the wage by k = 19,000 ppm of 1000.
        model.step().unwrap();
        assert_eq!(
            number(model.world(), common::population::id(0), "wage"),
            1_019,
            "vacancy_first {vacancy_first}"
        );
    }
}

#[test]
fn a_cut_after_gamma_full_periods_in_the_period_after_a_cut_starts_from_1000_not_800() {
    // No vacancy and γ = 1: the first period's start has no count, the second period's start cuts
    // by the same k = 19,000 ppm: 1000 - 19 = 981 (from 800 it would be 785).
    for vacancy_first in [true, false] {
        let mut model = Model::start(world_with(vacancy_first, 0, 1), &catalogue()).unwrap();
        for _ in 0..=MONTH {
            model.step().unwrap();
        }
        assert_eq!(
            number(model.world(), common::population::id(0), "wage"),
            981,
            "vacancy_first {vacancy_first}"
        );
    }
}
