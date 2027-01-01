//! Balance sheets: who holds what, row by row, and the economy as the total of net worths.

use std::error::Error;

use std::collections::{BTreeMap, BTreeSet};

use econlab_kernel::{Change, EntityId, Event, Invariant, Status, Value, ValueType, World};
use econlab_model::{Category, Description, Model, Module};

use crate::{
    Failure, OVERFLOW, business::lowest_wage, check, daily, integer, optional_text,
    optional_text_parameter, text, text_parameter, whole, whole_parameter,
};

/// One kind of holding across the economy.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    pub name: String,
    /// What each entity holds, in identifier order; zero cells left out.
    pub cells: Vec<(EntityId, i64)>,
    pub total: i64,
    /// Rows that need not sum to 0.
    pub exempt: bool,
}

/// The economy's rows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sheet {
    pub rows: Vec<Row>,
}

impl Sheet {
    /// What the entity holds across every row.
    pub fn net_worth(&self, id: EntityId) -> i64 {
        let sum: i128 = (self.rows.iter().flat_map(|row| &row.cells))
            .filter(|(entity, _)| *entity == id)
            .map(|(_, amount)| i128::from(*amount))
            .sum();
        i64::try_from(sum).expect("`sheet` checked that net worths fit")
    }

    /// The sum of every entity's net worth.
    pub fn economy(&self) -> i64 {
        let sum: i128 = self.rows.iter().map(|row| i128::from(row.total)).sum();
        i64::try_from(sum).expect("`sheet` checked that the economy fits")
    }

    /// Every net worth and the economy fit a whole number, so the readers above cannot fail.
    fn fits(&self) -> Result<(), Failure> {
        let mut worth: BTreeMap<EntityId, i128> = BTreeMap::new();
        for (id, amount) in self.rows.iter().flat_map(|row| &row.cells) {
            *worth.entry(*id).or_default() += i128::from(*amount);
        }
        let economy: i128 = self.rows.iter().map(|row| i128::from(row.total)).sum();
        let all = worth.values().copied().chain([economy]);
        match all.into_iter().all(|sum| i64::try_from(sum).is_ok()) {
            true => Ok(()),
            false => Err(OVERFLOW.into()),
        }
    }
}

/// A whole-number parameter that may be left null.
fn null_whole(name: &str) -> econlab_model::Parameter {
    econlab_model::Parameter {
        default: Some(Value::Null),
        ..whole_parameter(name, 1, None)
    }
}

