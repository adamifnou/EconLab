//! Businesses that plan their hiring from the capital they hold.

use econlab_kernel::{EntityId, Process, Status, Tick, Value, ValueType, World};
use econlab_model::{Category, Module, Parameter, Setup};

use crate::{
    Failure, OVERFLOW, active, check, commit, daily, integer, interface, set_whole, text,
    text_parameter, whole, whole_parameter,
};

/// A whole number from 0 to `max`, with no default.
fn bounded(name: &str, max: i64) -> Parameter {
    Parameter {
        value_type: ValueType::Integer {
            min: Some(0),
            max: Some(max),
        },
        ..whole_parameter(name, 0, None)
    }
}

pub(crate) fn module() -> Module {
    Module {
        id: "business".to_string(),
        version: 1,
        categories: vec![Category::Ownership],
        provides: vec![],
        requires: vec![
            interface("money", 1),
            interface("production", 1),
            interface("allocation", 1),
        ],
        conflicts: vec![],
        parameters: vec![
            text_parameter("producer"),
            text_parameter("owner"),
            text_parameter("recipient"),
            text_parameter("labour"),
            text_parameter("good"),
            text_parameter("capital"),
            text_parameter("money"),
            whole_parameter("hours_per_capital", 1, None),
            whole_parameter("labour_per_capital", 1, None),
            bounded("invest", 100),
            bounded("wear", 100_000),
            whole_parameter("keep_per_hour", 0, None),
            whole_parameter("close_below", 0, None),
            whole_parameter("stake", 1, None),
            bounded("founding", 100_000),
            text_parameter("every"),
        ],
        install: |setup| {
            let producer = text(setup, "producer")?;
            let (good, capital) = (text(setup, "good")?, text(setup, "capital")?);
            let labour = text(setup, "labour")?;
            let wear = whole(setup, "wear")?;
            let every = text(setup, "every")?;
            refuse_unusable(
                setup,
                &Names {
                    producer: &producer,
                    owner: &text(setup, "owner")?,
                    recipient: &text(setup, "recipient")?,
                    resources: [&labour, &good, &capital],
                    money: &text(setup, "money")?,
                    every: &every,
                },
            )?;
            let config = Run {
                producer: producer.clone(),
                owner: text(setup, "owner")?,
                recipient: text(setup, "recipient")?,
                labour: labour.clone(),
                good: good.clone(),
                capital: capital.clone(),
                money: text(setup, "money")?,
                wear,
                close_below: whole(setup, "close_below")?,
                keep_per_hour: whole(setup, "keep_per_hour")?,
                stake: whole(setup, "stake")?,
                founding: whole(setup, "founding")?,
                hours_per_capital: whole(setup, "hours_per_capital")?,
                labour_per_capital: whole(setup, "labour_per_capital")?,
                invest: whole(setup, "invest")?,
            };
            let planning = config.clone();
            let build_producer = producer.clone();
            let build_capital = capital.clone();
            let (hours_per_capital, labour_per_capital) =
                (config.hours_per_capital, config.labour_per_capital);
            setup.add_process(daily("build", "planning", move |tick| {
                build(
                    tick,
                    (&build_producer, &labour, &build_capital),
                    (hours_per_capital, labour_per_capital),
                )
            }));
            // The last tick of each period is the one whose number is a multiple of its length.
            setup.add_process(Process {
                name: "run".to_string(),
                phase: "settlement".to_string(),
                every,
                offset: 0,
                run: Box::new(move |tick| run(tick, &config)),
            });
            setup.add_process(daily("plan", "policy", move |tick| plan(tick, &planning)));
            Ok(())
        },
    }
}

/// The names the module is told to use, which must all be there and fit.
struct Names<'a> {
    producer: &'a str,
    owner: &'a str,
    recipient: &'a str,
    /// The labour, the good and the capital.
    resources: [&'a str; 3],
    money: &'a str,
    every: &'a str,
}

