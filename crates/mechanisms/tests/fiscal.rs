//! The module `fiscal`: a state that collects a tax on balances and pays transfers.

use econlab_kernel::{EntityId, Period, Value};
use econlab_mechanisms::{catalogue, village};
use econlab_model::{Category, EntityGroup, Manifest, Model};

mod common;
use common::{ALL_CATEGORIES, holder_type, holders, number, uses};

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