pub(crate) fn module() -> Module {
    Module {
        id: "accounting".to_string(),
        version: 1,
        categories: vec![Category::Finance],
        provides: vec![],
        requires: vec![],
        conflicts: vec![],
        parameters: vec![
            text_parameter("property"),
            text_parameter("holder"),
            optional_text_parameter("issuer"),
            optional_text_parameter("bank"),
            optional_text_parameter("claim"),
            optional_text_parameter("capital"),
            null_whole("labour_per_capital"),
            optional_text_parameter("worker"),
            optional_text_parameter("wage"),
            optional_text_parameter("labour"),
            text_parameter("phase"),
        ],
        description: Description {
            inputs: "The money property and its holder types, and optionally the issuer types (a comma-separated list), the `bank` (one of the issuers), the claim type, the capital resource with its labour need and the worker's wage and labour properties.".to_string(),
            outputs: "Flows by event kind, with each entity's saving and the revaluation of its real assets, and a balance sheet read on demand and checked at the end of each tick, with a real assets row last: a money row with one cell per holder and, with an issuer, its liability (with a `bank`, the bank's liability as deposits and the other issuers' as a derived `reserves` row held by the bank), and a claims row with each creditor's principal and each debtor's debt.".to_string(),
            constraints: "Reading changes nothing. The check keeps no state between ticks. Holdings are whole numbers added with checked arithmetic. Processes or declarative rules that run after `check` in the last phase are not flow-checked in that tick.".to_string(),
            information: "Sees every holder's money.".to_string(),
            randomness: "None.".to_string(),
            failure: "At the end of each tick a row that should sum to 0 but does not stops the run with an error naming the row and so does an event kind whose flows do not net to 0. A change that leaves a claim without an existing creditor or debtor, or with a negative whole number, or that ends a claim, its creditor or its debtor while its `principal` or `arrears` is above 0 (going inactive is allowed), is refused, which stops the run with an error naming the claim. Refuses to install if `phase` is not the manifest's last phase, if an issuer type is listed twice, if the `bank` is not listed in `issuer`, or if, with a capital resource, the labour resource, the worker type or its wage is missing or the labour need is not a whole number, or if the issuer type lacks `issued` or `destroyed`, or the claim type is missing or lacks `creditor`, `debtor` or `principal`. A sum that overflows is an error. Whatever runs after `check` in the last phase is not checked until the next tick.".to_string(),
            rule: "The money row holds each living holder's money and, with an issuer, takes issued less destroyed from each living issuer, so it sums to 0; without one it is exempt from that. With several issuers each living issuer's liability is taken. With a `bank`, its liability shows as deposits, and the other issuers' liabilities show as `reserves`, held by the bank; both are derived and nothing is stored. With a claim type, the claims row gives each living claim's principal to its creditor and takes it from its debtor, so it sums to 0. With a capital resource, the real assets row (exempt from summing to 0) values each holder's capital units at the labour needed per unit times the lowest wage asked by an active worker holding labour; with no such worker it is 0. Other goods count 0. `revaluation` is every change in the value of real assets, in price and in volume (capital bought, produced or worn), so `saving` here is net lending (Godley-Lavoie S - I); splitting price from volume waits for a model that moves capital. An entity created during a tick enters the flows at its creation value of money, as a flow of the creating event's kind. An entity's net worth is the sum of its cells.".to_string(),
            source: "EconLab design; ADR 0015.".to_string(),
            concepts: vec![],
        },
        repeatable: false,
        install: |setup| {
            let phase = text(setup, "phase")?;
            if setup.phases().last() != Some(&phase) {
                return Err(format!("phase {phase} is not the last phase").into());
            }
            if let Some(bank) = optional_text(setup, "bank")
                && !optional_text(setup, "issuer").is_some_and(|l| l.split(',').any(|k| k == bank))
            {
                return Err(format!("bank {bank} must be listed in issuer").into());
            }
            let listed = optional_text(setup, "issuer");
            let issuers: Vec<&str> = listed.as_deref().map_or(vec![], |l| l.split(',').collect());
            for (at, issuer) in issuers.iter().enumerate() {
                if issuers[..at].contains(issuer) {
                    return Err(format!("issuer type {issuer} is listed twice").into());
                }
                check::entity_type(setup.world(), issuer, &["issued", "destroyed"], &[])?;
            }
            if let Some(capital) = optional_text(setup, "capital") {
                let (worker, wage) = (text(setup, "worker")?, text(setup, "wage")?);
                let labour = text(setup, "labour")?;
                whole(setup, "labour_per_capital")?;
                let world = setup.world();
                check::resource(world, &capital)?;
                check::resource(world, &labour)?;
                check::entity_type(world, &worker, &[&wage], &[])?;
            }
            if let Some(claim) = optional_text(setup, "claim") {
                let Some(found) = setup.world().entity_type(&claim) else {
                    return Err(format!("type {claim} does not exist").into());
                };
                for (name, want) in [
                    ("creditor", ValueType::Reference),
                    ("debtor", ValueType::Reference),
                    ("principal", ValueType::Integer { min: None, max: None }),
                ] {
                    let ok = found.properties.iter().any(|p| {
                        p.name == name
                            && std::mem::discriminant(&p.value_type) == std::mem::discriminant(&want)
                    });
                    if !ok {
                        return Err(format!("type {claim} needs property {name} of the right kind").into());
                    }
                }
                setup.add_invariant(Invariant {
                    name: "claims".to_string(),
                    check: Box::new(move |world, changes| claims(world, changes, &claim)),
                })?;
            }
            let config = Config::read(|name| setup.parameter(name))?;
            setup.add_process(daily("check", &phase, move |tick| {
                check_rows(tick, &config)?;
                // Events are in commit order, so this tick's are the tail.
                let number = tick.number();
                let all = tick.events();
                let from = all.partition_point(|event| event.info.tick < number);
                check_flows(tick, &config, &all[from..])
            }));
            Ok(())
        },
    }
}

