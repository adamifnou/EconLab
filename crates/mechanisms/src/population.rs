//! People who are born, grow up, leave home, grow old and die, inside the households.

use std::collections::BTreeMap;

use econlab_kernel::{
    EntityId, Process, Status, Tick, Transaction, TransactionInfo, Value, ValueType, World,
};
use econlab_model::{Category, Module, Parameter};

use crate::{
    Failure, OVERFLOW, active, commit, integer, set_whole, text, text_parameter, whole,
    whole_parameter,
};

/// One row of the age table.
struct Row {
    from: i64,
    deaths: i64,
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
            let adult_age = whole(setup, "adult_age")?;
            let year = setup
                .ticks(&year)
                .ok_or_else(|| format!("{year} is not a unit or period of the calendar"))?;
            let year = i64::try_from(year).map_err(|_| OVERFLOW)?;
            let run = setup
                .ticks(&every)
                .ok_or_else(|| format!("{every} is not a unit or period of the calendar"))?;
            let run = i64::try_from(run).map_err(|_| OVERFLOW)?;
            let money = match setup.parameter("money") {
                Some(Value::String(name)) => Some(name.clone()),
                _ => None,
            };
            let (recipient, good) = (text(setup, "recipient")?, text(setup, "good")?);
            // `n` runs in a year, so a draw spans `n * 100000` before the chances so far are cut.
            let span = (year / run).checked_mul(100_000).ok_or(OVERFLOW)?;
            let world = setup.world();
            let heirs = active(world, &recipient);
            let &[recipient] = heirs.as_slice() else {
                let found = heirs.len();
                return Err(format!("need one active {recipient}, found {found}").into());
            };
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
            let config = Config {
                person,
                household,
                ages,
                good,
                money,
                recipient,
                year,
                run,
                adult_age,
                span,
            };
            // The last tick of each period is the one whose number is a multiple of its length.
            setup.add_process(Process {
                name: "life".to_string(),
                phase: "demographics".to_string(),
                every,
                offset: 0,
                run: Box::new(move |tick| life(tick, &config)),
            });
            Ok(())
        },
    }
}

/// What a run needs, fixed at install.
struct Config {
    person: String,
    household: String,
    ages: String,
    good: String,
    money: Option<String>,
    recipient: EntityId,
    /// Ticks in a year, ticks between runs, and the age of adulthood in years.
    year: i64,
    run: i64,
    adult_age: i64,
    /// `n * 100000` for `n` runs in a year.
    span: i64,
}

/// One person, as read at the start of a run.
struct Member {
    id: EntityId,
    /// Whole ticks lived by the end of the last tick, at least 0.
    lived: i64,
    home: Option<EntityId>,
    adult: bool,
    was_adult: bool,
    alive: bool,
}

/// The active people in identifier order, and how many adults live in each household.
struct People {
    members: Vec<Member>,
    adults: BTreeMap<EntityId, usize>,
}

impl People {
    fn read(tick: &Tick<'_>, config: &Config, t: i64) -> Result<People, Failure> {
        let before = t.checked_sub(config.run).ok_or(OVERFLOW)?;
        let adult_at = |lived: i64| lived / config.year >= config.adult_age;
        let mut members = vec![];
        let mut adults: BTreeMap<EntityId, usize> = BTreeMap::new();
        for id in active(tick, &config.person) {
            let home = match tick.property(id, "home")? {
                Value::Reference(home) => Some(home),
                _ => None,
            };
            let born = integer(tick, id, "born")?;
            let lived = lived(t, born)?;
            let adult = adult_at(lived);
            if let (true, Some(home)) = (adult, home) {
                *adults.entry(home).or_default() += 1;
            }
            members.push(Member {
                id,
                lived,
                home,
                adult,
                was_adult: adult_at(self::lived(before, born)?),
                alive: true,
            });
        }
        Ok(People { members, adults })
    }
}

/// One run: new adults leave, some people die, then the people's ages have moved on, so each
/// household's totals are counted again.
fn life(tick: &mut Tick<'_>, config: &Config) -> Result<(), Failure> {
    let rows = rows(tick, &config.ages)?;
    let t = i64::try_from(tick.number()).map_err(|_| OVERFLOW)?;
    let mut people = People::read(tick, config, t)?;
    leave(tick, config, &mut people)?;
    die(tick, config, &mut people, &rows)?;
    let (ids, households) = (
        active(tick, &config.person),
        active(tick, &config.household),
    );
    let mut tx = tick.begin("count", None, &[], &[])?;
    count(&mut tx, &ids, &households, &rows, t, config.year)?;
    commit(tx)
}

