//! The benchmark scenario: a village with every Phase 2 mechanism running.
//!
//! Issued money, adjusting prices, population and business, over the Phase 1 modules they need.
//! Built only from the public manifest types and `econlab_mechanisms::money_village`.
//!
//! | Parameter | Value |
//! |---|---|
//! | seed | `SEED` |
//! | households | one per person, one adult each, all born 25 years before day 0 |
//! | age rows (from, births, deaths, need, hours) | `AGE_ROWS`; births and deaths are per 100,000 per year |
//! | bread eaten per household per day | `EACH_EATS` |
//! | starting wage, starting price | `WAGE`, `PRICE` |
//! | bank issues to the bakery | `ISSUED_PER_DAY` a day |
//! | business | `BUSINESS`; `PEOPLE_PER_BAKERY`, `BAKERY_CAPITAL`, `BAKERY_MONEY` for the starting bakeries |

use econlab_kernel::{EntityType, Period, Property, Resource, ResourceNature, Value, ValueType};
use econlab_mechanisms::money_village;
use econlab_model::{Category, EntityGroup, GroupValue, Manifest, ModuleUse, Spread};

pub const SEED: u64 = 18;
pub const EACH_EATS: i64 = 3;
pub const WAGE: i64 = 75;
pub const PRICE: i64 = 150;
pub const ISSUED_PER_DAY: i64 = 10;
/// Ticks in a year, and the unit of the age table.
pub const YEAR: i64 = 360;
/// Born this long before day 0, so everyone starts as a 25-year-old adult.
const BORN: i64 = -25 * YEAR;
/// `(from age, births, deaths, need, hours)`: children, adults, the old. Chances are per
/// 100,000 a year. Births do not match deaths (each newborn has about 0.58 children); the
/// population only looks level over 50 years because everyone starts at 25.
pub const AGE_ROWS: [(i64, i64, i64, i64, i64); 3] = [
    (0, 0, 200, 2, 0),
    (20, 1500, 500, 3, 8),
    (65, 0, 6_000, 2, 0),
];
/// `(invest, wear, founding, keep_per_hour)` of the business module. Founding is low so that
/// churn stays cheap in ended entities.
pub const BUSINESS: (i64, i64, i64, i64) = (25, 100, 100, 75);
/// Hours of work one unit of capital supports a day (the business module's `hours_per_capital`).
pub const HOURS_PER_CAPITAL: i64 = 8;
pub const LABOUR_PER_CAPITAL: i64 = 40;
/// How far each adjustment moves a wage or a price.
pub const WAGE_CHANGE: i64 = 5;
pub const PRICE_CHANGE: i64 = 5;
pub const STAKE: i64 = 750;
pub const CLOSE_BELOW: i64 = 1;

/// Each starting bakery's capital: 8 hours a unit, 6 hours feed a person's 3 loaves, so 3/4 a
/// person, and one bakery serves `PEOPLE_PER_BAKERY` people.
pub const BAKERY_CAPITAL: i64 = 75;
/// Each starting bakery's money: one day's payroll at the starting wage.
pub const BAKERY_MONEY: i64 = BAKERY_CAPITAL * HOURS_PER_CAPITAL * WAGE;
/// One starting bakery per this many people, and at least one.
pub const PEOPLE_PER_BAKERY: usize = 100;

fn text(name: &str, value: &str) -> (String, Value) {
    (name.to_string(), Value::String(value.to_string()))
}

fn whole(name: &str, value: i64) -> (String, Value) {
    (name.to_string(), Value::Integer(value))
}

fn property(name: &str, min: Option<i64>, mutable: bool) -> Property {
    Property {
        name: name.to_string(),
        value_type: ValueType::Integer { min, max: None },
        optional: false,
        default: Value::Integer(min.unwrap_or(0)).into(),
        unit: None,
        mutable,
    }
}

fn plain((name, value): (String, Value)) -> (String, GroupValue) {
    (name, value.into())
}

fn group(entity_type: &str, values: Vec<(String, Value)>) -> EntityGroup {
    EntityGroup {
        entity_type: entity_type.to_string(),
        count: 1,
        values: values.into_iter().map(plain).collect(),
        stocks: vec![],
    }
}