/// Every claim the changes created or altered has a creditor and a debtor that exist, and no
/// negative whole number.
fn claims(world: &World, changes: &[Change], kind: &str) -> Result<(), Failure> {
    let mut touched: Vec<EntityId> = changes
        .iter()
        .filter_map(|change| match change {
            Change::Created { entity } | Change::Property { entity, .. } => Some(*entity),
            _ => None,
        })
        .filter(|id| world.type_name(*id).is_ok_and(|name| name == kind))
        .collect();
    touched.sort();
    touched.dedup();
    let properties = &world
        .entity_type(kind)
        .ok_or("the claim type is missing")?
        .properties;
    for id in touched {
        for property in properties {
            match (&property.value_type, world.property(id, &property.name)?) {
                (ValueType::Reference, Value::Reference(to)) if world.status(to).is_err() => {
                    return Err(format!("claim {id:?}: {} does not exist", property.name).into());
                }
                (ValueType::Reference, Value::Null) => {
                    return Err(format!("claim {id:?} has no {}", property.name).into());
                }
                (ValueType::Integer { .. }, Value::Integer(n)) if n < 0 => {
                    return Err(format!("claim {id:?}: {} is negative", property.name).into());
                }
                _ => {}
            }
        }
    }
    // Only a status change can end anyone, so only then scan the claims.
    let open = |id: EntityId| -> Result<Option<&str>, Failure> {
        for property in properties {
            let named = ["principal", "arrears"].contains(&property.name.as_str());
            if named && matches!(world.property(id, &property.name)?, Value::Integer(n) if n > 0) {
                return Ok(Some(property.name.as_str()));
            }
        }
        Ok(None)
    };
    for change in changes {
        let Change::Status {
            entity,
            after: Status::Ended,
            ..
        } = change
        else {
            continue;
        };
        if world.type_name(*entity)? == kind
            && let Some(owed) = open(*entity)?
        {
            return Err(format!("claim {entity:?} is open ({owed} above 0); it cannot end").into());
        }
        for id in world.living(kind) {
            for role in ["creditor", "debtor"] {
                if world.property(id, role)? != Value::Reference(*entity) {
                    continue;
                }
                if let Some(owed) = open(id)? {
                    return Err(format!(
                        "claim {id:?} is open ({owed} above 0); its {role} {entity:?} cannot end"
                    )
                    .into());
                }
            }
        }
    }
    Ok(())
}

/// Who gained and lost money over some events, by the kind of event.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Flows {
    /// One row per event kind that moved money, sorted by kind.
    pub rows: Vec<Row>,
    /// Each entity's net money received plus the change in its net claims.
    pub saving: Vec<(EntityId, i64)>,
    pub revaluation: Vec<(EntityId, i64)>,
}

/// The module's parameters, read once.
struct Config {
    property: String,
    holders: Vec<String>,
    /// Empty: money is nobody's liability.
    issuers: Vec<String>,
    /// The bank among the issuers: its liability is shown as deposits, the others' as reserves.
    bank: Option<String>,
    claim: Option<String>,
    capital: Option<Capital>,
}

/// What values the capital.
struct Capital {
    resource: String,
    labour_per_capital: i64,
    worker: String,
    wage: String,
    labour: String,
}

