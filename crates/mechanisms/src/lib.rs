//! The economic modules a manifest can choose from: SRS 3.1's Layer 4.

pub mod accounting;
mod adaptive_expectations;
mod adjusting_prices;
mod administrative_allocation;
mod bank;
mod business;
mod check;
mod double_auction;
mod employment;
mod fiscal;
mod fixed_money;
mod inventory_pricing;
mod issued_money;
mod job_search;
mod market;
mod materials_recipe;
mod mean_price;
mod payout;
mod planned_shopping;
mod planned_spending;
mod population;
mod posted_prices;
mod random_need;
mod recipe;
mod reservation_wage;
mod share;
mod snapshot;
mod subsistence;
mod vacancy_wage;
mod village;

use std::error::Error;

use econlab_kernel::{
    EntityId, Process, Status, Tick, Transaction, TransactionError, Value, ValueType, World,
};
use econlab_model::{Interface, Module, Parameter, Setup};

pub mod maths;
pub use village::{money_village, village};

type Failure = Box<dyn Error>;

const OVERFLOW: &str = "an amount is too large";

/// Every module in this package.
pub fn catalogue() -> Vec<Module> {
    vec![
        subsistence::module(),
        accounting::module(),
        recipe::module(),
        materials_recipe::module(),
        administrative_allocation::module(),
        fixed_money::module(),
        posted_prices::module(),
        adjusting_prices::module(),
        issued_money::module(),
        bank::module(),
        population::module(),
        business::module(),
        random_need::module(),
        adaptive_expectations::module(),
        double_auction::module(),
        fiscal::module(),
        employment::module(),
        payout::module(),
        reservation_wage::module(),
        vacancy_wage::module(),
        job_search::module(),
        inventory_pricing::module(),
        mean_price::module(),
        snapshot::module(),
        planned_spending::module(),
        planned_shopping::module(),
    ]
}

fn interface(name: &str, version: u32) -> Interface {
    Interface {
        name: name.to_string(),
        version,
    }
}

fn text_parameter(name: &str) -> Parameter {
    Parameter {
        name: name.to_string(),
        value_type: ValueType::String,
        default: None,
        unit: None,
        per_agent: false,
    }
}

/// A text parameter that may be left null.
fn optional_text_parameter(name: &str) -> Parameter {
    Parameter {
        default: Some(Value::Null),
        ..text_parameter(name)
    }
}

/// A whole number from `min` that may be left null.
fn optional_whole_parameter(name: &str, min: i64) -> Parameter {
    Parameter {
        default: Some(Value::Null),
        ..whole_parameter(name, min, None)
    }
}

/// A whole number from `min`, with no default unless one is given.
fn whole_parameter(name: &str, min: i64, default: Option<i64>) -> Parameter {
    Parameter {
        name: name.to_string(),
        value_type: ValueType::Integer {
            min: Some(min),
            max: None,
        },
        default: default.map(Value::Integer),
        unit: None,
        per_agent: false,
    }
}

fn text(setup: &Setup<'_>, name: &str) -> Result<String, Failure> {
    match setup.parameter(name) {
        Some(Value::String(value)) => Ok(value.clone()),
        _ => Err(format!("parameter {name} must be text").into()),
    }
}

/// The text of an optional parameter, `None` if null.
fn optional_text(setup: &Setup<'_>, name: &str) -> Option<String> {
    match setup.parameter(name) {
        Some(Value::String(value)) => Some(value.clone()),
        _ => None,
    }
}

/// Where in its period a process runs, as the offset for `Process`: 1 for `at` = `start`, 0 for
/// `end`, null or a one-tick `every` (the period's last tick). Refuses any other text.
fn period_offset(setup: &Setup<'_>) -> Result<u64, Failure> {
    match optional_text(setup, "at").as_deref() {
        None | Some("end") => Ok(0),
        Some("start") => {
            let every = optional_text(setup, "every").unwrap_or_default();
            // An unknown period keeps offset 1 so the install refuses it as it always has.
            Ok(u64::from(setup.ticks(&every) != Some(1)))
        }
        Some(other) => Err(format!("at must be start or end, not {other:?}").into()),
    }
}

fn whole(setup: &Setup<'_>, name: &str) -> Result<i64, Failure> {
    match setup.parameter(name) {
        Some(Value::Integer(value)) => Ok(*value),
        _ => Err(format!("parameter {name} must be a whole number").into()),
    }
}

/// A per-agent whole-number setting: one number for everyone, or the property each agent reads it
/// from (ADR 0011).
enum Setting {
    Same(i64),
    Own(String),
}

impl Setting {
    fn of(&self, world: &World, id: EntityId) -> Result<i64, Failure> {
        match self {
            Self::Same(value) => Ok(*value),
            Self::Own(property) => integer(world, id, property),
        }
    }
}

/// Reads a per-agent parameter. An `Own` property must be on `entity_type` and keep every value it
/// can hold inside the parameter's declared range.
fn setting(setup: &mut Setup<'_>, name: &str, entity_type: &str) -> Result<Setting, Failure> {
    let Some(Parameter {
        value_type: ValueType::Integer { min, max },
        ..
    }) = setup.declared(name)
    else {
        return Err(format!("parameter {name} is not a declared whole number").into());
    };
    let (min, max) = (*min, *max);
    match setup.parameter(name) {
        Some(Value::String(property)) => {
            let property = property.clone();
            check::own_setting(setup.world(), entity_type, &property, min, max)?;
            Ok(Setting::Own(property))
        }
        _ => whole(setup, name).map(Setting::Same),
    }
}

/// The parameter, taking a property name as well as a number (ADR 0011).
fn per_agent(parameter: Parameter) -> Parameter {
    Parameter {
        per_agent: true,
        ..parameter
    }
}

/// A process that runs every day.
fn daily(
    name: &str,
    phase: &str,
    run: impl Fn(&mut Tick<'_>) -> Result<(), Failure> + 'static,
) -> Process {
    Process {
        name: name.to_string(),
        phase: phase.to_string(),
        every: "day".to_string(),
        offset: 0,
        run: Box::new(run),
    }
}

/// The active entities of a type, in identifier order.
fn active(world: &World, type_name: &str) -> Vec<EntityId> {
    world
        .living(type_name)
        .filter(|id| matches!(world.status(*id), Ok(Status::Active)))
        .collect()
}

fn integer(world: &World, id: EntityId, property: &str) -> Result<i64, Failure> {
    match world.property(id, property)? {
        Value::Integer(value) => Ok(value),
        _ => Err(format!("property {property} must be a whole number").into()),
    }
}

/// Sets a whole-number property, unless it already has that value.
fn set_whole(
    tx: &mut Transaction<'_>,
    id: EntityId,
    property: &str,
    value: i64,
) -> Result<(), Failure> {
    if integer(tx, id, property)? != value {
        tx.set_property(id, property, Value::Integer(value))?;
    }
    Ok(())
}

/// Commits, treating a transaction that changed nothing as fine.
fn commit(tx: Transaction<'_>) -> Result<(), Failure> {
    match tx.commit() {
        Ok(_) | Err(TransactionError::NothingToCommit) => Ok(()),
        Err(refused) => Err(refused.into()),
    }
}

/// Runs the guide's examples as tests.
#[cfg(doctest)]
#[doc = include_str!("../../../docs/creating-worlds.md")]
struct CreatingWorlds;
