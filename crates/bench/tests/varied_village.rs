//! `examples/varied-village.json`: the growth village whose households and bakeries differ
//! through their own properties. It runs a year passing the growth village's daily checks, and
//! its agents really differ.

use std::collections::BTreeSet;

use econlab_kernel::{Change, DefaultValue, EntityId, Value, World};
use econlab_mechanisms::catalogue;
use econlab_model::{EntityGroup, GroupValue, Manifest, Model, Spread};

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

    let purpose = manifest.purpose.as_deref().unwrap_or_default();
    for derivation in ["22,257", "90^(1/0.9)"] {
        assert!(
            purpose.contains(derivation),
            "purpose does not explain the starting money ({derivation} missing): {purpose:?}"
        );
    }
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
    assert_eq!(
        parameter(&manifest, "random_need", "plan_period"),
        Some(text("month"))
    );
    assert_eq!(
        parameter(&manifest, "random_need", "plan_scale"),
        Some(Value::Integer(65_536))
    );
    assert_eq!(
        parameter(&manifest, "planned_spending", "every"),
        parameter(&manifest, "random_need", "plan_period"),
        "the plan is made on a different period from the one it is spent over"
    );
    assert_eq!(
        parameter(&manifest, "mean_price", "mean"),
        Some(text("mean_price"))
    );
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

/// Per seed: error, wage spread at day 360, and the day-361 price measures.
#[derive(Default)]
struct Seed {
    error: Option<String>,
    one_wage_or_low: bool,
    expected: Vec<i64>,
    market: Vec<i64>,
}

fn run_seed(seed: u64) -> Seed {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../examples/varied-village.json"
    );
    let mut manifest = Manifest::from_text(&std::fs::read_to_string(path).unwrap()).unwrap();
    manifest.seed = seed;
    let mut model = Model::start(manifest, &catalogue()).unwrap();
    let mut out = Seed::default();
    // Tick 361 is the first of month 13 (months are 30 ticks, `mean_price` runs at `start`, offset
    // 1, so on ticks 1, 31, ... 361), so after 361 steps the means include month 13's prices.
    for day in 1..=361 {
        if let Err(error) = model.step() {
            out.error = Some(format!("day {day}: {error}"));
            return out;
        }
        let events = model.take_events();
        let world = model.world();
        if day == 360 {
            let wages: Vec<i64> = world
                .living("household")
                .map(|id| whole(world, id, "wage"))
                .collect();
            let distinct = wages.iter().collect::<BTreeSet<_>>().len();
            let median = econlab_bench::lower_middle(&wages);
            out.one_wage_or_low = distinct == 1 || median.is_some_and(|m| m <= 5);
        }
        if day == 361 {
            out.expected = world
                .living("household")
                .map(|id| whole(world, id, "mean_price"))
                .collect();
            // A bakery sold if bread moved from it that day.
            let sellers: BTreeSet<EntityId> = events
                .iter()
                .flat_map(|event| &event.changes)
                .filter_map(|change| match change {
                    econlab_kernel::Change::Transferred { from, resource, .. }
                        if resource == "bread" =>
                    {
                        Some(*from)
                    }
                    _ => None,
                })
                .collect();
            out.market = world
                .living("bakery")
                .filter(|id| sellers.contains(id))
                .map(|id| whole(world, id, "price"))
                .collect();
        }
    }
    out
}

#[test]
fn twenty_seeds_run_a_year_with_varied_wages_and_expectations_in_the_market_band() {
    let results: Vec<(u64, Seed)> = (1..=20).map(|seed| (seed, run_seed(seed))).collect();

    let errors: Vec<_> = results
        .iter()
        .filter_map(|(seed, r)| r.error.as_ref().map(|e| format!("seed {seed}: {e}")))
        .collect();
    assert!(errors.is_empty(), "runs stopped: {errors:?}");
    let flat: Vec<u64> = results
        .iter()
        .filter(|(_, r)| r.one_wage_or_low)
        .map(|(seed, _)| *seed)
        .collect();
    assert!(
        flat.len() < 2,
        "one wage or median wage <= 5 at day 360: seeds {flat:?}"
    );
    let outside: Vec<String> = results
        .iter()
        .filter(|(_, r)| !econlab_bench::expectation_in_band(&r.expected, &r.market))
        .map(|(seed, r)| {
            let positive: Vec<i64> = r.expected.iter().copied().filter(|&x| x > 0).collect();
            format!(
                "seed {seed}: expected median {:?}, market median {:?}",
                econlab_bench::lower_middle(&positive),
                econlab_bench::lower_middle(&r.market)
            )
        })
        .collect();
    assert!(
        outside.is_empty(),
        "expectations outside the band: {outside:?}"
    );
}

#[test]
fn households_created_during_a_year_start_with_a_wage_like_the_others() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../examples/varied-village.json"
    );
    let mut manifest = Manifest::from_text(&std::fs::read_to_string(path).unwrap()).unwrap();
    // Ten persons born 7195 days ago turn 20 (7200 days) within five days. Each joins one of the
    // first ten households, so that home holds two adults and the newcomer leaves to found one.
    manifest.initial.push(EntityGroup {
        entity_type: "person".to_string(),
        count: 10,
        values: vec![
            ("born".to_string(), GroupValue::Plain(Value::Integer(-7195))),
            (
                "home".to_string(),
                GroupValue::Spread(Spread {
                    entity_type: "household".to_string(),
                    first: 0,
                    over: 10,
                }),
            ),
        ],
        stocks: vec![],
    });

    let mut model = Model::start(manifest, &catalogue()).unwrap();
    model.take_events();

    let mut households = 0;
    for day in 1..=360 {
        model
            .step()
            .unwrap_or_else(|error| panic!("day {day}: {error}"));
        let events = model.take_events();
        let changes: Vec<&Change> = events.iter().flat_map(|e| &e.changes).collect();
        for change in &changes {
            let Change::Created { entity } = change else {
                continue;
            };
            if model.world().type_name(*entity).unwrap() != "household" {
                continue;
            }
            let first = changes.iter().find_map(|c| match c {
                Change::Property {
                    entity: e,
                    name,
                    before: Value::Integer(before),
                    ..
                } if e == entity && name == "wage" => Some(*before),
                _ => None,
            });
            let start = first.unwrap_or_else(|| whole(model.world(), *entity, "wage"));
            assert!(
                (60..=90).contains(&start),
                "day {day}: new wage of {entity:?} starts at {start}, not in 60..=90"
            );
            households += 1;
        }
    }
    assert!(households > 0, "no household created");
}