impl Config {
    /// Reads the parameters through `get`, which gives a value by name.
    fn read<'a>(get: impl Fn(&str) -> Option<&'a Value>) -> Result<Config, Failure> {
        let text = |name: &str| match get(name) {
            Some(Value::String(value)) => Ok(value.clone()),
            _ => Err(format!("parameter {name} must be text")),
        };
        let optional = |name: &str| match get(name) {
            Some(Value::String(value)) => Some(value.clone()),
            _ => None,
        };
        let capital = match optional("capital") {
            None => None,
            Some(resource) => {
                let Some(Value::Integer(labour_per_capital)) = get("labour_per_capital") else {
                    return Err("parameter labour_per_capital must be a whole number".into());
                };
                Some(Capital {
                    resource,
                    labour_per_capital: *labour_per_capital,
                    worker: text("worker")?,
                    wage: text("wage")?,
                    labour: text("labour")?,
                })
            }
        };
        Ok(Config {
            property: text("property")?,
            holders: text("holder")?.split(',').map(str::to_string).collect(),
            issuers: (optional("issuer").iter())
                .flat_map(|list| list.split(',').map(str::to_string))
                .collect(),
            bank: optional("bank"),
            claim: optional("claim"),
            capital,
        })
    }
}

/// The accounting module's parameters as the model's manifest gives them.
fn config(model: &Model) -> Result<Config, Failure> {
    let used = (model.manifest().modules.iter())
        .find(|used| used.id == "accounting")
        .ok_or("the model does not use accounting")?;
    Config::read(|name| {
        used.parameters
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, value)| value)
    })
}

/// The balance sheet of the model's present state, read with the accounting module's parameters.
pub fn balance_sheet(model: &Model) -> Result<Sheet, Box<dyn Error>> {
    sheet(model.world(), &config(model)?)
}

/// The flows of a tick, from its committed events and the world as the tick left it. Values at
/// the tick's start are rebuilt from the events' `before` values.
pub fn flows(model: &Model, events: &[Event]) -> Result<Flows, Box<dyn Error>> {
    flows_in(model.world(), &config(model)?, events)
}

/// `after - before` of a whole-number change.
fn rise(before: &Value, after: &Value) -> Result<i64, Failure> {
    match (before, after) {
        (Value::Integer(before), Value::Integer(after)) => {
            after.checked_sub(*before).ok_or_else(|| OVERFLOW.into())
        }
        _ => Err("a whole number changed to something else".into()),
    }
}

/// The world as the tick began, rebuilt in one pass over the tick's events: what they changed
/// keeps its value from before the first change, everything else is as it is now.
struct Start {
    before: BTreeMap<(EntityId, String), Value>,
    status: BTreeMap<EntityId, Status>,
    created: BTreeSet<EntityId>,
    /// Net stock each entity gained over the tick.
    stock: BTreeMap<(EntityId, String), i64>,
}

impl Start {
    fn of(events: &[Event]) -> Result<Start, Failure> {
        let mut start = Start {
            before: BTreeMap::new(),
            status: BTreeMap::new(),
            created: BTreeSet::new(),
            stock: BTreeMap::new(),
        };
        let gain = |start: &mut Start, id: EntityId, resource: &str, by: i64| {
            let held = start.stock.entry((id, resource.to_string())).or_insert(0);
            *held = held.checked_add(by).ok_or(OVERFLOW)?;
            Ok::<(), Failure>(())
        };
        for change in events.iter().flat_map(|event| &event.changes) {
            match change {
                Change::Created { entity } => {
                    start.created.insert(*entity);
                }
                Change::Property {
                    entity,
                    name,
                    before,
                    ..
                } => {
                    start
                        .before
                        .entry((*entity, name.clone()))
                        .or_insert_with(|| before.clone());
                }
                Change::Status { entity, before, .. } => {
                    start.status.entry(*entity).or_insert(*before);
                }
                Change::Added {
                    entity,
                    resource,
                    amount,
                } => gain(&mut start, *entity, resource, *amount)?,
                Change::Removed {
                    entity,
                    resource,
                    amount,
                }
                | Change::Expired {
                    entity,
                    resource,
                    amount,
                } => gain(
                    &mut start,
                    *entity,
                    resource,
                    amount.checked_neg().ok_or(OVERFLOW)?,
                )?,
                Change::Transformed {
                    entity,
                    inputs,
                    outputs,
                } => {
                    for (resource, amount) in outputs {
                        gain(&mut start, *entity, resource, *amount)?;
                    }
                    for (resource, amount) in inputs {
                        gain(
                            &mut start,
                            *entity,
                            resource,
                            amount.checked_neg().ok_or(OVERFLOW)?,
                        )?;
                    }
                }
                Change::Transferred {
                    from,
                    to,
                    resource,
                    amount,
                } => {
                    gain(
                        &mut start,
                        *from,
                        resource,
                        amount.checked_neg().ok_or(OVERFLOW)?,
                    )?;
                    gain(&mut start, *to, resource, *amount)?;
                }
            }
        }
        Ok(start)
    }

