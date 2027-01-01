//! Helpers shared by the test files; each file uses only some of them.
#![allow(dead_code)]

pub mod accounting;
pub mod bank;
pub mod business;
pub mod double_auction;
pub mod employment;
pub mod expectations;
pub mod mean_price;
pub mod monthly;
pub mod planned_shopping;
pub mod planned_spending;
pub mod population;
pub mod pricing;
pub mod search;
pub mod wages;

use econlab_kernel::StepError;
use econlab_kernel::{Change, Process, TransactionError};
use econlab_kernel::{
    EntityId, EntityType, Event, Property, StockFlow, Tick, Value, ValueType, World,
};
use econlab_mechanisms::{catalogue, money_village, village};
use econlab_model::{
    Category, EntityGroup, Interface, Manifest, ManifestError, Model, Module, ModuleUse,
};

pub type Installed = Result<(), Box<dyn std::error::Error>>;

/// One household, created active with these stocks of bread (none if 0).
pub fn household(need: i64, hours: i64, bread: i64) -> EntityGroup {
    EntityGroup {
        entity_type: "household".to_string(),
        count: 1,
        values: [
            ("need", need),
            ("hours", hours),
            ("wanted", 0),
            ("unmet", 0),
        ]
        .map(|(name, value)| (name.to_string(), Value::Integer(value).into()))
        .to_vec(),
        stocks: if bread > 0 {
            vec![("bread".to_string(), bread)]
        } else {
            vec![]
        },
    }
}

/// One bakery holding `bread` (none if 0).
pub fn bakery(bread: i64) -> EntityGroup {
    EntityGroup {
        entity_type: "bakery".to_string(),
        count: 1,
        values: vec![],
        stocks: if bread > 0 {
            vec![("bread".to_string(), bread)]
        } else {
            vec![]
        },
    }
}

/// The village with these entities instead of its own, created in this order.
pub fn village_of(groups: Vec<EntityGroup>) -> Manifest {
    Manifest {
        initial: groups,
        ..village()
    }
}

/// The village with one household per entry of `needs` (offering no labour), then the bakery
/// holding `bread`. Entities are created households first, bakery last.
pub fn village_with(needs: &[i64], bread: i64) -> Manifest {
    let mut groups: Vec<EntityGroup> = needs.iter().map(|need| household(*need, 0, 0)).collect();
    groups.push(bakery(bread));
    village_of(groups)
}

/// Three households wanting 3 each, and one loaf a day: one household's hour makes it.
pub fn one_loaf_a_day() -> Manifest {
    let mut manifest = village_with(&[3, 3, 3], 0);
    manifest.initial[2].values[1].1 = Value::Integer(1).into();
    set_parameter(
        &mut manifest,
        "recipe",
        "labour_per_batch",
        Value::Integer(1),
    );
    set_parameter(&mut manifest, "recipe", "good_per_batch", Value::Integer(1));
    manifest
}

/// Sets (or adds) a parameter of a listed module.
pub fn set_parameter(manifest: &mut Manifest, module: &str, name: &str, value: Value) {
    let used = manifest
        .modules
        .iter_mut()
        .find(|m| m.id == module)
        .unwrap();
    used.parameters.retain(|(known, _)| known != name);
    used.parameters.push((name.to_string(), value));
}

pub fn uses(id: &str) -> ModuleUse {
    ModuleUse {
        id: id.to_string(),
        version: 1,
        parameters: vec![],
    }
}

pub fn interface(name: &str) -> Interface {
    interface_at(name, 1)
}

pub fn interface_at(name: &str, version: u32) -> Interface {
    Interface {
        name: name.to_string(),
        version,
    }
}

