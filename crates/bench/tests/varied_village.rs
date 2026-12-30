//! `examples/varied-village.json`: the growth village whose households and bakeries differ
//! through their own properties. It runs a year passing the growth village's daily checks, and
//! its agents really differ.

use std::collections::BTreeSet;

use econlab_kernel::{DefaultValue, EntityId, Value, World};
use econlab_mechanisms::catalogue;
use econlab_model::{GroupValue, Manifest, Model};

fn whole(world: &World, id: EntityId, property: &str) -> i64 {
    match world.property(id, property) {
        Ok(Value::Integer(n)) => n,
        other => panic!("{property} of {id:?} is {other:?}"),
    }
}

fn total(world: &World, entity_type: &str, property: &str) -> i64 {
    world
        .living(entity_type)
        .map(|id| whole(world, id, property))
        .sum()
}

fn distinct(world: &World, entity_type: &str, property: &str) -> BTreeSet<i64> {
    world
        .living(entity_type)
        .map(|id| whole(world, id, property))
        .collect()
}

#[test]
fn the_varied_village_runs_a_year_with_agents_that_differ() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../examples/varied-village.json"
    );
    let text = std::fs::read_to_string(path).unwrap();
    let manifest = Manifest::from_text(&text).unwrap();
    assert_eq!(
        manifest.to_text(),
        text,
        "the file is not in canonical form"
    );

    let mut model = Model::start(manifest, &catalogue()).unwrap();
    let people = model.world().living("person").count();
    assert_eq!(people, 1_000);

    // Starting draws differ from agent to agent and stay inside their ranges.
    let world = model.world();
    assert_eq!(
        distinct(world, "household", "need_swing"),
        BTreeSet::from([0, 1, 2])
    );
    assert_eq!(
        distinct(world, "household", "reserve_own"),
        (0..=6).collect::<BTreeSet<_>>()
    );
    assert_eq!(
        distinct(world, "household", "wage_change_own"),
        (1..=10).collect::<BTreeSet<_>>()
    );
    assert!(distinct(world, "bakery", "price_change_own").len() > 1);

    for day in 1..=360 {
        model
            .step()
            .unwrap_or_else(|error| panic!("day {day}: {error}"));
        model.take_events();
        let world = model.world();
        assert!(
            world.living("bakery").count() > 0,
            "day {day}: no open bakery"
        );
        let living = world.living("person").count();
        assert!(
            (people / 2..=people + people / 2).contains(&living),
            "day {day}: {living} people"
        );
        let money = total(world, "household", "money") + total(world, "bakery", "money");
        assert!(money > 0, "day {day}: no money circulating");
        if day > 10 {
            let (need, unmet) = (
                total(world, "household", "need_today"),
                total(world, "household", "unmet"),
            );
            assert!(unmet < need, "day {day}: unmet {unmet} of need {need}");
        }
    }

    let world = model.world();
    assert!(
        distinct(world, "bakery", "price").len() > 1,
        "all prices equal"
    );
    assert!(
        distinct(world, "household", "wage").len() > 1,
        "all wages equal"
    );
    assert!(
        distinct(world, "household", "need_today").len() > 1,
        "all needs equal"
    );
}

/// Normal quantile for a two-sided 0.01 / 8 level. The test makes 8 checks (mean and variance of
/// 4 settings), so each is held to 0.01 / 8 (Bonferroni) to keep the whole test at about 99%.
const Z: f64 = 3.23;

/// The `low` and `high` of the starting group's `Between` for each ranged setting of the type.
fn group_ranges(manifest: &Manifest, entity_type: &str) -> Vec<(String, i64, i64)> {
    let mut ranges = vec![];
    for group in manifest
        .initial
        .iter()
        .filter(|g| g.entity_type == entity_type)
    {
        for (name, value) in &group.values {
            if let GroupValue::Between(range) = value {
                ranges.push((name.clone(), range.low, range.high));
            }
        }
    }
    ranges
}

#[test]
fn after_30_years_the_ranged_settings_still_look_like_draws_from_their_declared_range() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../examples/varied-village.json"
    );
    let manifest = Manifest::from_text(&std::fs::read_to_string(path).unwrap()).unwrap();

    // Each setting the starting groups draw is also a ranged default on its type, same range.
    let mut settings = vec![];
    for entity_type in ["household", "bakery"] {
        let ranges = group_ranges(&manifest, entity_type);
        assert!(!ranges.is_empty(), "{entity_type}: no group Between");
        let kind = manifest
            .entity_types
            .iter()
            .find(|kind| kind.name == entity_type)
            .unwrap();
        for (name, low, high) in ranges {
            let property = kind.properties.iter().find(|p| p.name == name).unwrap();
            assert_eq!(
                property.default,
                DefaultValue::Between { low, high },
                "{entity_type}.{name}"
            );
            settings.push((entity_type, name, low, high));
        }
    }

    let mut model = Model::start(manifest, &catalogue()).unwrap();
    let (_, error) = model.step_days(30 * 360);
    assert_eq!(error, None);

    let world = model.world();
    for (entity_type, name, low, high) in settings {
        // Living agents only: if survival ever depends on these traits (selection) or they are
        // inherited (ADR 0012), a failure here may be real emergent selection, not a bug.
        let sample: Vec<f64> = world
            .living(entity_type)
            .map(|id| whole(world, id, &name) as f64)
            .collect();
        let n = sample.len() as f64;
        assert!(n > 1.0, "{entity_type}.{name}: {n} living");

        // A discrete uniform on low..=high has m values.
        let m = (high - low + 1) as f64;
        // Its mean is the middle of the range.
        let mean = (low + high) as f64 / 2.0;
        // Its variance is (m^2 - 1) / 12.
        let variance = (m * m - 1.0) / 12.0;
        // Its fourth central moment is (m^2 - 1)(3m^2 - 7) / 240.
        let fourth = (m * m - 1.0) * (3.0 * m * m - 7.0) / 240.0;

        // The sample mean has standard error sqrt(variance / n); the interval is +-Z of it.
        let mean_slack = Z * (variance / n).sqrt();
        // The unbiased sample variance has exact variance (mu4 - sigma^4) / n + 2 sigma^4 / (n (n - 1));
        // the interval is +-Z standard errors.
        let variance_slack = Z
            * ((fourth - variance * variance) / n + 2.0 * variance * variance / (n * (n - 1.0)))
                .sqrt();

        let sample_mean = sample.iter().sum::<f64>() / n;
        // The unbiased sample variance divides by n - 1.
        let sample_variance = sample
            .iter()
            .map(|x| (x - sample_mean).powi(2))
            .sum::<f64>()
            / (n - 1.0);

        assert!(
            (sample_mean - mean).abs() <= mean_slack,
            "{entity_type}.{name}: mean {sample_mean} outside {mean} +- {mean_slack}"
        );
        assert!(
            (sample_variance - variance).abs() <= variance_slack,
            "{entity_type}.{name}: variance {sample_variance} outside {variance} +- {variance_slack}"
        );
    }
}