    /// A whole-number property at the start; for a created entity, its value at creation.
    fn whole(&self, world: &World, id: EntityId, name: &str) -> Result<i64, Failure> {
        match self.before.get(&(id, name.to_string())) {
            Some(Value::Integer(value)) => Ok(*value),
            _ => integer(world, id, name),
        }
    }

    /// A reference property at the start.
    fn reference(
        &self,
        world: &World,
        id: EntityId,
        name: &str,
    ) -> Result<Option<EntityId>, Failure> {
        let value = match self.before.get(&(id, name.to_string())) {
            Some(value) => value.clone(),
            None => world.property(id, name)?,
        };
        Ok(match value {
            Value::Reference(who) => Some(who),
            _ => None,
        })
    }

    /// The status at the start; `None` for an entity the events created.
    fn status(&self, world: &World, id: EntityId) -> Result<Option<Status>, Failure> {
        if self.created.contains(&id) {
            return Ok(None);
        }
        Ok(Some(match self.status.get(&id) {
            Some(status) => *status,
            None => world.status(id)?,
        }))
    }

    /// Units of the resource held at the start.
    fn units(&self, world: &World, id: EntityId, resource: &str) -> Result<i64, Failure> {
        let gained = self
            .stock
            .get(&(id, resource.to_string()))
            .copied()
            .unwrap_or(0);
        world
            .stock(id, resource)?
            .checked_sub(gained)
            .ok_or_else(|| OVERFLOW.into())
    }
}

/// `sign` (1 or -1) times `amount`, checked.
fn times(sign: i64, amount: i64) -> Result<i64, Failure> {
    sign.checked_mul(amount).ok_or_else(|| OVERFLOW.into())
}

/// Ended and archived entities are frozen and left out of the sheet.
fn closed(status: Option<Status>) -> bool {
    matches!(status, Some(Status::Ended | Status::Archived))
}

