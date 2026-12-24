//! Worlds for the wage, fiscal and payout modules, shared by those tests and the event-kind guard.

use econlab_kernel::{Period, Value};
use econlab_mechanisms::village;
use econlab_model::{Category, EntityGroup, Manifest};

use super::employment::{MONTH, Worker, employment_manifest};
use super::population::id;
use super::{ALL_CATEGORIES, holder_type, holders, uses};

pub const WAGE: i64 = 1_000_000;
pub const DELTA_PPM: i64 = 100_000;
pub const FIRMS_WITH_VACANCY: u32 = 5;

pub fn text(name: &str, value: &str) -> (String, Value) {
    (name.to_string(), Value::String(value.to_string()))
}

pub fn whole(name: &str, value: i64) -> (String, Value) {
    (name.to_string(), Value::Integer(value))
}

/// The parameters of `fiscal` for a tax of `tax` basis points above `exempt`, paid monthly, with
/// transfers off (`at_most` 0), so that only the tax shows.
pub fn tax_only(tax: i64, exempt: i64) -> Vec<(String, Value)> {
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
pub fn fiscal_world(households: &[i64], parameters: Vec<(String, Value)>) -> Manifest {
    fiscal_world_funded(0, households, parameters)
}

/// Like `fiscal_world`, with the state starting with `state_money` (counted in the money supply).
pub fn fiscal_world_funded(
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

/// Firm 0 (wage `wage`, money 1000) and worker 1 (reservation wage `omega`, linked to the firm
/// if `employed`), with `reservation_wage` cutting by `cut_pct` percent each month.
pub fn reservation_wage_world(wage: i64, omega: i64, cut_pct: i64, employed: bool) -> Manifest {
    let worker = Worker {
        hours: 8,
        employer: employed.then_some(0),
    };
    let mut manifest = employment_manifest(wage, 1_000, &[worker]);
    let kind = manifest
        .entity_types
        .iter_mut()
        .find(|t| t.name == "worker")
        .unwrap();
    let mut property = kind.properties[0].clone();
    property.name = "reservation_wage".to_string();
    kind.properties.push(property);
    manifest.initial[1]
        .values
        .push(("reservation_wage".to_string(), Value::Integer(omega).into()));
    let mut module = uses("reservation_wage");
    module.parameters = vec![
        ("worker".to_string(), Value::String("worker".to_string())),
        ("every".to_string(), Value::String("month".to_string())),
        ("cut_pct".to_string(), Value::Integer(cut_pct)),
    ];
    manifest.modules.push(module);
    manifest
}

/// Firm 0 has no vacancy; firms 1 to 5 each have one. All pay `WAGE` and run `vacancy_wage`
/// monthly with δ = 10% and γ = 100, so no cut happens within the run.
pub fn world() -> Manifest {
    world_with(100, 1)
}

/// The same world with this γ, and this many vacancies at each of firms 1 to 5.
pub fn world_with(gamma: i64, vacancies: i64) -> Manifest {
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
            ("vacancies".to_string(), Value::Integer(vacancies).into()),
        ],
        stocks: vec![],
    });
    let mut module = uses("vacancy_wage");
    module.parameters = vec![
        ("firm".to_string(), Value::String("firm".to_string())),
        ("every".to_string(), Value::String("month".to_string())),
        ("at".to_string(), Value::String("start".to_string())),
        ("delta_ppm".to_string(), Value::Integer(DELTA_PPM)),
        ("gamma".to_string(), Value::Integer(gamma)),
    ];
    manifest.modules.push(module);
    manifest
}

/// Firm 0 (wage 60) with workers 1 and 2, and the firms of `extra` (wage, money) each with one
/// worker, after the others. Workers start with `held` money (those of the extra firms with 0).
/// `payout` has a 10% buffer.
pub fn payout_world(firm_money: i64, held: [i64; 2], extra: &[(i64, i64)], seed: u64) -> Manifest {
    let workers = [1, 2].map(|_| Worker {
        hours: 8,
        employer: Some(0),
    });
    let mut manifest = employment_manifest(60, firm_money, &workers);
    manifest.seed = seed;
    for (group, money) in [(1, held[0]), (2, held[1])] {
        manifest.initial[group]
            .values
            .push(("money".to_string(), Value::Integer(money).into()));
    }
    let worker = manifest.initial[1].clone();
    let firm = manifest.initial[0].clone();
    for (wage, money) in extra {
        let boss = manifest.initial.len() as u64;
        let mut group: EntityGroup = firm.clone();
        group.values = vec![
            ("money".to_string(), Value::Integer(*money).into()),
            ("wage".to_string(), Value::Integer(*wage).into()),
        ];
        manifest.initial.push(group);
        let mut hand = worker.clone();
        hand.values
            .retain(|(name, _)| name != "employer" && name != "money");
        hand.values
            .push(("employer".to_string(), Value::Reference(id(boss)).into()));
        manifest.initial.push(hand);
    }
    let mut payout = uses("payout");
    payout.parameters = vec![
        ("holder".to_string(), Value::String("worker".to_string())),
        ("firm".to_string(), Value::String("firm".to_string())),
        ("money".to_string(), Value::String("money".to_string())),
        ("every".to_string(), Value::String("month".to_string())),
        ("buffer_ppm".to_string(), Value::Integer(100_000)),
    ];
    manifest.modules.push(payout);
    manifest
}