/// Step 1: adults who were not adults at the last run found a household of their own, if
/// another adult stays at home.
fn leave(tick: &mut Tick<'_>, config: &Config, people: &mut People) -> Result<(), Failure> {
    for member in &mut people.members {
        let Some(home) = member.home else { continue };
        let at_home = people.adults.entry(home).or_default();
        if !member.adult || member.was_adult || *at_home < 2 {
            continue;
        }
        *at_home -= 1;
        let mut tx = tick.begin("leave", Some(member.id), &[], &[])?;
        let founded = tx.create_entity(&config.household, &[])?;
        tx.set_status(founded, Status::Active)?;
        tx.set_property(member.id, "home", Value::Reference(founded))?;
        commit(tx)?;
        people.adults.insert(founded, 1);
        member.home = Some(founded);
    }
    Ok(())
}

/// Step 2: each person dies by the chance of their age row. A household left without an adult
/// closes, its money and goods going to the recipient.
fn die(
    tick: &mut Tick<'_>,
    config: &Config,
    people: &mut People,
    rows: &[Row],
) -> Result<(), Failure> {
    for member in &mut people.members {
        let age = member.lived / config.year;
        let chance = row_at(rows, age)?.deaths;
        // `k` runs of this year are already survived.
        let survived = member.lived % config.year / config.run;
        let top = survived
            .checked_mul(chance)
            .and_then(|cut| config.span.checked_sub(cut))
            .and_then(|room| room.checked_sub(1))
            .ok_or(OVERFLOW)?;
        let draw = tick.random("death").for_entity(member.id).between(0, top)?;
        if draw >= chance {
            continue;
        }
        member.alive = false;
        let mut tx = tick.begin("death", Some(member.id), &[], &[])?;
        tx.set_status(member.id, Status::Ended)?;
        if let Some(home) = member.home {
            let adults = people.adults.entry(home).or_default();
            *adults -= usize::from(member.adult);
            if *adults == 0 {
                close(&mut tx, config, home)?;
            }
        }
        commit(tx)?;
    }
    Ok(())
}

/// Moves everything the household holds to the recipient, then ends it.
fn close(tx: &mut Transaction<'_>, config: &Config, home: EntityId) -> Result<(), Failure> {
    let goods = tx.stock(home, &config.good)?;
    if goods > 0 {
        tx.transfer(home, config.recipient, &config.good, goods)?;
    }
    if let Some(money) = &config.money {
        let held = integer(tx, home, money)?;
        if held > 0 {
            let had = integer(tx, config.recipient, money)?;
            set_whole(
                tx,
                config.recipient,
                money,
                had.checked_add(held).ok_or(OVERFLOW)?,
            )?;
            set_whole(tx, home, money, 0)?;
        }
    }
    tx.set_status(home, Status::Ended)?;
    Ok(())
}

/// The age table, from the active rows, in order of `from`.
fn rows(world: &World, ages: &str) -> Result<Vec<Row>, Failure> {
    let mut rows = vec![];
    for id in active(world, ages) {
        rows.push(Row {
            from: integer(world, id, "from")?,
            deaths: integer(world, id, "deaths")?,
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

/// Whole ticks lived by the end of tick `t - 1`, at least 0.
fn lived(t: i64, born: i64) -> Result<i64, Failure> {
    let lived = t.checked_sub(1).and_then(|n| n.checked_sub(born));
    Ok(lived.ok_or(OVERFLOW)?.max(0))
}

/// The row with the highest `from` not above the age.
fn row_at(rows: &[Row], age: i64) -> Result<&Row, Failure> {
    let at = rows.partition_point(|row| row.from <= age).checked_sub(1);
    Ok(at.and_then(|at| rows.get(at)).ok_or("no age row applies")?)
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
        let age = lived(t, integer(tx, *id, "born")?)? / year;
        let row = row_at(rows, age)?;
        total.0 = total.0.checked_add(row.need).ok_or(OVERFLOW)?;
        total.1 = total.1.checked_add(row.hours).ok_or(OVERFLOW)?;
    }
    for (id, (need, hours)) in totals {
        set_whole(tx, id, "need", need)?;
        set_whole(tx, id, "hours", hours)?;
    }
    Ok(())
}
