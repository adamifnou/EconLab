//! A month's first tick runs the modules in Lengnick's order: firms set prices and the search
//! runs, then `mean_price` and `planned_spending` plan on them (ticket 83).

use econlab_kernel::{EntityType, Property, Value, ValueType};
use econlab_mechanisms::catalogue;
use econlab_model::{Category, EntityGroup, Manifest, Model, ModuleUse};

mod common;
use common::expectations::whole;
use common::planned_shopping::world;
use common::population::id;
use common::wages::text;
use common::{number, uses};

fn with(id: &str, parameters: Vec<(String, Value)>) -> ModuleUse {
    let mut module = uses(id);
    module.parameters = parameters;
    module
}

fn add_properties(manifest: &mut Manifest, entity: &str, names: &[&str]) {
    let kind = manifest
        .entity_types
        .iter_mut()
        .find(|kind| kind.name == entity)
        .unwrap();
    for name in names {
        kind.properties.push(whole(name, None));
    }
}

fn snapshot(entity: &str, from: &str, to: &str) -> ModuleUse {
    with(
        "snapshot",
        vec![
            text("type", entity),
            text("from", from),
            text("to", to),
            text("every", "month"),
            text("at", "start"),
        ],
    )
}

/// `mean_price` over the household's linked sellers, then `planned_spending`, each at a month's
/// start; `phase` is `mean_price`'s.
fn mean_and_spending(phase: &str) -> [ModuleUse; 2] {
    let mut mean = vec![
        text("agent", "worker"),
        text("seller", "firm"),
        text("price", "price"),
        text("mean", "mean"),
        text("every", "month"),
        text("at", "start"),
        text("link", "link"),
    ];
    mean.push(text("phase", phase));
    let spending = vec![
        text("agent", "worker"),
        text("money", "money"),
        text("price", "mean"),
        text("plan", "plan"),
        text("unpriced", "unpriced"),
        text("every", "month"),
        text("at", "start"),
        ("alpha_num".to_string(), Value::Integer(9)),
        ("alpha_den".to_string(), Value::Integer(10)),
        ("price_unit".to_string(), Value::Integer(1)),
        ("plan_unit".to_string(), Value::Integer(1)),
    ];
    [with("mean_price", mean), with("planned_spending", spending)]
}

/// The order Lengnick plans in, as the ticket's Goal lists it, with `mean_price` in `planning`
/// and `planned_shopping` (taken from `world(true)`) as the search and the goods market.
fn goal_order() -> Manifest {
    let mut manifest = world(true);
    manifest.absent.retain(|c| *c != Category::Information);
    add_properties(
        &mut manifest,
        "firm",
        &[
            "demand",
            "target",
            "full_periods",
            "old_price",
            "old_vacancies",
        ],
    );
    add_properties(
        &mut manifest,
        "worker",
        &[
            "observed",
            "expected",
            "carry",
            "reservation_wage",
            "mean",
            "unpriced",
        ],
    );
    let worker = manifest
        .entity_types
        .iter_mut()
        .find(|kind| kind.name == "worker")
        .unwrap();
    worker.properties.push(whole("speed", Some(100)));
    let mut old_employer = worker
        .properties
        .iter()
        .find(|property| property.name == "employer")
        .unwrap()
        .clone();
    old_employer.name = "old_employer".to_string();
    worker.properties.push(old_employer);
    let take = |manifest: &mut Manifest, id: &str| {
        let at = manifest.modules.iter().position(|m| m.id == id).unwrap();
        manifest.modules.remove(at)
    };
    let (fixed, employment, recipe, mut shopping) = (
        take(&mut manifest, "fixed_money"),
        take(&mut manifest, "employment"),
        take(&mut manifest, "recipe"),
        take(&mut manifest, "planned_shopping"),
    );
    shopping.parameters.retain(|(name, _)| name != "plan_scale");
    shopping
        .parameters
        .push(("plan_scale".to_string(), Value::Integer(65_536)));
    let expectations = with(
        "adaptive_expectations",
        vec![
            text("agent", "worker"),
            text("observed", "observed"),
            text("expected", "expected"),
            text("carry", "carry"),
            text("speed", "speed"),
            text("every", "month"),
            text("at", "start"),
        ],
    );
    let pricing = with(
        "inventory_pricing",
        vec![
            text("worker", "worker"),
            text("firm", "firm"),
            text("good", "bread"),
            text("demand", "demand"),
            text("target", "target"),
            text("every", "month"),
            text("at", "start"),
            ("lower_band_ppm".to_string(), Value::Integer(250_000)),
            ("upper_band_ppm".to_string(), Value::Integer(1_000_000)),
            ("lower_bound_ppm".to_string(), Value::Integer(1_025_000)),
            ("upper_bound_ppm".to_string(), Value::Integer(1_150_000)),
            ("output".to_string(), Value::Integer(63_000)),
            ("raise_ppm".to_string(), Value::Integer(0)),
            ("cut_ppm".to_string(), Value::Integer(0)),
        ],
    );
    let wages = with(
        "vacancy_wage",
        vec![
            text("firm", "firm"),
            text("every", "month"),
            text("at", "start"),
            ("delta_ppm".to_string(), Value::Integer(100_000)),
            ("gamma".to_string(), Value::Integer(100)),
        ],
    );
    let search = with(
        "job_search",
        vec![
            text("worker", "worker"),
            text("firm", "firm"),
            text("every", "month"),
            text("at", "start"),
            ("sample".to_string(), Value::Integer(1)),
        ],
    );
    let [mean, spending] = mean_and_spending("planning");
    manifest.modules = vec![
        fixed,
        expectations,
        wages,
        snapshot("firm", "price", "old_price"),
        pricing,
        snapshot("firm", "vacancies", "old_vacancies"),
        snapshot("worker", "employer", "old_employer"),
        shopping,
        search,
        employment,
        mean,
        spending,
        recipe,
    ];
    manifest
}

