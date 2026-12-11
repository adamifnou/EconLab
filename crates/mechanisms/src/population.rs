//! People who are born, grow up, leave home, grow old and die, inside the households.

use std::collections::BTreeMap;

use econlab_kernel::{
    EntityId, Process, Status, Tick, Transaction, TransactionInfo, Value, ValueType, World,
};
use econlab_model::{Category, Module, Parameter};

use crate::{
    Failure, OVERFLOW, active, commit, integer, set_whole, text, text_parameter, whole_parameter,
};

/// One row of the age table.
struct Row {
    from: i64,
    need: i64,
    hours: i64,
}

pub(crate) fn module() -> Module {
    Module {
        id: "population".to_string(),
        version: 1,
        categories: vec![Category::Demographics],
        provides: vec![],
        requires: vec![],
        conflicts: vec![],
        parameters: vec![
            text_parameter("person"),
            text_parameter("household"),
            text_parameter("ages"),
            text_parameter("recipient"),
            text_parameter("good"),
            Parameter {
                name: "money".to_string(),
                value_type: ValueType::String,
                default: Some(Value::Null),
                unit: None,
            },
            text_parameter("year"),
            text_parameter("every"),
            whole_parameter("adult_age", 1, None),
        ],
        install: |setup| {
            let person = text(setup, "person")?;
            let household = text(setup, "household")?;
            let ages = text(setup, "ages")?;
            let year = text(setup, "year")?;
            let every = text(setup, "every")?;
            let year = setup
                .ticks(&year)
                .ok_or_else(|| format!("{year} is not a unit or period of the calendar"))?;
            let year = i64::try_from(year).map_err(|_| OVERFLOW)?;
            let world = setup.world();
            let rows = rows(world, &ages)?;
            let people = people(world, &person);
            let households = active(world, &household);
            let mut tx = world.begin(TransactionInfo {
                kind: "settle".to_string(),
                tick: 0,
                source: None,
                related: vec![],
                causes: vec![],
            })?;
            // Those without a home move in turn, in identifier order, over the households.
            let mut turn = households.iter().cycle();
            for id in &people {
                if tx.property(*id, "home")? == Value::Null {
                    let Some(home) = turn.next() else { break };
                    tx.set_property(*id, "home", Value::Reference(*home))?;
                }
            }
            count(&mut tx, &people, &households, &rows, 0, year)?;
            commit(tx)?;
            // The last tick of each period is the one whose number is a multiple of its length.
            setup.add_process(Process {
                name: "life".to_string(),
                phase: "demographics".to_string(),
                every,
                offset: 0,
                run: Box::new(move |tick| life(tick, &person, &household, &ages, year)),
            });
            Ok(())
        },
    }
}

/// One run: the people's ages have moved on, so each household's totals are counted again.
fn life(
    tick: &mut Tick<'_>,
    person: &str,
    household: &str,
    ages: &str,
    year: i64,
) -> Result<(), Failure> {
    let rows = rows(tick, ages)?;
    let (people, households) = (active(tick, person), active(tick, household));
    let t = i64::try_from(tick.number()).map_err(|_| OVERFLOW)?;
    let mut tx = tick.begin("count", None, &[], &[])?;
    count(&mut tx, &people, &households, &rows, t, year)?;
    commit(tx)
}

/// The age table, from the active rows, in order of `from`.
fn rows(world: &World, ages: &str) -> Result<Vec<Row>, Failure> {
    let mut rows = vec![];
    for id in active(world, ages) {
        rows.push(Row {
            from: integer(world, id, "from")?,
            need: integer(world, id, "need")?,
            hours: integer(world, id, "hours")?,
        });
    }
    rows.sort_by_key(|row| row.from);
    Ok(rows)
}

/// The people who are not ended, in identifier order.
fn people(world: &World, person: &str) -> Vec<EntityId> {
    world
        .entity_ids()
        .filter(|id| world.type_name(*id).is_ok_and(|name| name == person))
        .filter(|id| !matches!(world.status(*id), Ok(Status::Ended | Status::Archived)))
        .collect()
}

/// Whole years lived by the end of tick `t - 1`, at least 0.
fn age(t: i64, born: i64, year: i64) -> Result<i64, Failure> {
    let lived = t.checked_sub(1).and_then(|n| n.checked_sub(born));
    Ok(lived.ok_or(OVERFLOW)?.div_euclid(year).max(0))
}

/// Sets each active household's `need` and `hours` to the totals of its active members, in one
/// pass over the people.
fn count(
    tx: &mut Transaction<'_>,
    people: &[EntityId],
    households: &[EntityId],
    rows: &[Row],
    t: i64,
    year: i64,
) -> Result<(), Failure> {
    let mut totals: BTreeMap<EntityId, (i64, i64)> =
        households.iter().map(|id| (*id, (0, 0))).collect();
    for id in people {
        if !matches!(tx.status(*id), Ok(Status::Active)) {
            continue;
        }
        let Value::Reference(home) = tx.property(*id, "home")? else {
            continue;
        };
        let Some(total) = totals.get_mut(&home) else {
            continue;
        };
        let age = age(t, integer(tx, *id, "born")?, year)?;
        let at = rows
            .partition_point(|row| row.from <= age)
            .saturating_sub(1);
        let row = rows.get(at).ok_or("the age table is empty")?;
        total.0 = total.0.checked_add(row.need).ok_or(OVERFLOW)?;
        total.1 = total.1.checked_add(row.hours).ok_or(OVERFLOW)?;
    }
    for (id, (need, hours)) in totals {
        set_whole(tx, id, "need", need)?;
        set_whole(tx, id, "hours", hours)?;
    }
    Ok(())
}