/// Gives `each` every money cell the events make, as (kind of event, entity, amount): holders'
/// money changes, the issuer's liability moving the other way, and the money an entity was
/// created with. Cheap, with no allocation beyond the few created entities.
fn each_cell<'e>(
    world: &World,
    config: &Config,
    events: &'e [Event],
    mut each: impl FnMut(&'e str, EntityId, i64),
) -> Result<(), Failure> {
    let changes = || events.iter().flat_map(|event| &event.changes);
    // Creation values are not recorded: the first later `before`, else now.
    let created: BTreeSet<EntityId> = changes()
        .filter_map(|change| match change {
            Change::Created { entity } => Some(*entity),
            _ => None,
        })
        .collect();
    let mut first: BTreeMap<(EntityId, &str), i64> = BTreeMap::new();
    if !created.is_empty() {
        for change in changes() {
            if let Change::Property {
                entity,
                name,
                before: Value::Integer(before),
                ..
            } = change
                && created.contains(entity)
            {
                first.entry((*entity, name)).or_insert(*before);
            }
        }
    }
    let at_creation = |id: EntityId, name: &str| match first.get(&(id, name)) {
        Some(value) => Ok(*value),
        None => integer(world, id, name),
    };
    let holds = |kind: &str| config.holders.iter().any(|k| k == kind);
    let issues = |kind: &str| config.issuers.iter().any(|issuer| issuer == kind);
    for event in events {
        let kind = event.info.kind.as_str();
        for change in &event.changes {
            match change {
                Change::Created { entity } => {
                    let of = world.type_name(*entity)?;
                    let amount = if holds(of) {
                        at_creation(*entity, &config.property)?
                    } else if issues(of) {
                        at_creation(*entity, "destroyed")?
                            .checked_sub(at_creation(*entity, "issued")?)
                            .ok_or(OVERFLOW)?
                    } else {
                        continue;
                    };
                    each(kind, *entity, amount);
                }
                Change::Property {
                    entity,
                    name,
                    before,
                    after,
                } => {
                    let watched =
                        *name == config.property || name == "issued" || name == "destroyed";
                    if !watched {
                        continue;
                    }
                    let of = world.type_name(*entity)?;
                    let amount = if holds(of) && *name == config.property {
                        rise(before, after)?
                    } else if issues(of) && name == "issued" {
                        rise(before, after)?.checked_neg().ok_or(OVERFLOW)?
                    } else if issues(of) && name == "destroyed" {
                        rise(before, after)?
                    } else {
                        continue;
                    };
                    each(kind, *entity, amount);
                }
                _ => {}
            }
        }
    }
    Ok(())
}

fn flows_in(world: &World, config: &Config, events: &[Event]) -> Result<Flows, Failure> {
    let start = Start::of(events)?;
    let mut kinds: BTreeMap<&str, Vec<(EntityId, i64)>> = BTreeMap::new();
    each_cell(world, config, events, |kind, entity, amount| {
        kinds.entry(kind).or_default().push((entity, amount));
    })?;
    let rows = kinds
        .into_iter()
        .map(|(kind, cells)| row(kind, cells))
        .collect::<Result<Vec<_>, _>>()?;
    let mut saving: Vec<(EntityId, i64)> = rows.iter().flat_map(|row| row.cells.clone()).collect();
    if let Some(kind) = &config.claim {
        saving.extend(claim_changes(world, kind, &start)?);
    }
    let saving = row("saving", saving)?.cells;
    let revaluation = match &config.capital {
        Some(capital) => revaluation(world, config, capital, &start)?,
        None => vec![],
    };
    Ok(Flows {
        rows,
        saving,
        revaluation,
    })
}

/// The change in each entity's net claims: its position at the end less at the start, over the
/// claims the events touched (an untouched claim changes nothing). A claim the events created is
/// absent at the start; one that has ended is absent at the end.
fn claim_changes(
    world: &World,
    kind: &str,
    start: &Start,
) -> Result<Vec<(EntityId, i64)>, Failure> {
    let touched: BTreeSet<EntityId> = start
        .before
        .keys()
        .map(|(id, _)| *id)
        .chain(start.status.keys().copied())
        .chain(start.created.iter().copied())
        .filter(|id| world.type_name(*id).is_ok_and(|name| name == kind))
        .collect();
    let mut cells = Vec::new();
    for id in touched {
        if !closed(Some(world.status(id)?)) {
            let principal = integer(world, id, "principal")?;
            for (party, sign) in [("creditor", 1), ("debtor", -1)] {
                if let Value::Reference(who) = world.property(id, party)? {
                    cells.push((who, times(sign, principal)?));
                }
            }
        }
        if start
            .status(world, id)?
            .is_some_and(|status| !closed(Some(status)))
        {
            let principal = start.whole(world, id, "principal")?;
            for (party, sign) in [("creditor", -1), ("debtor", 1)] {
                if let Some(who) = start.reference(world, id, party)? {
                    cells.push((who, times(sign, principal)?));
                }
            }
        }
    }
    Ok(cells)
}

