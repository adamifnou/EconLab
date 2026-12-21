//! The module `fiscal`: a state that collects a tax on balances and pays transfers.

use econlab_kernel::{EntityId, Period, Property, Value, ValueType};
use econlab_mechanisms::{catalogue, village};
use econlab_model::{Category, EntityGroup, Manifest, ManifestError, Model};

mod common;
use common::{
    ALL_CATEGORIES, everyones_money, holder_type, holders, number, observe, set_parameter, uses,
};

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
        set_parameter(
            &mut manifest,
            "fiscal",
            "every",
            Value::String("day".into()),
        );
        manifest.seed = seed;
        let mut model = Model::start(manifest, &catalogue()).unwrap();
        let money = step_days(&mut model, 1);
        assert_eq!(money[0], 2, "the state collects exactly T = 2");
        assert!(matches!(money[1], 148 | 149), "seed {seed}: {money:?}");
        assert_eq!(money[1] + money[2], 198);
        twos += i64::from(money[1] == 148);
    }
    assert!(
        (4835..=5165).contains(&twos),
        "first agent paid 2 in {twos} of {periods}"
    );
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

/// Gives each household (in order) a whole-number `hours`.
fn with_hours(mut manifest: Manifest, hours: &[i64]) -> Manifest {
    let mut property = holder_type("household").properties.remove(0);
    property.name = "hours".to_string();
    manifest.entity_types[1].properties.push(property);
    for (group, h) in manifest.initial[1..].iter_mut().zip(hours) {
        group
            .values
            .push(("hours".to_string(), Value::Integer(*h).into()));
    }
    manifest
}

/// One day of `transfers_only` with these changes, from a state of `state_money` and households
/// with these `hours`; returns everyone's money, state first.
fn paid_out(state_money: i64, hours: &[i64], extra: Vec<(String, Value)>) -> Vec<i64> {
    let mut parameters = transfers_only();
    parameters.extend(extra);
    let manifest = fiscal_world_funded(state_money, &vec![0; hours.len()], parameters);
    let mut model = Model::start(with_hours(manifest, hours), &catalogue()).unwrap();
    step_days(&mut model, 1)
}

#[test]
fn only_households_with_hours_at_most_the_limit_are_paid() {
    let own = || vec![text("eligible", "hours"), whole("eligible_at_most", 0)];
    // Two of four households have no worker: they share 100.
    assert_eq!(paid_out(100, &[0, 3, 0, 5], own()), [0, 50, 0, 50, 0]);
    // With a limit of 3, three are eligible: 100 = 34 + 33 + 33 for hours 0, 3, 0 and 5 unpaid.
    let money = paid_out(
        100,
        &[0, 3, 0, 5],
        vec![text("eligible", "hours"), whole("eligible_at_most", 3)],
    );
    assert_eq!((money[0], money[4]), (0, 0));
    assert_eq!(money[1..4].iter().sum::<i64>(), 100);
    assert!(
        money[1..4].iter().all(|m| (33..=34).contains(m)),
        "{money:?}"
    );
}

#[test]
fn the_state_keeps_its_reserve_and_pays_out_the_rest() {
    assert_eq!(
        paid_out(100, &[0, 0], vec![whole("reserve", 30)]),
        [30, 35, 35]
    );
    // A reserve above its money pays nothing.
    assert_eq!(
        paid_out(100, &[0, 0], vec![whole("reserve", 150)]),
        [100, 0, 0]
    );
}

#[test]
fn the_payout_is_capped_at_the_number_of_households_times_at_most() {
    // Three households, 10 each: 30 of 100 goes out.
    assert_eq!(
        paid_out(100, &[0, 0, 0], vec![whole("at_most", 10)]),
        [70, 10, 10, 10]
    );
}

#[test]
fn an_eligible_property_that_is_missing_or_not_a_whole_number_is_refused() {
    let mut mood = holder_type("household").properties.remove(0);
    mood.name = "mood".to_string();
    mood.value_type = ValueType::String;
    mood.default = Value::String(String::new()).into();
    let mood: Property = mood;
    for (name, with_mood) in [("bogus", false), ("mood", true)] {
        let mut parameters = transfers_only();
        parameters.push(text("eligible", name));
        let mut manifest = fiscal_world(&[0, 0], parameters);
        if with_mood {
            manifest.entity_types[1].properties.push(mood.clone());
        }
        match Model::start(manifest, &catalogue()) {
            Err(ManifestError::Install { module, reason }) => {
                assert_eq!(module, "fiscal", "{name}");
                assert!(reason.contains(name), "{name}: {reason}");
            }
            other => panic!("{name}: expected an install refusal, got {:?}", other.err()),
        }
    }
}

