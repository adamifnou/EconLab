//! What the village shows with `business` (ticket 16): growth, shrinking, closing, founding,
//! a stalled village restarting, and a world where `business` changes nothing.

use econlab_kernel::{EntityType, Resource, ResourceNature, Value};
use econlab_mechanisms::{catalogue, money_village};
use econlab_model::{Category, EntityGroup, Manifest, Model, ModuleUse};

mod common;
use common::{adjusting_village, of_type};

const DAYS: i64 = 5 * 365;

struct Terms {
    invest: i64,
    wear: i64,
    founding: i64,
    keep_per_hour: i64,
    capital: i64,
}

/// The ticket's measured parameters: stake 750, close_below 1, hours_per_capital 8,
/// labour_per_capital 40, every day, and a starting bakery of capital 10.
const MEASURED: Terms = Terms {
    invest: 25,
    wear: 100,
    founding: 2_000,
    keep_per_hour: 75,
    capital: 10,
};

/// The village with `business`: the bakery is owned by the first household, a state is the
/// recipient (created last), and the labour market is capped by the bakery's `hiring`.
fn with_business(mut manifest: Manifest, terms: &Terms) -> Manifest {
    let text = |name: &str, value: &str| (name.to_string(), Value::String(value.to_string()));
    let whole = |name: &str, value: i64| (name.to_string(), Value::Integer(value));
    let market = if manifest.modules.iter().any(|m| m.id == "posted_prices") {
        "posted_prices"
    } else {
        "adjusting_prices"
    };
    common::set_parameter(
        &mut manifest,
        market,
        "hiring",
        Value::String("hiring".into()),
    );
    manifest.modules.push(ModuleUse {
        id: "business".to_string(),
        version: 1,
        parameters: vec![
            text("producer", "bakery"),
            text("owner", "household"),
            text("recipient", "state"),
            text("labour", "labour"),
            text("good", "bread"),
            text("capital", "capital"),
            text("money", "money"),
            whole("hours_per_capital", 8),
            whole("labour_per_capital", 40),
            whole("invest", terms.invest),
            whole("wear", terms.wear),
            whole("keep_per_hour", terms.keep_per_hour),
            whole("close_below", 1),
            whole("stake", 750),
            whole("founding", terms.founding),
            text("every", "day"),
        ],
    });
    manifest
        .absent
        .retain(|category| *category != Category::Ownership);
    manifest.resources.push(Resource {
        name: "capital".to_string(),
        unit: "unit".to_string(),
        nature: ResourceNature::Consumable,
        storable: true,
        transformable: true,
        transferable: true,
        location_dependent: false,
    });
    let bakery = manifest
        .entity_types
        .iter_mut()
        .find(|t| t.name == "bakery")
        .unwrap();
    let money = bakery
        .properties
        .iter()
        .find(|p| p.name == "money")
        .unwrap()
        .clone();
    let mut reference = money.clone();
    reference.name = "owner".to_string();
    reference.value_type = econlab_kernel::ValueType::Reference;
    reference.optional = true;
    reference.default = Value::Null;
    let mut hiring = money.clone();
    hiring.name = "hiring".to_string();
    bakery.properties.extend([reference, hiring]);
    manifest.entity_types.push(EntityType {
        name: "state".to_string(),
        version: 1,
        properties: vec![money],
    });
    let bakery = manifest
        .initial
        .iter_mut()
        .find(|g| g.entity_type == "bakery")
        .unwrap();
    bakery.values.push((
        "owner".to_string(),
        Value::Reference(common::population::id(0)),
    ));
    bakery.stocks.push(("capital".to_string(), terms.capital));
    manifest.initial.push(EntityGroup {
        entity_type: "state".to_string(),
        count: 1,
        values: vec![whole("money", 0)],
        stocks: vec![],
    });
    manifest
}