/// The kernel runs phases first, so `production` (recipe) comes before `allocation` (the goods
/// market), whatever the manifest order; the rest is the Goal's list.
#[test]
fn processes_are_reported_in_the_order_of_the_goals_list_with_mean_price_in_planning() {
    let mut model = Model::start(goal_order(), &catalogue()).unwrap();
    assert_eq!(model.step_days(1).1, None);
    let shown: Vec<String> = model
        .processes()
        .into_iter()
        .map(|(phase, name)| format!("{phase}/{name}"))
        .collect();
    assert_eq!(
        shown,
        [
            "information/adaptive_expectations/update",
            "information/inventory_pricing/inventory_pricing_refresh",
            "planning/vacancy_wage/vacancy_wage",
            "planning/snapshot/firm_old_price",
            "planning/inventory_pricing/inventory_pricing",
            "planning/snapshot/firm_old_vacancies",
            "planning/snapshot/worker_old_employer",
            "planning/planned_shopping/search",
            "planning/job_search/job_search",
            "planning/employment/work",
            "planning/mean_price/mean_price",
            "planning/planned_spending/planned_spending",
            "production/recipe/produce",
            "allocation/planned_shopping/goods",
            "settlement/employment/pay",
        ]
    );
}

/// Sets seller A's (entity 0) price to 102 and seller B's (entity 3) to 98 on the first tick, in
/// `planning`: the fixture that stands for `inventory_pricing`'s raise and cut, whose steps are
/// random draws.
fn install_pricer(setup: &mut econlab_model::Setup<'_>) -> common::Installed {
    setup.add_process(common::daily("pricer", "planning", |tick| {
        if tick.number() == 1 {
            let mut tx = tick.begin("pricer", None, &[], &[])?;
            tx.set_property(id(0), "price", Value::Integer(102))?;
            tx.set_property(id(3), "price", Value::Integer(98))?;
            common::finish(tx)?;
        }
        Ok(())
    }));
    Ok(())
}

/// The economist's example: household 1 (money 9,800) linked only to seller A; A and B ask 100.
fn worked_example(phase: &str) -> Manifest {
    let mut manifest = world(true);
    manifest.absent.retain(|c| *c != Category::Information);
    add_properties(&mut manifest, "worker", &["mean", "unpriced"]);
    for (name, value) in &mut manifest.initial[0].values {
        if name == "price" {
            *value = Value::Integer(100).into();
        }
    }
    for (name, value) in &mut manifest.initial[1].values {
        if name == "money" {
            *value = Value::Integer(9_800).into();
        }
    }
    let seller_b = manifest.initial[0].clone();
    manifest.initial.push(seller_b);
    let at = manifest
        .modules
        .iter()
        .position(|m| m.id == "planned_shopping")
        .unwrap();
    let [mean, spending] = mean_and_spending(phase);
    manifest.modules.splice(at + 1..at + 1, [mean, spending]);
    manifest.modules.insert(at, uses("pricer"));
    let shopping = manifest
        .modules
        .iter_mut()
        .find(|m| m.id == "planned_shopping")
        .unwrap();
    shopping.parameters.retain(|(name, _)| name != "plan_scale");
    shopping.parameters.extend([
        text("search_period", "month"),
        ("price_search_ppm".to_string(), Value::Integer(1_000_000)),
        ("switch_percent".to_string(), Value::Integer(1)),
        ("plan_scale".to_string(), Value::Integer(65_536)),
    ]);
    manifest
}

fn run_worked_example(phase: &str) -> (i64, i64) {
    let mut modules = catalogue();
    modules.push(common::module(
        "pricer",
        vec![],
        vec![],
        vec![],
        install_pricer,
    ));
    let mut model = Model::start(worked_example(phase), &modules).unwrap();
    assert_eq!(model.step_days(1).1, None);
    let world = model.world();
    // The household moved to B, the only seller it is linked to now.
    assert_eq!(
        world.property(id(2), "seller").unwrap(),
        Value::Reference(id(3))
    );
    (number(world, id(1), "mean"), number(world, id(1), "plan"))
}