/// Five-day periods called `five`; the parameters of `fiscal` are made to use them.
fn five_day(mut manifest: Manifest, extra: Vec<(String, Value)>) -> Manifest {
    manifest.calendar.periods = vec![Period {
        name: "five".to_string(),
        ticks: 5,
    }];
    set_parameter(
        &mut manifest,
        "fiscal",
        "every",
        Value::String("five".into()),
    );
    for (name, value) in extra {
        set_parameter(&mut manifest, "fiscal", &name, value);
    }
    manifest
}

/// Everyone's money after days 5, 10 and 15 of a tax of 10% on two households of 1,000 (only the
/// tax shows) and of a state of 100 paying two households (only the transfer shows).
fn tax_and_transfer_after_5_10_15(extra: &[(String, Value)]) -> [[Vec<i64>; 3]; 2] {
    let run = |manifest: Manifest| {
        let mut model = Model::start(five_day(manifest, extra.to_vec()), &catalogue()).unwrap();
        [(); 3].map(|()| step_days(&mut model, 5))
    };
    [
        run(fiscal_world(&[1_000, 1_000], tax_only(1_000, 0))),
        run(fiscal_world_funded(100, &[0, 0], transfers_only())),
    ]
}

#[test]
fn nothing_happens_before_effective_and_the_first_period_after_it_acts() {
    let [tax, transfer] = tax_and_transfer_after_5_10_15(&[whole("effective", 12)]);
    assert_eq!(tax, [[0, 1_000, 1_000], [0, 1_000, 1_000], [200, 900, 900]]);
    assert_eq!(transfer, [[100, 0, 0], [100, 0, 0], [0, 50, 50]]);
}

#[test]
fn effective_defaults_to_announced_and_announced_to_1() {
    let [tax, transfer] = tax_and_transfer_after_5_10_15(&[]);
    assert_eq!(tax[0], [200, 900, 900]);
    assert_eq!(transfer[0], [0, 50, 50]);
    // Announced 7 and no `effective`: the period ending at 5 is too early, the one at 10 acts.
    let [tax, transfer] = tax_and_transfer_after_5_10_15(&[whole("announced", 7)]);
    assert_eq!(tax[0], [0, 1_000, 1_000]);
    assert_eq!(tax[1], [200, 900, 900]);
    assert_eq!(transfer[0], [100, 0, 0]);
    assert_eq!(transfer[1], [0, 50, 50]);
}

/// Asserts that starting the world is refused by `fiscal` with a reason naming `mentions`.
fn assert_refused(manifest: Manifest, case: &str, mentions: &str) {
    let mut modules = catalogue();
    modules.push(common::money_stub());
    match Model::start(manifest, &modules) {
        Err(ManifestError::Install { module, reason }) => {
            assert_eq!(module, "fiscal", "{case}: {reason}");
            assert!(reason.contains(mentions), "{case}: {reason}");
        }
        other => panic!("{case}: expected an install refusal, got {:?}", other.err()),
    }
}

#[test]
fn effective_before_announced_is_refused() {
    let manifest = fiscal_world(&[0, 0], transfers_only());
    let manifest = five_day(
        manifest,
        vec![whole("announced", 10), whole("effective", 5)],
    );
    assert_refused(manifest, "effective 5, announced 10", "effective");
}

#[test]
fn no_state_or_two_active_states_is_refused() {
    let none = fiscal_world(&[0, 0], transfers_only());
    let mut none = none;
    none.initial.remove(0);
    assert_refused(none, "no state", "state");
    let mut two = fiscal_world(&[0, 0], transfers_only());
    two.initial.insert(0, two.initial[0].clone());
    assert_refused(two, "two states", "state");
}

/// A busy world: eight households with mixed money and hours, a state with 500, a tax of 7% above
/// 100, transfers to those with no hours, a reserve of 50 and a cap of 30 each, every 4 days.
fn busy(seed: u64) -> Manifest {
    let mut parameters = tax_only(700, 100);
    parameters.retain(|(name, _)| name != "at_most");
    parameters.extend([
        text("eligible", "hours"),
        whole("eligible_at_most", 0),
        whole("reserve", 50),
        whole("at_most", 30),
    ]);
    let money = [0, 50, 200, 1_000, 7, 3_000, 0, 120];
    let hours = [0, 3, 0, 5, 0, 2, 1, 0];
    let mut manifest = with_hours(fiscal_world_funded(500, &money, parameters), &hours);
    manifest.calendar.periods = vec![Period {
        name: "month".to_string(),
        ticks: 4,
    }];
    manifest.seed = seed;
    manifest
}