/// A module's parameter, by name.
fn parameter(manifest: &Manifest, module: &str, name: &str) -> Option<Value> {
    let module = manifest.modules.iter().find(|m| m.id == module)?;
    module
        .parameters
        .iter()
        .find(|(key, _)| key == name)
        .map(|(_, value)| value.clone())
}

#[test]
fn households_spend_from_a_plan_and_bakeries_open_at_the_market_price_and_close_when_idle() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../examples/varied-village.json"
    );
    let manifest = Manifest::from_text(&std::fs::read_to_string(path).unwrap()).unwrap();

    let planner = parameter(&manifest, "planned_spending", "plan")
        .expect("planned_spending is not installed with a plan property");
    assert_eq!(
        parameter(&manifest, "random_need", "plan"),
        Some(planner),
        "random_need reads a different plan property"
    );
    assert!(parameter(&manifest, "random_need", "fixed_plan").is_some());
    assert!(parameter(&manifest, "random_need", "plan_period").is_some());
    assert_eq!(
        parameter(&manifest, "random_need", "reserve"),
        Some(Value::Integer(0))
    );

    let text = |name: &str| Value::String(name.to_string());
    for (name, value) in [("alpha_num", 9), ("alpha_den", 10)] {
        assert_eq!(
            parameter(&manifest, "planned_spending", name),
            Some(Value::Integer(value)),
            "planned_spending {name}"
        );
    }
    for (name, value) in [
        ("entry_price", text("mean_price")),
        ("worker", text("household")),
        ("wage", text("wage")),
        ("idle", text("idle")),
        ("idle_days", Value::Integer(30)),
    ] {
        assert_eq!(
            parameter(&manifest, "business", name),
            Some(value),
            "business {name}"
        );
    }
    let bakery = manifest
        .entity_types
        .iter()
        .find(|kind| kind.name == "bakery")
        .unwrap();
    assert!(
        bakery.properties.iter().any(|p| p.name == "idle"),
        "bakery has no idle property"
    );
    let household = manifest
        .initial
        .iter()
        .find(|group| group.entity_type == "household")
        .unwrap();
    assert!(
        household
            .values
            .contains(&("money".to_string(), Value::Integer(22_257).into())),
        "household starting money is not 22,257"
    );
}

#[test]
fn over_a_year_money_changes_only_by_what_the_bank_records_and_goods_balance_their_flows() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../examples/varied-village.json"
    );
    let manifest = Manifest::from_text(&std::fs::read_to_string(path).unwrap()).unwrap();
    let mut model = Model::start(manifest, &catalogue()).unwrap();

    let money = |world: &World| {
        ["household", "bakery", "state"]
            .iter()
            .map(|kind| total(world, kind, "money"))
            .sum::<i64>()
    };
    let bank = model.world().living("bank").next().unwrap();
    let created = |world: &World| whole(world, bank, "issued") - whole(world, bank, "destroyed");
    let start = money(model.world()) - created(model.world());

    for day in 1..=360 {
        model
            .step()
            .unwrap_or_else(|error| panic!("day {day}: {error}"));
        model.take_events();
        let world = model.world();
        assert_eq!(
            money(world),
            start + created(world),
            "day {day}: money is not the start plus what the bank issued less destroyed"
        );
        assert_eq!(world.check_stocks(), Ok(()), "day {day}");
        for good in ["bread", "capital"] {
            let held: i64 = ["household", "bakery", "state"]
                .iter()
                .flat_map(|kind| world.living(kind))
                .map(|id| world.stock(id, good).unwrap())
                .sum();
            let flow = world.stock_flow(good).unwrap();
            assert_eq!(
                held,
                flow.inflows - flow.outflows,
                "day {day}: {good} held is not inflows less outflows"
            );
        }
    }

    let world = model.world();
    assert!(created(world) > 0, "the bank never issued money");
    for good in ["bread", "capital"] {
        assert!(
            world.stock_flow(good).unwrap().outflows > 0,
            "{good} never flowed"
        );
    }
}