/// Refuses, saying why, what the module cannot run on.
fn refuse_unusable(setup: &mut Setup<'_>, names: &Names<'_>) -> Result<(), Failure> {
    if setup.ticks(names.every).is_none() {
        return Err(format!("{} is not a unit or period of the calendar", names.every).into());
    }
    let world = setup.world();
    let Names {
        producer,
        owner,
        recipient,
        resources,
        money,
        every: _,
    } = *names;
    let types = [
        ("producer", producer),
        ("owner", owner),
        ("recipient", recipient),
    ];
    for (at, first) in types.into_iter().enumerate() {
        for second in types.into_iter().skip(at + 1) {
            check::different("type", first, second)?;
        }
    }
    let kinds = [
        ("labour", resources[0]),
        ("good", resources[1]),
        ("capital", resources[2]),
    ];
    for (at, first) in kinds.into_iter().enumerate() {
        for second in kinds.into_iter().skip(at + 1) {
            check::different("resource", first, second)?;
        }
    }
    for (_, resource) in kinds {
        check::transferable(world, resource)?;
    }
    check::transformable(world, resources[0])?;
    check::transformable(world, resources[2])?;
    if !check::resource(world, resources[2])?.storable {
        return Err(format!("resource {} is not storable", resources[2]).into());
    }
    check::entity_type(world, producer, &["hiring", money], &["hiring", money])?;
    check::minimum(world, producer, "hiring", 0)?;
    check::reference(world, producer, "owner")?;
    for held in [producer, owner, recipient] {
        check::entity_type(world, held, &[money], &[money])?;
        check::minimum(world, held, money, 0)?;
    }
    let starts_with = world.entity_type(producer).and_then(|found| {
        found
            .properties
            .iter()
            .find(|property| property.name == money)
    });
    if starts_with.is_some_and(|property| property.default != Value::Integer(0)) {
        return Err(format!("property {money} of type {producer} must default to 0").into());
    }
    let recipients = active(world, recipient);
    if recipients.len() != 1 {
        let found = recipients.len();
        return Err(format!("need one active {recipient}, found {found}").into());
    }
    Ok(())
}

/// What a business hires tomorrow: its capacity (capital times `hours_per_capital`), and above
/// it `invest`% of that (at least `labour_per_capital`) when it sold out.
fn hiring(world: &World, config: &Run, id: EntityId) -> Result<i64, Failure> {
    let capacity = world
        .stock(id, &config.capital)?
        .checked_mul(config.hours_per_capital)
        .ok_or(OVERFLOW)?;
    if world.stock(id, &config.good)? > 0 {
        return Ok(capacity);
    }
    let more = i64::try_from(i128::from(capacity) * i128::from(config.invest) / 100)?;
    let more = more.max(config.labour_per_capital);
    Ok(capacity.checked_add(more).ok_or(OVERFLOW)?)
}

/// Each business sets its `hiring` for the day.
fn plan(tick: &mut Tick<'_>, config: &Run) -> Result<(), Failure> {
    let mut tx = tick.begin("plan", None, &[], &[])?;
    for id in active(&tx, &config.producer) {
        let hiring = hiring(&tx, config, id)?;
        set_whole(&mut tx, id, "hiring", hiring)?;
    }
    commit(tx)
}

/// Of the labour each business holds, what is above its capacity becomes capital, in whole
/// units of `labour_per_capital`.
fn build(
    tick: &mut Tick<'_>,
    (producer, labour, capital): (&str, &str, &str),
    (hours_per_capital, labour_per_capital): (i64, i64),
) -> Result<(), Failure> {
    let mut tx = tick.begin("build", None, &[], &[])?;
    for id in active(&tx, producer) {
        let capacity = tx
            .stock(id, capital)?
            .checked_mul(hours_per_capital)
            .ok_or(OVERFLOW)?;
        let units = (tx.stock(id, labour)? - capacity).max(0) / labour_per_capital;
        if units > 0 {
            let used = units.checked_mul(labour_per_capital).ok_or(OVERFLOW)?;
            tx.transform(id, &[(labour, used)], &[(capital, units)])?;
        }
    }
    commit(tx)
}

/// What a run needs: the names it works with and its chances and limits.
#[derive(Clone)]
struct Run {
    producer: String,
    owner: String,
    recipient: String,
    labour: String,
    good: String,
    capital: String,
    money: String,
    wear: i64,
    close_below: i64,
    keep_per_hour: i64,
    stake: i64,
    founding: i64,
    hours_per_capital: i64,
    labour_per_capital: i64,
    invest: i64,
}

/// One run. Wear: each unit of capital wears out if its draw from the business's `wear` stream
/// is below `wear`. Close: a business with less money than `close_below` gives all it has to
/// its owner, or else the recipient, and ends.
fn run(tick: &mut Tick<'_>, config: &Run) -> Result<(), Failure> {
    wear(tick, config)?;
    for id in active(tick, &config.producer) {
        if integer(tick, id, &config.money)? < config.close_below {
            close(tick, config, id)?;
        }
    }
    for id in active(tick, &config.producer) {
        pay(tick, config, id)?;
    }
    found(tick, config)
}