fn entity_type<'a>(manifest: &'a mut Manifest, name: &str) -> &'a mut EntityType {
    manifest
        .entity_types
        .iter_mut()
        .find(|t| t.name == name)
        .expect("the village has this type")
}

fn module<'a>(manifest: &'a mut Manifest, id: &str) -> &'a mut ModuleUse {
    manifest
        .modules
        .iter_mut()
        .find(|m| m.id == id)
        .expect("the village uses this module")
}

/// `money_village()` with `adjusting_prices` in place of `posted_prices`, and `issued_money`
/// in place of `fixed_money` with a central bank.
fn money(households: u32) -> Manifest {
    let mut manifest = money_village();
    let prices = module(&mut manifest, "posted_prices");
    prices.id = "adjusting_prices".to_string();
    prices
        .parameters
        .retain(|(name, _)| name != "wage" && name != "price");
    prices.parameters.extend([
        whole("wage_change", WAGE_CHANGE),
        whole("price_change", PRICE_CHANGE),
        text("hiring", "hiring"),
    ]);
    for (type_name, group_at, name, start) in [
        ("household", 0, "wage", WAGE),
        ("bakery", 1, "price", PRICE),
    ] {
        entity_type(&mut manifest, type_name)
            .properties
            .push(property(name, Some(1), true));
        manifest.initial[group_at]
            .values
            .push(plain(whole(name, start)));
    }
    let set = |group: &mut EntityGroup, name: &str, value: i64| {
        group.values.retain(|(known, _)| known != name);
        group.values.push(plain(whole(name, value)));
    };
    set(&mut manifest.initial[0], "need", EACH_EATS);
    set(&mut manifest.initial[1], "money", BAKERY_MONEY);
    manifest.initial[0].count = households;

    *module(&mut manifest, "fixed_money") = ModuleUse {
        id: "issued_money".to_string(),
        version: 1,
        parameters: vec![
            text("property", "money"),
            text("issuer", "bank"),
            text("holder", "bakery"),
            whole("amount", ISSUED_PER_DAY),
            text("every", "day"),
        ],
    };
    manifest.entity_types.push(EntityType {
        name: "bank".to_string(),
        version: 1,
        properties: vec![
            property("issued", Some(0), true),
            property("destroyed", Some(0), true),
        ],
    });
    manifest.initial.push(group(
        "bank",
        vec![whole("issued", 0), whole("destroyed", 0)],
    ));
    manifest
        .absent
        .retain(|category| *category != Category::Institutions);
    manifest
}

/// Adds `business`: the first household owns the bakery, a state is the recipient.
fn with_business(manifest: &mut Manifest, people: usize) {
    let (invest, wear, founding, keep_per_hour) = BUSINESS;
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
            whole("hours_per_capital", HOURS_PER_CAPITAL),
            whole("labour_per_capital", LABOUR_PER_CAPITAL),
            whole("invest", invest),
            whole("wear", wear),
            whole("keep_per_hour", keep_per_hour),
            whole("close_below", CLOSE_BELOW),
            whole("stake", STAKE),
            whole("founding", founding),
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
    let bakery = entity_type(manifest, "bakery");
    let money = property("money", Some(0), true);
    let mut owner = money.clone();
    owner.name = "owner".to_string();
    owner.value_type = ValueType::Reference;
    owner.optional = true;
    owner.default = Value::Null.into();
    bakery
        .properties
        .extend([owner, property("hiring", Some(0), true)]);
    // One bakery per `PEOPLE_PER_BAKERY` people, the k-th owned by household k.
    let at = manifest
        .initial
        .iter()
        .position(|g| g.entity_type == "bakery")
        .expect("the village has a bakery");
    let bakeries = (people / PEOPLE_PER_BAKERY).max(1);
    let bakery = &mut manifest.initial[at];
    bakery.count = bakeries as u32;
    bakery.stocks.push(("capital".to_string(), BAKERY_CAPITAL));
    bakery.values.push(household_spread("owner", bakeries));
}

/// A property whose references cycle over the first `over` households.
fn household_spread(name: &str, over: usize) -> (String, GroupValue) {
    let spread = Spread {
        entity_type: "household".to_string(),
        first: 0,
        over: over as u64,
    };
    (name.to_string(), GroupValue::Spread(spread))
}

