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
    fiscal_world_funded(0, households, parameters)
}

/// Like `fiscal_world`, with the state starting with `state_money` (counted in the money supply).
fn fiscal_world_funded(
    state_money: i64,
    households: &[i64],
    parameters: Vec<(String, Value)>,
) -> Manifest {
    let mut fiscal = uses("fiscal");
    fiscal.parameters = parameters;
    let mut fixed = uses("fixed_money");
    fixed.parameters = vec![text("property", "money")];
    let mut initial = vec![EntityGroup {
        entity_type: "state".to_string(),
        count: 1,
        values: vec![("money".to_string(), Value::Integer(state_money).into())],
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

/// Transfers only: no tax, no cap, no reserve, every household eligible, paid each day.
fn transfers_only() -> Vec<(String, Value)> {
    vec![
        text("state", "state"),
        text("money", "money"),
        text("taxed", "household"),
        text("paid", "household"),
        text("every", "day"),
    ]
}

/// The state's money then the seven households', after one day of 10,120 shared among seven.
fn share_out(seed: u64) -> Vec<i64> {
    let mut manifest = fiscal_world_funded(10_120, &[0; 7], transfers_only());
    manifest.seed = seed;
    let mut model = Model::start(manifest, &catalogue()).unwrap();
    step_days(&mut model, 1)
}

#[test]
fn a_state_with_10120_pays_seven_households_five_1446_and_two_1445_and_keeps_nothing() {
    let money = share_out(1);
    assert_eq!(money[0], 0);
    let mut shares = money[1..].to_vec();
    shares.sort();
    assert_eq!(shares, [1_445, 1_445, 1_446, 1_446, 1_446, 1_446, 1_446]);
}

#[test]
fn each_household_gets_the_extra_unit_with_chance_5_in_7() {
    // Each seed is a fresh one-day period, an independent draw. A household's count of 1,446s
    // over 7,000 periods is Binomial(7000, 5/7): mean 5000, sd 37.8, 99.9% interval (z = 3.29)
    // 5000 +- 124.
    let periods = 7_000_u64;
    let mut extras = [0; 7];
    for seed in 0..periods {
        let money = share_out(seed);
        for (count, got) in extras.iter_mut().zip(&money[1..]) {
            *count += i64::from(*got == 1_446);
        }
    }
    for (household, count) in extras.iter().enumerate() {
        assert!(
            (4876..=5124).contains(count),
            "household {household} got 1,446 in {count} of {periods}"
        );
    }
}
