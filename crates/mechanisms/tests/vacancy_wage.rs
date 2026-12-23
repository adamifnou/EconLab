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
            ("vacancies".to_string(), Value::Integer(1).into()),
        ],
        stocks: vec![],
    });
    let mut module = uses("vacancy_wage");
    module.parameters = vec![
        ("firm".to_string(), Value::String("firm".to_string())),
        ("every".to_string(), Value::String("month".to_string())),
        ("delta_ppm".to_string(), Value::Integer(DELTA_PPM)),
        ("gamma".to_string(), Value::Integer(100)),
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