/// Adds `population` over the households, the age table, and the recipient of the estates
/// (the same `state` the business uses).
fn with_population(manifest: &mut Manifest, people: usize) {
    manifest
        .absent
        .retain(|category| *category != Category::Demographics);
    manifest
        .calendar
        .periods
        .extend([("month", 30), ("year", 360)].map(|(name, ticks)| Period {
            name: name.to_string(),
            ticks,
        }));
    for property in &mut entity_type(manifest, "household").properties {
        if property.name == "need" || property.name == "hours" {
            property.mutable = true;
        }
    }
    let table = ["from", "births", "deaths", "need", "hours"];
    let table_property = |name: &str| {
        let mut table = property(name, Some(0), false);
        if name == "births" || name == "deaths" {
            table.value_type = ValueType::Integer {
                min: Some(0),
                max: Some(100_000),
            };
        }
        table
    };
    let reference = |name: &str| Property {
        name: name.to_string(),
        value_type: ValueType::Reference,
        optional: true,
        default: Value::Null.into(),
        unit: None,
        mutable: true,
    };
    let mut born = property("born", None, false);
    born.value_type = ValueType::Integer {
        min: None,
        max: None,
    };
    manifest.entity_types.extend([
        EntityType {
            name: "ages".to_string(),
            version: 1,
            properties: table.map(table_property).to_vec(),
        },
        EntityType {
            name: "person".to_string(),
            version: 1,
            properties: vec![born, reference("home"), reference("parent")],
        },
    ]);
    for (from, births, deaths, need, hours) in AGE_ROWS {
        manifest.initial.push(group(
            "ages",
            vec![
                whole("from", from),
                whole("births", births),
                whole("deaths", deaths),
                whole("need", need),
                whole("hours", hours),
            ],
        ));
    }
    let mut persons = group("person", vec![whole("born", BORN)]);
    persons.count = people as u32;
    persons.values.push(household_spread("home", people));
    manifest.initial.push(persons);
    manifest.modules.push(ModuleUse {
        id: "population".to_string(),
        version: 1,
        parameters: vec![
            text("person", "person"),
            text("household", "household"),
            text("ages", "ages"),
            text("recipient", "state"),
            text("good", "bread"),
            text("year", "year"),
            text("every", "day"),
            whole("adult_age", 20),
            text("money", "money"),
        ],
    });
}

/// The benchmark village: `people` adults, one to a household, with a bakery, a bank, a state,
/// issued money, adjusting prices, population and business. The seed is fixed.
pub fn growth_village(people: usize) -> Manifest {
    let mut manifest = money(u32::try_from(people).expect("a village of fewer than 2^32 people"));
    with_business(&mut manifest, people);
    // The state: it receives what the business and the population pass on. Created after the bank.
    manifest.entity_types.push(EntityType {
        name: "state".to_string(),
        version: 1,
        properties: vec![property("money", Some(0), true)],
    });
    manifest
        .initial
        .push(group("state", vec![whole("money", 0)]));
    with_population(&mut manifest, people);
    manifest.seed = SEED;
    manifest
}

/// `growth_village` with `accounting` checking every tick: money over every holder of it, the
/// bank as issuer, no claims, and the bakeries' capital valued at business's labour need and the
/// households' lowest wage.
pub fn growth_village_with_accounting(people: usize) -> Manifest {
    let mut manifest = growth_village(people);
    let phase = manifest
        .phases
        .last()
        .expect("the village has phases")
        .clone();
    manifest.modules.push(ModuleUse {
        id: "accounting".to_string(),
        version: 1,
        parameters: vec![
            text("property", "money"),
            text("holder", "household,bakery,state"),
            text("issuer", "bank"),
            ("claim".to_string(), Value::Null),
            text("capital", "capital"),
            whole("labour_per_capital", LABOUR_PER_CAPITAL),
            text("worker", "household"),
            text("wage", "wage"),
            text("labour", "labour"),
            text("phase", &phase),
        ],
    });
    manifest
        .absent
        .retain(|category| *category != Category::Finance);
    manifest
}

/// What the state pays into the lender at the start, and the lender's capital.
pub const LENDER_CAPITAL: i64 = 25_000;