/// Each holder's real assets at the tick's end less at its start, the start rebuilt as `Start`
/// says.
/// shortcut: an entity created in the events starts with no capital, so its initial capital
/// counts as revaluation; upgrade when creation values are recorded.
fn revaluation(
    world: &World,
    config: &Config,
    capital: &Capital,
    start: &Start,
) -> Result<Vec<(EntityId, i64)>, Failure> {
    let mut lowest: Option<i64> = None;
    for id in world.entity_ids() {
        if world.type_name(id)? != capital.worker
            || start.status(world, id)? != Some(Status::Active)
        {
            continue;
        }
        if start.units(world, id, &capital.labour)? > 0 {
            let asked = start.whole(world, id, &capital.wage)?;
            lowest = Some(lowest.map_or(asked, |low| low.min(asked)));
        }
    }
    let price_start = lowest.unwrap_or(0);
    let price_end =
        lowest_wage(world, &capital.labour, &capital.worker, &capital.wage)?.unwrap_or(0);
    let value = |units: i64, price: i64| -> Result<i64, Failure> {
        let value = i128::from(units) * i128::from(capital.labour_per_capital) * i128::from(price);
        Ok(i64::try_from(value).map_err(|_| OVERFLOW)?)
    };
    let mut cells = Vec::new();
    for id in world.entity_ids() {
        if !config
            .holders
            .iter()
            .any(|kind| kind == world.type_name(id).unwrap_or(""))
        {
            continue;
        }
        let now = match closed(Some(world.status(id)?)) {
            true => 0,
            false => value(world.stock(id, &capital.resource)?, price_end)?,
        };
        let begin = match start.status(world, id)? {
            None => 0,
            status if closed(status) => 0,
            Some(_) => value(start.units(world, id, &capital.resource)?, price_start)?,
        };
        cells.push((id, now.checked_sub(begin).ok_or(OVERFLOW)?));
    }
    Ok(row("revaluation", cells)?.cells)
}

/// The rows, in the fixed order `money`, `claims`, `real_assets`.
fn sheet(world: &World, config: &Config) -> Result<Sheet, Failure> {
    let holders = || config.holders.iter().flat_map(|kind| world.living(kind));
    let mut cells = Vec::new();
    for id in holders() {
        cells.push((id, integer(world, id, &config.property)?));
    }
    // With a bank, its liability on the money row is the deposits and the other issuers' moves to
    // `reserves`, held by the bank; both are derived, nothing is stored.
    let deposits: i128 = cells.iter().map(|(_, money)| i128::from(*money)).sum();
    let mut reserves = Vec::new();
    for issuer in &config.issuers {
        for id in world.living(issuer) {
            let owed = integer(world, id, "issued")?
                .checked_sub(integer(world, id, "destroyed")?)
                .ok_or(OVERFLOW)?;
            let cell = (id, owed.checked_neg().ok_or(OVERFLOW)?);
            match &config.bank {
                Some(bank) if bank == issuer => {}
                Some(_) => reserves.push(cell),
                None => cells.push(cell),
            }
        }
    }
    if let Some(bank) = &config.bank {
        let held: i128 = reserves.iter().map(|(_, owed)| -i128::from(*owed)).sum();
        let deposits = i64::try_from(deposits).map_err(|_| OVERFLOW)?;
        let held = i64::try_from(held).map_err(|_| OVERFLOW)?;
        for id in world.living(bank) {
            cells.push((id, deposits.checked_neg().ok_or(OVERFLOW)?));
            reserves.push((id, held));
        }
    }
    let mut money = row("money", cells)?;
    // Without an issuer, money is not anyone's liability, so the row need not sum to 0.
    money.exempt = config.issuers.is_empty();
    let mut rows = vec![money];
    if config.bank.is_some() {
        rows.push(row("reserves", reserves)?);
    }
    if let Some(claim) = &config.claim {
        let mut cells: Vec<(EntityId, i64)> = Vec::new();
        for id in world.living(claim) {
            let principal = integer(world, id, "principal")?;
            for (party, sign) in [("creditor", 1), ("debtor", -1)] {
                if let Value::Reference(who) = world.property(id, party)? {
                    cells.push((who, times(sign, principal)?));
                }
            }
        }
        rows.push(row("claims", cells)?);
    }
    if let Some(capital) = &config.capital {
        let price =
            lowest_wage(world, &capital.labour, &capital.worker, &capital.wage)?.unwrap_or(0);
        let mut cells = Vec::new();
        for id in holders() {
            let value = i128::from(world.stock(id, &capital.resource)?)
                * i128::from(capital.labour_per_capital)
                * i128::from(price);
            cells.push((id, i64::try_from(value).map_err(|_| OVERFLOW)?));
        }
        let mut assets = row("real_assets", cells)?;
        assets.exempt = true;
        rows.push(assets);
    }
    let sheet = Sheet { rows };
    sheet.fits()?;
    Ok(sheet)
}