/// Ticket 14's village, each household eating `each_eats`, with a new business's price at 150.
fn adjusting_with_business(each_eats: i64, seed: u64) -> Manifest {
    let mut manifest = with_business(adjusting_village(each_eats, 75, 150), &MEASURED);
    let bakery = manifest
        .entity_types
        .iter_mut()
        .find(|t| t.name == "bakery")
        .unwrap();
    bakery
        .properties
        .iter_mut()
        .find(|p| p.name == "price")
        .unwrap()
        .default = Value::Integer(150);
    manifest.seed = seed;
    manifest
}

/// What happened in each day of a run: the number of events of each kind.
fn run(manifest: Manifest, days: i64) -> Vec<std::collections::BTreeMap<String, usize>> {
    let mut model = Model::start(manifest, &catalogue()).unwrap();
    (0..days)
        .map(|_| {
            model.step().unwrap();
            let mut today = std::collections::BTreeMap::new();
            for event in model.take_events() {
                *today.entry(event.info.kind).or_insert(0) += 1;
            }
            today
        })
        .collect()
}

fn total(days: &[std::collections::BTreeMap<String, usize>], kind: &str) -> usize {
    days.iter()
        .map(|day| day.get(kind).copied().unwrap_or(0))
        .sum()
}

/// Whether anything was produced in the last 30 days.
fn producing(days: &[std::collections::BTreeMap<String, usize>]) -> bool {
    total(&days[days.len() - 30..], "produce") > 0
}

#[test]
fn row_1_every_seed_has_a_founding_a_growth_a_shrink_and_a_closing() {
    // Shrinking is observed as a `wear` event, growth as a `build`.
    for seed in 1..=5 {
        let days = run(adjusting_with_business(5, seed), DAYS);
        let seen: Vec<_> = ["found", "build", "wear", "close"]
            .iter()
            .map(|kind| total(&days, kind))
            .collect();
        assert!(
            seen.iter().all(|n| *n >= 1),
            "seed {seed}: found, build, wear, close {seen:?}"
        );
    }
}

#[test]
fn row_2_business_restarts_a_village_that_stops_for_good() {
    // Each eats 4. Of the seeds 1 to 10 that stop for good without `business`, at least 9
    // are producing in their last 30 days with it.
    let (mut stopped, mut restarted) = (0, 0);
    for seed in 1..=10 {
        let mut alone = adjusting_village(4, 75, 150);
        alone.seed = seed;
        if producing(&run(alone, DAYS)) {
            continue;
        }
        stopped += 1;
        restarted += usize::from(producing(&run(adjusting_with_business(4, seed), DAYS)));
    }
    assert!(
        stopped >= 9,
        "only {stopped} of 10 seeds stop without business"
    );
    assert!(
        restarted >= 9,
        "{restarted} of {stopped} stalled seeds are producing again"
    );
}

#[test]
fn row_3_business_that_cannot_act_changes_nothing_in_a_year() {
    let terms = Terms {
        invest: 0,
        wear: 0,
        founding: 0,
        keep_per_hour: 1,
        capital: 20,
    };
    for seed in 1..=3 {
        let mut plain = money_village();
        plain.seed = seed;
        let mut with = with_business(plain.clone(), &terms);
        with.seed = seed;
        let (mut plain, mut with) = (
            Model::start(plain, &catalogue()).unwrap(),
            Model::start(with, &catalogue()).unwrap(),
        );
        let ids: Vec<_> = of_type(plain.world(), "household")
            .into_iter()
            .chain(of_type(plain.world(), "bakery"))
            .collect();
        for day in 1..=365 {
            plain.step().unwrap();
            with.step().unwrap();
            let (a, b) = (plain.world(), with.world());
            for id in &ids {
                let label = format!("seed {seed}, day {day}, {id:?}");
                for property in ["money", "wanted", "unmet"] {
                    assert_eq!(
                        a.property(*id, property),
                        b.property(*id, property),
                        "{label} {property}"
                    );
                }
                for resource in ["bread", "labour"] {
                    assert_eq!(
                        a.stock(*id, resource),
                        b.stock(*id, resource),
                        "{label} {resource}"
                    );
                }
            }
        }
    }
}