/// A test module with nothing declared but what the arguments say.
pub fn module(
    id: &str,
    categories: Vec<Category>,
    provides: Vec<Interface>,
    requires: Vec<Interface>,
    install: fn(&mut econlab_model::Setup<'_>) -> Installed,
) -> Module {
    Module {
        description: Default::default(),
        repeatable: false,
        id: id.to_string(),
        version: 1,
        categories,
        provides,
        requires,
        conflicts: vec![],
        parameters: vec![],
        install,
    }
}

/// A process that runs every day.
pub fn daily(
    name: &str,
    phase: &str,
    run: impl Fn(&mut Tick<'_>) -> Installed + 'static,
) -> Process {
    Process {
        name: name.to_string(),
        phase: phase.to_string(),
        every: "day".to_string(),
        offset: 0,
        run: Box::new(run),
    }
}

/// The event kinds of one tick, in order.
pub fn kinds(events: &[Event], tick: u64) -> Vec<&str> {
    events
        .iter()
        .filter(|event| event.info.tick == tick)
        .map(|event| event.info.kind.as_str())
        .collect()
}

/// Every transfer of bread or labour in the events of this kind and tick, as
/// (from, to, resource, amount), sorted.
pub fn transfers(
    events: &[Event],
    tick: u64,
    kind: &str,
) -> Vec<(EntityId, EntityId, String, i64)> {
    let mut found: Vec<_> = events
        .iter()
        .filter(|event| event.info.tick == tick && event.info.kind == kind)
        .flat_map(|event| event.changes.iter())
        .filter_map(|change| match change {
            Change::Transferred {
                from,
                to,
                resource,
                amount,
            } => Some((*from, *to, resource.clone(), *amount)),
            _ => None,
        })
        .collect();
    found.sort_by_key(|found| (found.0, found.1));
    found
}

/// Ends a transaction, treating one that changed nothing as fine.
pub fn finish(tx: econlab_kernel::Transaction<'_>) -> Installed {
    match tx.commit() {
        Ok(_) | Err(TransactionError::NothingToCommit) => Ok(()),
        Err(refused) => Err(refused.into()),
    }
}

/// The entity that has no `need`: the bakery.
pub fn bakery_id(tick: &Tick<'_>) -> EntityId {
    tick.entity_ids()
        .find(|id| tick.property(*id, "need").is_err())
        .unwrap()
}

fn install_gift(setup: &mut econlab_model::Setup<'_>) -> Installed {
    setup.add_process(daily("gift", "demographics", |tick| {
        if tick.number() == 2 {
            let bakery = bakery_id(tick);
            let mut tx = tick.begin("gift", None, &[], &[])?;
            tx.add(bakery, "bread", 10)?;
            finish(tx)?;
        }
        Ok(())
    }));
    Ok(())
}

/// A module that gives the bakery 10 loaves on day 2.
pub fn gift() -> Module {
    module("gift", vec![], vec![], vec![], install_gift)
}

fn install_nothing(_: &mut econlab_model::Setup<'_>) -> Installed {
    Ok(())
}

/// A module that provides `household_demand` at this version and does nothing.
pub fn demand_stub(version: u32) -> Module {
    module(
        "demand_stub",
        vec![Category::Behavior],
        vec![interface_at("household_demand", version)],
        vec![],
        install_nothing,
    )
}

/// A test module that provides `money` and does nothing.
pub fn money_stub() -> Module {
    module(
        "money_stub",
        vec![Category::Finance],
        vec![interface("money")],
        vec![],
        install_nothing,
    )
}

/// The village with only this module listed, its parameters as the village gives them and an
/// empty world, so that nothing else can be refused first. `administrative_allocation` comes
/// after a stub that provides `household_demand`, so that subsistence is never the refuser.
/// `adjusting_prices` starts from `adjusting_manifest` and is placed likewise.
/// `posted_prices` starts from `money_village()` and comes after that stub and one that
/// provides `money`, so that neither `subsistence` nor `fixed_money` is ever the refuser.
fn alone(module: &str) -> (Manifest, Vec<Module>) {
    let mut manifest = if module == "posted_prices" {
        money_village()
    } else if module == "adjusting_prices" {
        adjusting_manifest((5, 5), 0, &[], &[])
    } else {
        village()
    };
    if module == "random_need" {
        random_need_in_place_of_subsistence(&mut manifest);
    }
    let mut modules = catalogue();
    let listed: Vec<ModuleUse> = manifest
        .modules
        .iter()
        .filter(|used| used.id == module)
        .cloned()
        .collect();
    manifest.modules = listed;
    if module == "administrative_allocation" {
        manifest.modules.insert(0, uses("demand_stub"));
        modules.push(demand_stub(2));
    }
    if module == "posted_prices" || module == "adjusting_prices" {
        manifest.modules.insert(0, uses("money_stub"));
        manifest.modules.insert(0, uses("demand_stub"));
        modules.push(demand_stub(2));
        modules.push(money_stub());
    }
    let used: Vec<Category> = modules
        .iter()
        .filter(|m| manifest.modules.iter().any(|listed| listed.id == m.id))
        .flat_map(|m| m.categories.clone())
        .collect();
    manifest.absent = ALL_CATEGORIES
        .into_iter()
        .filter(|category| !used.contains(category))
        .collect();
    manifest.initial = vec![];
    (manifest, modules)
}

/// `random_need` (variation 1) where the village has `subsistence`, with the `need_today` it writes.
fn random_need_in_place_of_subsistence(manifest: &mut Manifest) {
    let used = manifest
        .modules
        .iter_mut()
        .find(|used| used.id == "subsistence")
        .unwrap();
    used.id = "random_need".to_string();
    used.version = 1;
    used.parameters
        .push(("variation".to_string(), Value::Integer(1)));
    manifest
        .entity_types
        .iter_mut()
        .find(|entity| entity.name == "household")
        .unwrap()
        .properties
        .push(Property {
            name: "need_today".to_string(),
            value_type: ValueType::Integer {
                min: Some(0),
                max: None,
            },
            optional: false,
            default: Value::Integer(0).into(),
            unit: None,
            mutable: true,
        });
}

pub const ALL_CATEGORIES: [Category; 9] = [
    Category::Behavior,
    Category::Information,
    Category::Demographics,
    Category::Production,
    Category::Allocation,
    Category::Finance,
    Category::Ownership,
    Category::Institutions,
    Category::ExternalSector,
];

/// Starts the module alone in the village after `change`, returning why it was refused, if so.
pub fn refusal(module: &str, change: impl FnOnce(&mut Manifest)) -> Option<ManifestError> {
    let (mut manifest, modules) = alone(module);
    change(&mut manifest);
    Model::start(manifest, &modules).err()
}

/// Asserts that `module` refuses to install after `change`, with a message naming `mentions`.
pub fn assert_refused(
    module: &str,
    case: &str,
    change: impl FnOnce(&mut Manifest),
    mentions: &str,
) {
    assert_refused_because(module, case, change, mentions, "");
}

/// Like `assert_refused`, and the message also contains `cause`.
pub fn assert_refused_because(
    module: &str,
    case: &str,
    change: impl FnOnce(&mut Manifest),
    mentions: &str,
    cause: &str,
) {
    match refusal(module, change) {
        Some(ManifestError::Install {
            module: refuser,
            reason,
        }) => {
            assert_eq!(refuser, module, "{module}, {case}: {reason}");
            for word in [mentions, cause] {
                assert!(
                    reason.contains(word),
                    "{module}, {case}: {reason:?} does not mention {word:?}"
                );
            }
        }
        other => panic!("{module}, {case}: expected an install refusal, got {other:?}"),
    }
}

/// Removes a property from an entity type of the manifest.
pub fn without_property(manifest: &mut Manifest, entity_type: &str, property: &str) {
    let entity = manifest
        .entity_types
        .iter_mut()
        .find(|entity| entity.name == entity_type)
        .unwrap();
    entity
        .properties
        .retain(|declared| declared.name != property);
}

/// Changes one property of an entity type of the manifest.
pub fn change_property(
    manifest: &mut Manifest,
    entity_type: &str,
    property: &str,
    change: impl FnOnce(&mut econlab_kernel::Property),
) {
    let entity = manifest
        .entity_types
        .iter_mut()
        .find(|entity| entity.name == entity_type)
        .unwrap();
    let declared = entity
        .properties
        .iter_mut()
        .find(|declared| declared.name == property)
        .unwrap();
    change(declared);
}

/// Ticket 08's table for the village after `day` days: the bakery's bread, nobody's leftovers,
/// no labour held, and the running totals of labour and bread.
pub fn assert_village_day(world: &World, bakery: EntityId, households: &[EntityId], day: i64) {
    assert_eq!(world.stock(bakery, "bread"), Ok(10 * day), "day {day}");
    let mut labour_held = world.stock(bakery, "labour").unwrap();
    for id in households {
        assert_eq!(world.stock(*id, "bread"), Ok(0), "day {day}");
        assert_eq!(world.property(*id, "unmet"), Ok(Value::Integer(0)));
        labour_held += world.stock(*id, "labour").unwrap();
    }
    assert_eq!(labour_held, 0, "day {day}");
    assert_eq!(
        world.stock_flow("labour"),
        Ok(StockFlow {
            inflows: 80 * day,
            outflows: 80 * day
        }),
        "day {day}"
    );
    assert_eq!(
        world.stock_flow("bread"),
        Ok(StockFlow {
            inflows: 40 * day,
            outflows: 30 * day
        }),
        "day {day}"
    );
}

thread_local! {
    /// What `deactivate` switches off on day 1: by position, before and between the two markets.
    pub static INACTIVE: std::cell::RefCell<(Vec<usize>, Vec<usize>)> =
        const { std::cell::RefCell::new((vec![], vec![])) };
}

fn install_labour_supply(setup: &mut econlab_model::Setup<'_>) -> Installed {
    setup.add_process(daily("supply", "demographics", |tick| {
        if tick.number() != 1 {
            return Ok(());
        }
        let ids: Vec<EntityId> = tick.entity_ids().collect();
        let given: Vec<(EntityId, i64)> = ids
            .into_iter()
            .filter_map(|id| match tick.property(id, "hours") {
                Ok(Value::Integer(hours)) if hours > 0 => Some((id, hours)),
                _ => None,
            })
            .collect();
        let mut tx = tick.begin("supply", None, &[], &[])?;
        for (id, hours) in given {
            tx.add(id, "labour", hours)?;
        }
        finish(tx)
    }));
    Ok(())
}

fn install_deactivate(setup: &mut econlab_model::Setup<'_>) -> Installed {
    // `demographics` runs before the labour market (`planning`), `production` between the two.
    for (name, phase, between) in [
        ("early", "demographics", false),
        ("late", "production", true),
    ] {
        setup.add_process(daily(name, phase, move |tick| {
            if tick.number() != 1 {
                return Ok(());
            }
            let ids: Vec<EntityId> = tick.entity_ids().collect();
            let off = INACTIVE.with(|off| {
                let off = off.borrow();
                if between {
                    off.1.clone()
                } else {
                    off.0.clone()
                }
            });
            let mut tx = tick.begin("deactivate", None, &[], &[])?;
            for at in off {
                tx.set_status(ids[at], econlab_kernel::Status::Inactive)?;
            }
            finish(tx)
        }));
    }
    Ok(())
}

/// The catalogue, with stubs that provide `household_demand` and `money` (so that nothing
/// guards the money), and `deactivate`.
pub fn market_modules() -> Vec<Module> {
    let mut modules = catalogue();
    modules.push(demand_stub(2));
    modules.push(money_stub());
    modules.push(module(
        "labour_supply",
        vec![],
        vec![],
        vec![],
        install_labour_supply,
    ));
    modules.push(module(
        "deactivate",
        vec![],
        vec![],
        vec![],
        install_deactivate,
    ));
    modules
}

/// Only `posted_prices` at these prices, in a world of these households (wanted, money, labour
/// made on day 1, in `hours`) then producers (money, bread held), created in this order. Households' `wanted` is
/// set directly, nothing else runs.
pub fn market_manifest(
    wage: i64,
    price: i64,
    seed: u64,
    households: &[(i64, i64, i64)],
    producers: &[(i64, i64)],
) -> Manifest {
    let mut manifest = money_village();
    let mut prices = manifest
        .modules
        .iter()
        .find(|used| used.id == "posted_prices")
        .unwrap()
        .clone();
    prices
        .parameters
        .retain(|(name, _)| name != "wage" && name != "price");
    prices
        .parameters
        .push(("wage".to_string(), Value::Integer(wage)));
    prices
        .parameters
        .push(("price".to_string(), Value::Integer(price)));
    manifest.modules = vec![
        uses("demand_stub"),
        uses("money_stub"),
        prices,
        uses("labour_supply"),
    ];
    manifest.absent = vec![
        Category::Information,
        Category::Demographics,
        Category::Production,
        Category::Ownership,
        Category::Institutions,
        Category::ExternalSector,
    ];
    let stock = |name: &str, amount: i64| {
        if amount > 0 {
            vec![(name.to_string(), amount)]
        } else {
            vec![]
        }
    };
    let whole = |name: &str, value: i64| (name.to_string(), Value::Integer(value).into());
    let mut initial = vec![];
    for (wanted, money, labour) in households {
        initial.push(EntityGroup {
            entity_type: "household".to_string(),
            count: 1,
            values: vec![
                whole("wanted", *wanted),
                whole("money", *money),
                whole("hours", *labour),
            ],
            stocks: vec![],
        });
    }
    for (money, bread) in producers {
        initial.push(EntityGroup {
            entity_type: "bakery".to_string(),
            count: 1,
            values: vec![whole("money", *money)],
            stocks: stock("bread", *bread),
        });
    }
    manifest.initial = initial;
    manifest.seed = seed;
    manifest
}

/// A required, mutable whole number of at least 1: a household's `wage` or a producer's `price`.
fn rate(name: &str) -> Property {
    Property {
        name: name.to_string(),
        value_type: whole(Some(1)),
        optional: false,
        default: Value::Integer(1).into(),
        unit: None,
        mutable: true,
    }
}

/// Like `market_manifest`, with only `adjusting_prices`: households are (wanted, money, hours,
/// wage) and producers (money, bread held, price), created in this order. `changes` are the
/// percentages of `wage_change` and `price_change`.
pub fn adjusting_manifest(
    changes: (i64, i64),
    seed: u64,
    households: &[(i64, i64, i64, i64)],
    producers: &[(i64, i64, i64)],
) -> Manifest {
    let mut manifest = market_manifest(1, 1, seed, &[], &[]);
    let used = manifest
        .modules
        .iter_mut()
        .find(|used| used.id == "posted_prices")
        .unwrap();
    used.id = "adjusting_prices".to_string();
    used.parameters
        .retain(|(name, _)| name != "wage" && name != "price");
    used.parameters.extend([
        ("wage_change".to_string(), Value::Integer(changes.0)),
        ("price_change".to_string(), Value::Integer(changes.1)),
    ]);
    for (entity_type, name) in [("household", "wage"), ("bakery", "price")] {
        manifest
            .entity_types
            .iter_mut()
            .find(|entity| entity.name == entity_type)
            .unwrap()
            .properties
            .push(rate(name));
    }
    let whole = |name: &str, value: i64| (name.to_string(), Value::Integer(value).into());
    let stock = |amount: i64| {
        if amount > 0 {
            vec![("bread".to_string(), amount)]
        } else {
            vec![]
        }
    };
    let mut initial = vec![];
    for (wanted, money, hours, wage) in households {
        initial.push(EntityGroup {
            entity_type: "household".to_string(),
            count: 1,
            values: vec![
                whole("wanted", *wanted),
                whole("money", *money),
                whole("hours", *hours),
                whole("wage", *wage),
            ],
            stocks: vec![],
        });
    }
    for (money, bread, price) in producers {
        initial.push(EntityGroup {
            entity_type: "bakery".to_string(),
            count: 1,
            values: vec![whole("money", *money), whole("price", *price)],
            stocks: stock(*bread),
        });
    }
    manifest.initial = initial;
    manifest
}

/// The money of an entity.
pub fn money_of(world: &World, id: EntityId) -> i64 {
    match world.property(id, "money") {
        Ok(Value::Integer(n)) => n,
        other => panic!("{other:?}"),
    }
}

/// Switches these entities (by position) off on day 1, before and between the two markets.
pub fn deactivating(mut manifest: Manifest, before: &[usize], between: &[usize]) -> Manifest {
    INACTIVE.with(|off| *off.borrow_mut() = (before.to_vec(), between.to_vec()));
    manifest.modules.push(uses("deactivate"));
    manifest
}

// ---- issued_money ----

fn whole(min: Option<i64>) -> ValueType {
    ValueType::Integer { min, max: None }
}

fn counter(name: &str) -> Property {
    Property {
        name: name.to_string(),
        value_type: whole(Some(0)),
        optional: false,
        default: Value::Integer(0).into(),
        unit: None,
        mutable: true,
    }
}

/// The institution's type: a `bank` with the running totals.
pub fn bank_type() -> EntityType {
    EntityType {
        name: "bank".to_string(),
        version: 1,
        properties: vec![counter("issued"), counter("destroyed")],
    }
}

/// A type holding `money`.
pub fn holder_type(name: &str) -> EntityType {
    EntityType {
        name: name.to_string(),
        version: 1,
        properties: vec![counter("money")],
    }
}

/// One bank, whose totals start at 0.
pub fn one_bank() -> EntityGroup {
    EntityGroup {
        entity_type: "bank".to_string(),
        count: 1,
        values: vec![
            ("issued".to_string(), Value::Integer(0).into()),
            ("destroyed".to_string(), Value::Integer(0).into()),
        ],
        stocks: vec![],
    }
}

/// `count` holders of `entity_type`, each starting with `money`.
pub fn holders(entity_type: &str, count: u32, money: i64) -> EntityGroup {
    EntityGroup {
        entity_type: entity_type.to_string(),
        count,
        values: vec![("money".to_string(), Value::Integer(money).into())],
        stocks: vec![],
    }
}

/// The module's parameters: the bank issues `amount` to `holder` every `every`.
pub fn policy(holder: &str, amount: i64, every: &str) -> Vec<(String, Value)> {
    let text = |name: &str, value: &str| (name.to_string(), Value::String(value.to_string()));
    vec![
        text("property", "money"),
        text("issuer", "bank"),
        text("holder", holder),
        ("amount".to_string(), Value::Integer(amount)),
        text("every", every),
    ]
}

/// Only `issued_money`, over a bank and these holders (type `household`).
pub fn world_of(groups: Vec<EntityGroup>, parameters: Vec<(String, Value)>) -> Manifest {
    let mut used = uses("issued_money");
    used.parameters = parameters;
    let mut initial = vec![one_bank()];
    initial.extend(groups);
    Manifest {
        modules: vec![used],
        absent: ALL_CATEGORIES
            .into_iter()
            .filter(|c| !matches!(c, Category::Finance | Category::Institutions))
            .collect(),
        entity_types: vec![bank_type(), holder_type("household")],
        resources: vec![],
        initial,
        ..village()
    }
}

pub fn number(world: &World, id: econlab_kernel::EntityId, name: &str) -> i64 {
    match world.property(id, name) {
        Ok(Value::Integer(n)) => n,
        other => panic!("{other:?}"),
    }
}

/// `money_village()` with a central bank and `issued_money` in place of `fixed_money`: it
/// issues `amount` (or withdraws, if negative) from `holder` every day. The bank is created last.
pub fn issued_village(holder: &str, amount: i64) -> Manifest {
    issuing(money_village(), holder, amount)
}

/// The same for any village that lists `fixed_money` second.
pub fn issuing(mut manifest: Manifest, holder: &str, amount: i64) -> Manifest {
    manifest.modules[1] = ModuleUse {
        id: "issued_money".to_string(),
        version: 1,
        parameters: policy(holder, amount, "day"),
    };
    manifest.entity_types.push(bank_type());
    manifest.initial.push(one_bank());
    manifest
        .absent
        .retain(|category| *category != Category::Institutions);
    manifest
}

/// `money_village()` with `adjusting_prices` (changes of 5) in place of `posted_prices`, the
/// bakery starting with 6000: each household eats `each_eats` loaves a day and starts at this
/// wage, and the bakery at this price.
pub fn adjusting_village(each_eats: i64, wage: i64, price: i64) -> Manifest {
    let mut manifest = money_village();
    let used = manifest
        .modules
        .iter_mut()
        .find(|used| used.id == "posted_prices")
        .unwrap();
    used.id = "adjusting_prices".to_string();
    used.parameters
        .retain(|(name, _)| name != "wage" && name != "price");
    used.parameters.extend([
        ("wage_change".to_string(), Value::Integer(5)),
        ("price_change".to_string(), Value::Integer(5)),
    ]);
    for (entity_type, group, name, start) in [
        ("household", 0, "wage", wage),
        ("bakery", 1, "price", price),
    ] {
        manifest
            .entity_types
            .iter_mut()
            .find(|entity| entity.name == entity_type)
            .unwrap()
            .properties
            .push(rate(name));
        manifest.initial[group]
            .values
            .push((name.to_string(), Value::Integer(start).into()));
    }
    let set = |group: &mut EntityGroup, name: &str, value: i64| {
        group.values.retain(|(known, _)| known != name);
        group
            .values
            .push((name.to_string(), Value::Integer(value).into()));
    };
    set(&mut manifest.initial[0], "need", each_eats);
    set(&mut manifest.initial[1], "money", 6000);
    manifest
}

/// The ids of the entities of one type, in id order.
pub fn of_type(world: &World, entity_type: &str) -> Vec<EntityId> {
    world
        .entity_ids()
        .filter(|id| world.type_name(*id) == Ok(entity_type))
        .collect()
}

// ---- checkpoints ----

pub fn show(v: &Value) -> String {
    match v {
        Value::Float(f) => format!("Float({:016x})", f.to_bits()),
        other => format!("{other:?}"),
    }
}

/// Everything observable about a model, floats by their bits.
pub fn observe(model: &Model) -> Vec<String> {
    let w = model.world();
    let resources: Vec<&str> = model
        .manifest()
        .resources
        .iter()
        .map(|r| r.name.as_str())
        .collect();
    let mut out = vec![
        format!("tick {}", model.tick()),
        format!("{:?}", w.check_stocks()),
        format!("{:?}", model.manifest()),
    ];
    for e in w.entity_ids() {
        let kind = w.type_name(e).unwrap();
        let props: Vec<String> = w
            .entity_type(kind)
            .unwrap()
            .properties
            .iter()
            .map(|p| show(&w.property(e, &p.name).unwrap()))
            .collect();
        let stocks: Vec<String> = resources
            .iter()
            .map(|r| format!("{:?}", w.stock(e, r)))
            .collect();
        out.push(format!(
            "{e:?} {kind} {} {:?} {props:?} {stocks:?}",
            w.created_at(e).unwrap(),
            w.status(e).unwrap(),
        ));
    }
    for r in &resources {
        out.push(format!("{r} {:?}", w.stock_flow(r)));
    }
    out
}

/// Every entity's money, in id order, for the entities whose type has the property `money`.
pub fn everyones_money(world: &World) -> Vec<i64> {
    world
        .entity_ids()
        .filter_map(|id| match world.property(id, "money") {
            Ok(Value::Integer(n)) => Some(n),
            _ => None,
        })
        .collect()
}

/// The property changes of an event, sorted, as (entity, name, before, after).
pub fn property_changes(event: &Event) -> Vec<(EntityId, String, Value, Value)> {
    let mut changes: Vec<_> = event
        .changes
        .iter()
        .map(|change| match change {
            Change::Property {
                entity,
                name,
                before,
                after,
            } => (*entity, name.clone(), before.clone(), after.clone()),
            other => panic!("unexpected change {other:?}"),
        })
        .collect();
    changes.sort_by_key(|c| (c.0, c.1.clone()));
    changes
}

// ---- Running one day of a market world ----

pub struct Day {
    pub model: Model,
    pub ids: Vec<EntityId>,
    pub events: Vec<Event>,
}

impl Day {
    pub fn money(&self, at: usize) -> i64 {
        money_of(self.model.world(), self.ids[at])
    }
    pub fn stock(&self, at: usize, resource: &str) -> i64 {
        self.model.world().stock(self.ids[at], resource).unwrap()
    }
    pub fn count(&self, kind: &str) -> usize {
        self.events.iter().filter(|e| e.info.kind == kind).count()
    }
    /// What each entity (by position) received in the events of this kind.
    pub fn got(&self, kind: &str) -> Vec<i64> {
        let moved = transfers(&self.events, 1, kind);
        self.ids
            .iter()
            .map(|id| moved.iter().filter(|t| t.1 == *id).map(|t| t.3).sum())
            .collect()
    }
    /// What each entity (by position) gave in the events of this kind.
    pub fn gave(&self, kind: &str) -> Vec<i64> {
        let moved = transfers(&self.events, 1, kind);
        self.ids
            .iter()
            .map(|id| moved.iter().filter(|t| t.0 == *id).map(|t| t.3).sum())
            .collect()
    }
}

pub fn run_with(manifest: Manifest, modules: &[Module]) -> Day {
    let mut model = Model::start(manifest, modules).unwrap();
    let ids = model.world().entity_ids().collect();
    model.step().unwrap();
    let events = model.take_events();
    Day { model, ids, events }
}

pub fn run(manifest: Manifest) -> Day {
    run_with(manifest, &market_modules())
}

pub struct Random(pub u64);

impl Random {
    pub fn below(&mut self, n: i64) -> i64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % n as u64) as i64
    }
}

pub fn process_error(model: &mut Model) -> StepError {
    let error = model.step().unwrap_err();
    assert!(
        matches!(error, StepError::Process { tick: 1, .. }),
        "{error:?}"
    );
    assert_eq!(model.step(), Err(error.clone()));
    error
}