/// Fails naming the first kind of event whose flows do not net to 0. Saving plus revaluation is
/// the change in net worth by construction (claims and real assets enter both sides alike, and
/// every money change is an event), so only the kinds are worth checking.
fn check_flows(world: &World, config: &Config, events: &[Event]) -> Result<(), Failure> {
    let mut totals: BTreeMap<&str, i128> = BTreeMap::new();
    each_cell(world, config, events, |kind, _, amount| {
        *totals.entry(kind).or_default() += i128::from(amount);
    })?;
    match totals.iter().find(|(_, total)| **total != 0) {
        Some((kind, total)) => Err(format!("flows of {kind} sum to {total:+}, not 0").into()),
        None => Ok(()),
    }
}

/// Fails naming the first row, in fixed order, that should sum to 0 and does not. Only the
/// totals are needed, so nothing is built per entity; an exempt row is not even added up.
fn check_rows(world: &World, config: &Config) -> Result<(), Failure> {
    if !config.issuers.is_empty() {
        let mut total: i128 = 0;
        for kind in &config.holders {
            for id in world.living(kind) {
                total += i128::from(integer(world, id, &config.property)?);
            }
        }
        for id in config
            .issuers
            .iter()
            .flat_map(|issuer| world.living(issuer))
        {
            total -= i128::from(integer(world, id, "issued")?);
            total += i128::from(integer(world, id, "destroyed")?);
        }
        if total != 0 {
            return Err(format!("row money sums to {total:+}, not 0").into());
        }
    }
    if let Some(claim) = &config.claim {
        let mut total: i128 = 0;
        for id in world.living(claim) {
            let principal = i128::from(integer(world, id, "principal")?);
            for (party, sign) in [("creditor", 1), ("debtor", -1)] {
                if matches!(world.property(id, party)?, Value::Reference(_)) {
                    total += sign * principal;
                }
            }
        }
        if total != 0 {
            return Err(format!("row claims sums to {total:+}, not 0").into());
        }
    }
    Ok(())
}

/// A row from raw cells: merged per entity in id order, zeros left out, total checked.
fn row(name: &str, mut cells: Vec<(EntityId, i64)>) -> Result<Row, Failure> {
    cells.sort_by_key(|(id, _)| *id);
    let mut merged: Vec<(EntityId, i64)> = Vec::new();
    for (id, amount) in cells {
        match merged.last_mut() {
            Some((last, sum)) if *last == id => *sum = sum.checked_add(amount).ok_or(OVERFLOW)?,
            _ => merged.push((id, amount)),
        }
    }
    merged.retain(|(_, amount)| *amount != 0);
    let total = merged
        .iter()
        .try_fold(0_i64, |sum, (_, amount)| sum.checked_add(*amount))
        .ok_or(OVERFLOW)?;
    Ok(Row {
        name: name.to_string(),
        cells: merged,
        total,
        exempt: false,
    })
}
