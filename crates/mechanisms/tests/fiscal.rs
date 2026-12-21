//! The module `fiscal`: a state that collects a tax on balances and pays transfers.

use econlab_kernel::{EntityId, Period, Value};
use econlab_mechanisms::{catalogue, village};
use econlab_model::{Category, EntityGroup, Manifest, Model};

mod common;
use common::{ALL_CATEGORIES, holder_type, holders, number, set_parameter, uses};

const MONTH: u64 = 21;

fn text(name: &str, value: &str) -> (String, Value) {
    (name.to_string(), Value::String(value.to_string()))
}

fn whole(name: &str, value: i64) -> (String, Value) {
    (name.to_string(), Value::Integer(value))
}

/// The parameters of `fiscal` for a tax of `tax` basis points above `exempt`, paid monthly, with
/// transfers off (`at_most` 0), so that only the tax shows.
fn tax_only(tax: i64, exempt: i64) -> Vec<(String, Value)> {
    vec![
        text("state", "state"),
        text("money", "money"),
        text("taxed", "household"),
        whole("tax", tax),
        whole("exempt", exempt),
        text("paid", "household"),
        whole("at_most", 0),
        text("every", "month"),
    ]
}

/// `fixed_money` and `fiscal` over one state (created first) and these households' money, each
/// entry one household, with a month of 21 ticks.
fn fiscal_world(households: &[i64], parameters: Vec<(String, Value)>) -> Manifest {
    let mut fiscal = uses("fiscal");
    fiscal.parameters = parameters;
    let mut fixed = uses("fixed_money");
    fixed.parameters = vec![text("property", "money")];
    let mut initial = vec![EntityGroup {
        entity_type: "state".to_string(),
        count: 1,
        values: vec![("money".to_string(), Value::Integer(0).into())],
        stocks: vec![],
    }];
    initial.extend(households.iter().map(|m| holders("household", 1, *m)));
    let mut manifest = Manifest {
        modules: vec![fixed, fiscal],
        absent: ALL_CATEGORIES
            .into_iter()
            .filter(|c| !matches!(c, Category::Finance | Category::Institutions))
            .collect(),
        entity_types: vec![holder_type("state"), holder_type("household")],
        resources: vec![],
        initial,
        ..village()
    };
    manifest.calendar.periods = vec![Period {
        name: "month".to_string(),
        ticks: MONTH,
    }];
    manifest
}

/// Runs `days` days, and returns every entity's money in creation order (state first).
fn step_days(model: &mut Model, days: u64) -> Vec<i64> {
    for _ in 0..days {
        model.step().unwrap();
    }
    let ids: Vec<EntityId> = model.world().entity_ids().collect();
    ids.iter()
        .map(|id| number(model.world(), *id, "money"))
        .collect()
}

#[test]
fn a_tax_of_100_basis_points_above_1000_takes_exactly_100_and_20_at_the_months_last_tick() {
    let manifest = fiscal_world(&[11_000, 3_000], tax_only(100, 1_000));
    let mut model = Model::start(manifest, &catalogue()).unwrap();
    assert_eq!(step_days(&mut model, MONTH - 1), [0, 11_000, 3_000]);
    assert_eq!(step_days(&mut model, 1), [120, 10_900, 2_980]);
}

#[test]
fn a_tax_of_2_on_bases_150_and_50_charges_the_first_1_or_2_by_chance_averaging_1_5() {
    // Each seed is a fresh model of one day-long period, so every period is an independent draw
    // from the same balances. The exact shares are 1.5 and 0.5 of T = 2: the first pays 1 or 2
    // (2 with chance 1/2), the second the rest. The count of 2s over 10,000 periods is
    // Binomial(10000, 1/2): sd 50, and its 99.9% interval (z = 3.29) is 5000 +- 165.
    let periods = 10_000_u64;
    let mut twos = 0;
    for seed in 0..periods {
        let mut manifest = fiscal_world(&[150, 50], tax_only(100, 0));
        set_parameter(&mut manifest, "fiscal", "every", Value::String("day".into()));
        manifest.seed = seed;
        let mut model = Model::start(manifest, &catalogue()).unwrap();
        let money = step_days(&mut model, 1);
        assert_eq!(money[0], 2, "the state collects exactly T = 2");
        assert!(matches!(money[1], 148 | 149), "seed {seed}: {money:?}");
        assert_eq!(money[1] + money[2], 198);
        twos += i64::from(money[1] == 148);
    }
    assert!((4835..=5165).contains(&twos), "first agent paid 2 in {twos} of {periods}");
}