#[test]
fn a_household_plans_on_the_mean_of_this_months_prices_and_its_new_seller() {
    let near = |plan: i64, goods: f64| {
        let expected = goods.powf(0.9) * 65_536.0;
        (plan as f64 - expected).abs() <= expected * 1e-9 + 1.0
    };
    let (mean, plan) = run_worked_example("planning");
    // B asks 98, so z = 9,800 / 98 = 100 goods and the plan is 100^0.9 goods at scale 65,536.
    assert_eq!(mean, 98);
    assert!(near(plan, 100.0), "plan {plan}");
    // In `information` the household plans on last month's price: mean 100, z = 98.
    let (mean, plan) = run_worked_example("information");
    assert_eq!(mean, 100);
    assert!(near(plan, 98.0), "plan {plan}");
}

fn reference(name: &str) -> Property {
    Property {
        name: name.to_string(),
        value_type: ValueType::Reference,
        optional: true,
        default: Value::Null.into(),
        unit: None,
        mutable: true,
    }
}

/// Five firms (entities 0 to 4: two short of stock so they raise, two long so they cut, one
/// inside the band) run the real `inventory_pricing`, with raises up to 20% and cuts up to 10%
/// drawn at random. Four households (entities 5 to 8), each linked (by link entities) to the
/// firms in `KNOWN`, run `mean_price` in `phase` at the month's start. Nothing after
/// `inventory_pricing` changes a price, so the prices after planning are those in the world
/// after the tick (no snapshot is needed).
const KNOWN: [&[u64]; 4] = [&[0, 1], &[2, 3, 4], &[0, 2, 4], &[1]];
const START: [(i64, i64); 5] = [(1, 100), (1, 105), (1_000, 110), (1_000, 104), (100, 100)];

fn priced(seed: u64, phase: &str) -> Manifest {
    let firms: Vec<_> = START
        .iter()
        .map(|(inventory, price)| common::pricing::Firm {
            inventory: *inventory,
            price: *price,
        })
        .collect();
    let mut manifest = common::pricing::world_with_workers(&firms, &[0, 2, 3, 1]);
    manifest.seed = seed;
    manifest.absent.retain(|c| *c != Category::Information);
    add_properties(&mut manifest, "worker", &["mean"]);
    manifest.entity_types.push(EntityType {
        name: "link".to_string(),
        version: 1,
        properties: vec![reference("buyer"), reference("seller")],
    });
    for (household, sellers) in KNOWN.iter().enumerate() {
        for seller in *sellers {
            manifest.initial.push(EntityGroup {
                entity_type: "link".to_string(),
                count: 1,
                values: vec![
                    (
                        "buyer".to_string(),
                        Value::Reference(id(5 + household as u64)).into(),
                    ),
                    ("seller".to_string(), Value::Reference(id(*seller)).into()),
                ],
                stocks: vec![],
            });
        }
    }
    for (name, ppm) in [("raise_ppm", 200_000), ("cut_ppm", 100_000)] {
        common::set_parameter(
            &mut manifest,
            "inventory_pricing",
            name,
            Value::Integer(ppm),
        );
    }
    let [mean, _] = mean_and_spending(phase);
    manifest.modules.push(mean);
    manifest
}

/// The mean of `prices` to the nearest whole number, ties to the even one.
fn rounded_mean(prices: &[i64]) -> i64 {
    let (sum, count) = (prices.iter().sum::<i64>(), prices.len() as i64);
    let (low, rest) = (sum / count, sum % count);
    low + i64::from(2 * rest > count || (2 * rest == count && low % 2 == 1))
}

/// The households, over every seed, whose mean is not that of their sellers' prices after the
/// tick, as (seed, household, prices, got, expected).
fn means_after_a_tick(phase: &str) -> Vec<(u64, usize, Vec<i64>, i64, i64)> {
    let mut mismatches = vec![];
    for seed in 1..=6 {
        let mut model = Model::start(priced(seed, phase), &catalogue()).unwrap();
        assert_eq!(model.step_days(1).1, None);
        let world = model.world();
        let prices: Vec<i64> = (0..5).map(|f| number(world, id(f), "price")).collect();
        assert!(
            prices.iter().zip(START).any(|(now, (_, was))| *now != was),
            "seed {seed}: no price moved on tick 1"
        );
        for (household, sellers) in KNOWN.iter().enumerate() {
            let known: Vec<i64> = sellers.iter().map(|s| prices[*s as usize]).collect();
            let (got, expected) = (
                number(world, id(5 + household as u64), "mean"),
                rounded_mean(&known),
            );
            if got != expected {
                mismatches.push((seed, household, prices.clone(), got, expected));
            }
        }
    }
    mismatches
}

#[test]
fn each_households_mean_is_that_of_its_sellers_prices_after_this_months_pricing_draws() {
    let planning = means_after_a_tick("planning");
    assert!(
        planning.is_empty(),
        "(seed, household, prices, got, expected): {planning:?}"
    );
    // Planned in `information`, the means are those of the prices before this month's draws.
    assert!(!means_after_a_tick("information").is_empty());
}