/// Each household with at least `stake` money founds a business, with chance `founding` in
/// 100,000, by moving `stake` to a new one it owns.
fn found(tick: &mut Tick<'_>, config: &Run) -> Result<(), Failure> {
    for id in active(tick, &config.owner) {
        if integer(tick, id, &config.money)? < config.stake {
            continue;
        }
        let draw = tick.random("found").for_entity(id).between(0, 99_999)?;
        if draw >= config.founding {
            continue;
        }
        let mut tx = tick.begin("found", Some(id), &[], &[])?;
        let new = tx.create_entity(&config.producer, &[("owner", Value::Reference(id))])?;
        tx.set_status(new, Status::Active)?;
        let had = integer(&tx, new, &config.money)?;
        let total = had.checked_add(config.stake).ok_or(OVERFLOW)?;
        set_whole(&mut tx, new, &config.money, total)?;
        let left = integer(&tx, id, &config.money)? - config.stake;
        set_whole(&mut tx, id, &config.money, left)?;
        commit(tx)?;
    }
    Ok(())
}

/// shortcut: one draw per unit, so the cost grows with the capital held.
fn wear(tick: &mut Tick<'_>, config: &Run) -> Result<(), Failure> {
    let chance = config.wear;
    if chance == 0 {
        return Ok(());
    }
    for id in active(tick, &config.producer) {
        let held = tick.stock(id, &config.capital)?;
        let mut worn = 0;
        if chance >= 100_000 {
            worn = held;
        } else {
            let mut draws = tick.random("wear").for_entity(id);
            for _ in 0..held {
                worn += i64::from(draws.between(0, 99_999)? < chance);
            }
        }
        if worn > 0 {
            let mut tx = tick.begin("wear", Some(id), &[], &[])?;
            tx.remove(id, &config.capital, worn)?;
            commit(tx)?;
        }
    }
    Ok(())
}

/// The business's owner if it is an active entity of the owner type, else the one recipient.
fn heir(tick: &Tick<'_>, config: &Run, business: EntityId) -> Result<EntityId, Failure> {
    if let Value::Reference(owner) = tick.property(business, "owner")?
        && active(tick, &config.owner).contains(&owner)
    {
        return Ok(owner);
    }
    recipient(tick, config)
}

/// The one active entity of the recipient type.
fn recipient(tick: &Tick<'_>, config: &Run) -> Result<EntityId, Failure> {
    let recipients = active(tick, &config.recipient);
    let &[recipient] = recipients.as_slice() else {
        return Err(format!("need one active {}", config.recipient).into());
    };
    Ok(recipient)
}

/// Pays the heir the money above `keep_per_hour` times tomorrow's hiring.
fn pay(tick: &mut Tick<'_>, config: &Run, id: EntityId) -> Result<(), Failure> {
    let keep = hiring(tick, config, id)?
        .checked_mul(config.keep_per_hour)
        .ok_or(OVERFLOW)?;
    let extra = integer(tick, id, &config.money)? - keep;
    if extra <= 0 {
        return Ok(());
    }
    let heir = heir(tick, config, id)?;
    let mut tx = tick.begin("pay", Some(id), &[heir], &[])?;
    let had = integer(&tx, heir, &config.money)?;
    let total = had.checked_add(extra).ok_or(OVERFLOW)?;
    set_whole(&mut tx, heir, &config.money, total)?;
    set_whole(&mut tx, id, &config.money, keep)?;
    commit(tx)
}

/// Gives money, good and labour to the heir and the capital to the recipient, and ends it.
fn close(tick: &mut Tick<'_>, config: &Run, id: EntityId) -> Result<(), Failure> {
    let heir = heir(tick, config, id)?;
    let recipient = recipient(tick, config)?;
    let mut tx = tick.begin("close", Some(id), &[heir, recipient], &[])?;
    let money = integer(&tx, id, &config.money)?;
    if money > 0 {
        let had = integer(&tx, heir, &config.money)?;
        set_whole(
            &mut tx,
            heir,
            &config.money,
            had.checked_add(money).ok_or(OVERFLOW)?,
        )?;
        set_whole(&mut tx, id, &config.money, 0)?;
    }
    for (resource, to) in [
        (&config.good, heir),
        (&config.capital, recipient),
        (&config.labour, heir),
    ] {
        let held = tx.stock(id, resource)?;
        if held > 0 {
            tx.transfer(id, to, resource, held)?;
        }
    }
    tx.set_status(id, Status::Ended)?;
    commit(tx)
}