/// `growth_village_with_accounting` with a `lender` owned by the state: it lends to bakeries
/// before the labour market (listed before `adjusting_prices`) and is serviced before `business`
/// in `settlement`. The state starts with `LENDER_CAPITAL` money (issued by the bank at install,
/// where the village's state starts with 0) and pays it in at once. The lender's parameters are exogenous: a year of `YEAR` days, 5% a year, 8% capital,
/// 25% repaid a month, half the collateral's value, and `per` equal to `BUSINESS`'s `keep_per_hour`
/// so no borrowed money is paid out as dividends.
pub fn growth_village_with_bank(people: usize) -> Manifest {
    let mut manifest = growth_village_with_accounting(people);
    let reference = |name: &str| Property {
        optional: true,
        default: Value::Null.into(),
        value_type: ValueType::Reference,
        ..property(name, None, true)
    };
    let claim_whole = [
        "principal",
        "rate_bp",
        "accrued_since",
        "remainder",
        "arrears",
        "pledged",
    ];
    // Where the bank records each bakery's request (starts 0 by default).
    entity_type(&mut manifest, "bakery")
        .properties
        .push(property("asked", Some(0), true));
    manifest.entity_types.extend([
        EntityType {
            name: "lender".to_string(),
            version: 1,
            properties: vec![
                property("issued", Some(0), true),
                property("destroyed", Some(0), true),
                reference("owner"),
            ],
        },
        EntityType {
            name: "loan".to_string(),
            version: 1,
            properties: [reference("creditor"), reference("debtor")]
                .into_iter()
                .chain(claim_whole.map(|name| property(name, Some(0), true)))
                .collect(),
        },
    ]);
    let state = manifest
        .initial
        .iter_mut()
        .find(|g| g.entity_type == "state")
        .expect("the village has a state");
    state.values.retain(|(name, _)| name != "money");
    state.values.push(plain(whole("money", LENDER_CAPITAL)));
    let state = manifest
        .initial
        .iter()
        .position(|g| g.entity_type == "state")
        .expect("the village has a state");
    let first = manifest.initial[..state]
        .iter()
        .map(|g| u64::from(g.count))
        .sum::<u64>();
    let mut lender = group("lender", vec![whole("issued", 0), whole("destroyed", 0)]);
    lender.values.push((
        "owner".to_string(),
        GroupValue::Spread(Spread {
            entity_type: "state".to_string(),
            first,
            over: 1,
        }),
    ));
    manifest.initial.push(lender);
    let issuer = || text("issuer", "bank,lender");
    for used in &mut manifest.modules {
        let parameters = &mut used.parameters;
        match used.id.as_str() {
            "issued_money" => {
                parameters.retain(|(name, _)| name != "issuer");
                parameters.push(issuer());
            }
            "accounting" => {
                parameters.retain(|(name, _)| name != "issuer" && name != "claim");
                parameters.extend([issuer(), text("claim", "loan"), text("bank", "lender")]);
            }
            "business" => parameters.push(text("claim", "loan")),
            _ => {}
        }
    }
    let (_, _, _, keep_per_hour) = BUSINESS;
    let bank = ModuleUse {
        id: "bank".to_string(),
        version: 1,
        parameters: vec![
            text("money", "money"),
            text("bank", "lender"),
            text("claim", "loan"),
            text("borrower", "bakery"),
            text("wants", "hiring"),
            text("asked", "asked"),
            whole("per", keep_per_hour),
            whole("year", YEAR),
            whole("rate_bp", 500),
            whole("capital_bp", 800),
            whole("minimum_capital", LENDER_CAPITAL),
            whole("repay_bp", 2500),
            whole("capital", LENDER_CAPITAL),
            text("every", "month"),
            text("lend_phase", "planning"),
            text("service_phase", "settlement"),
            text("collateral", "capital"),
            whole("ltv_bp", 5000),
            whole("labour_per_capital", LABOUR_PER_CAPITAL),
            text("worker", "household"),
            text("wage", "wage"),
        ],
    };
    let before = manifest
        .modules
        .iter()
        .position(|m| m.id == "adjusting_prices")
        .expect("the village has adjusting_prices");
    manifest.modules.insert(before, bank);
    manifest
}