/// Observations of the world at the start and after each of `days` days.
fn history(manifest: &Manifest, days: u64) -> Vec<Vec<String>> {
    let mut model = Model::start(manifest.clone(), &catalogue()).unwrap();
    let mut out = vec![observe(&model)];
    for _ in 0..days {
        model.step().unwrap();
        out.push(observe(&model));
    }
    out
}

#[test]
fn money_is_conserved_and_never_negative_over_100_days_of_taxing_and_paying() {
    let mut model = Model::start(busy(3), &catalogue()).unwrap();
    let total: i64 = everyones_money(model.world()).iter().sum();
    assert_eq!(total, 4_877);
    let mut seen = std::collections::BTreeSet::new();
    for day in 1..=100 {
        model.step().unwrap();
        let money = everyones_money(model.world());
        assert_eq!(money.iter().sum::<i64>(), total, "day {day}");
        assert!(money.iter().all(|m| *m >= 0), "day {day}: {money:?}");
        seen.insert(money);
    }
    assert!(seen.len() > 20, "money should keep moving: {}", seen.len());
}

#[test]
fn the_same_seed_gives_the_same_history_and_another_seed_a_different_one() {
    assert_eq!(history(&busy(3), 100), history(&busy(3), 100));
    assert_ne!(history(&busy(3), 100), history(&busy(4), 100));
}

#[test]
fn a_run_saved_mid_period_and_loaded_matches_an_uninterrupted_one() {
    let manifest = busy(3);
    let expected = history(&manifest, 100);
    let mut model = Model::start(manifest, &catalogue()).unwrap();
    // Day 10 is two days into the period that ends on day 12.
    for _ in 0..10 {
        model.step().unwrap();
    }
    let mut loaded = Model::load(&model.save().unwrap(), &catalogue()).unwrap();
    assert_eq!(observe(&loaded), expected[10], "loaded");
    for (day, state) in expected.iter().enumerate().skip(11) {
        assert_eq!(loaded.step(), Ok(day as u64));
        assert_eq!(&observe(&loaded), state, "day {day}");
    }
}

#[test]
fn paid_naming_the_states_own_type_is_refused() {
    let mut parameters = transfers_only();
    parameters.retain(|(name, _)| name != "paid");
    parameters.push(text("paid", "state"));
    assert_refused(
        fiscal_world_funded(100, &[0, 0], parameters),
        "paid is the state's type",
        "paid",
    );
}

#[test]
fn tax_comes_first_so_the_revenue_is_paid_out_in_the_same_period() {
    // 10% of 1,000 and 3,000 is exactly 100 and 300; the 400 is shared equally, 200 each.
    let mut parameters = tax_only(1_000, 0);
    parameters.retain(|(name, _)| name != "at_most" && name != "every");
    parameters.push(text("every", "day"));
    let manifest = fiscal_world(&[1_000, 3_000], parameters);
    let mut model = Model::start(manifest, &catalogue()).unwrap();
    assert_eq!(step_days(&mut model, 1), [0, 1_100, 2_900]);
}

/// The world with a stub that provides `money` in place of `fixed_money`, which would refuse a
/// bad money property first.
fn without_fixed_money(mut manifest: Manifest) -> Manifest {
    manifest.modules[0] = uses("money_stub");
    manifest
}

#[test]
fn a_state_taxed_or_paid_type_without_whole_number_money_is_refused() {
    let citizen = |money: Option<Property>| {
        let mut entity_type = holder_type("citizen");
        entity_type.properties.clear();
        entity_type.properties.extend(money);
        entity_type
    };
    let words = || {
        let mut property = holder_type("x").properties.remove(0);
        property.value_type = ValueType::String;
        property.default = Value::String(String::new()).into();
        property
    };
    let maybe = || {
        let mut property = holder_type("x").properties.remove(0);
        property.optional = true;
        property
    };
    for role in ["state", "taxed", "paid"] {
        for (case, property) in [
            ("no money", None),
            ("money is words", Some(words())),
            ("money is optional", Some(maybe())),
        ] {
            let mut parameters = transfers_only();
            parameters.retain(|(name, _)| name != role);
            let mut manifest = without_fixed_money(fiscal_world_funded(0, &[], vec![]));
            if role == "state" {
                parameters.push(text(role, "state"));
                manifest.entity_types[0] = {
                    let mut entity_type = citizen(property);
                    entity_type.name = "state".to_string();
                    entity_type
                };
                manifest.initial[0].values.clear();
            } else {
                parameters.push(text(role, "citizen"));
                manifest.entity_types.push(citizen(property));
            }
            manifest.modules[1].parameters = parameters;
            assert_refused(manifest, &format!("{role}: {case}"), "money");
        }
    }
}
