//! Businesses that plan their hiring from the capital they hold.

use econlab_kernel::{EntityId, Process, Status, Tick, Value, ValueType, World};
use econlab_model::{Category, Concept, Description, Module, Parameter, Setup};

use crate::{
    Failure, OVERFLOW, active, check, commit, daily, integer, interface, maths, optional_text,
    optional_text_parameter, period_offset, set_whole, text, text_parameter, whole,
    whole_parameter,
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
            optional_text_parameter("at"),
            optional_text_parameter("worker"),
            optional_text_parameter("wage"),
            optional_text_parameter("idle"),
            optional_text_parameter("entry_price"),
            optional_text_parameter("claim"),
            Parameter {
                default: Some(Value::Null),
                ..bounded("idle_days", i64::MAX)
            },
            Parameter {
                value_type: ValueType::Integer {
                    min: None,
                    max: None,
                },
                default: Some(Value::Null),
                ..whole_parameter("liquidation", 1, None)
            },
        ],
        description: Description {
            inputs: "Each producer's capital, hiring and money, its owner, and the parameters for wear, hiring, stake, closing and founding. With `idle_days` set, also the wage each worker asks. With `liquidation` set, also `worker` and `wage`. With `entry_price` set, also the founder's value of that property. With `claim` set to a claim type, also the open claims on each business.".to_string(),
            outputs: "Hiring set for each producer, capital worn out or built, businesses closed and founded, a count of idle runs in a row for each producer, and money paid to owners or the recipient. With `entry_price` set, also the price of each new business. With `claim` set, also the payments of arrears and principal by each closing business to its creditor, and the amounts written off. Their event kinds are `resolve` and `write_off`, declared only with `claim` set.".to_string(),
            constraints: "Money is conserved, except that with `claim` set the payments to creditors are destroyed; a business closes when its money falls below a threshold, and all it holds goes to its owner or the recipient. With `idle_days` above 0, a business also closes after that many runs in a row with no good and less money than the lowest wage asked by a worker still holding labour; null or 0 means never. With `liquidation` set, a closing business first sells its capital at that percent of replacement cost (`labour_per_capital` times the lowest wage asked by a worker holding labour) to active businesses holding no good. The proceeds go to the heir (with `claim` set, to the business itself) and the unsold units to the recipient. Capital is conserved. A buyer spends only money above what tomorrow's hiring needed before the purchase, judged before buying, so its money does not go below 0. Nothing is sold if no worker holds labour. A buyer left short of money closes next run at the earliest. With `claim` set, a closing business first pays its open claims from its money, arrears first, then principal. Each payment is destroyed, since the creditor is an issuer. What is not paid is written off: the claim ends and the creditor's equity falls, with no money destroyed. Interest accrued since the last servicing is forgiven, remainder included, so a business that closes the day before servicing escapes up to one period's interest (about 20 on 5,000 at 5% over 30 days). With `liquidation` set, each sale lowers each claim's `pledged` to the units still held. If anything is written off, the heir gets no money, good or labour: they go to the recipient. A closing business whose open claims have more than one creditor stops the run, naming the claims, until ticket 126 handles several creditors.".to_string(),
            information: "A business sees its own capital, money and sales; a household sees only its own money. With `claim` set, a business sees its own open claims and what each still owes. With `idle_days` set, a business also sees the posted wages of workers holding labour. With `liquidation` set, it sees the same wages. With `entry_price` set, a founder uses only its own value of that property, and no other prices, though that value may itself come from prices the founder has observed.".to_string(),
            randomness: "Uses the streams `wear` and `found`, each keyed by the business or household, so results do not depend on visiting order. With `liquidation` set, the stream `liquidation` puts the closing businesses in random order, and the buyers for each in an order keyed by that closing business.".to_string(),
            failure: "Refuses to install if types or resources clash, a property is missing or not a valid minimum, or there is not exactly one recipient. With `claim` set, it also refuses an unknown claim type or one without `creditor`, `debtor`, `principal`, `arrears` or `remainder`. Stops the run with an error if an amount overflows or no single active recipient exists when one is needed. With `claim` set, it stops the run, naming the claims, if a closing business owes more than one creditor, and with an error if a claim's creditor is not a reference. With `idle_days` above 0, also refuses if `worker`, `wage` or `idle` is missing, the worker type is unknown, `wage` is not a whole property of it, or `idle` is not a changeable whole number from 0 on the producer. With `liquidation` set, also refuses a value outside 1 to 100, or a missing `worker` or `wage`. An `at` that is not `start`, `end` or null is refused. With `entry_price` set, it also refuses if the owner's property is not a required whole number or the producer has no changeable whole-number `price`.".to_string(),
            rule: "A business hires according to the capital it holds and invests more when it sells out. Each period capital wears out by chance, then (when `idle_days` is set) each idle business counts another run in a row and closes at `idle_days`, a business short of money closes and passes everything on (with `liquidation` set, after selling its capital to businesses that hold no good; with `claim` set, after paying its open claims and writing off what they do not cover), it pays out what it holds above what tomorrow's hiring needs, and a rich household may found a new one. `at` picks the tick of each period: `start` the first, `end` (the default, also when `at` is null) the last. A period of one tick ignores it. It moves only this periodic run (wear, closing, paying out and founding), not the daily plan and build. With `entry_price` set, a new business opens with its `price` at its founder's value of that property, and a founder whose value is 0 or less does not found that period and keeps its money.".to_string(),
            source: "EconLab design; no published source.".to_string(),
            concepts: vec![
                (Concept::DecisionMaking, "A business plans its hiring from its capital and invests when it sells out.".to_string()),
                (Concept::Stochasticity, "Wear of capital and the founding of businesses are drawn by chance.".to_string()),
            ],
        },
        repeatable: false,
        install: |setup| {
            setup.declare_events(&["plan", "build", "found", "wear", "pay", "close"]);
            let idle_days = match setup.parameter("idle_days") {
                Some(Value::Integer(days)) => *days,
                _ => 0,
            };
            if idle_days > 0 {
                setup.declare_events(&["idle"]);
            }
            if matches!(setup.parameter("liquidation"), Some(Value::Integer(_))) {
                setup.declare_events(&["liquidate"]);
            }
            let claim = optional_text(setup, "claim");
            if let Some(name) = &claim {
                let Some(found) = setup.world().entity_type(name) else {
                    return Err(format!("claim type {name} does not exist").into());
                };
                for property in ["creditor", "debtor", "principal", "arrears", "remainder"] {
                    if !found.properties.iter().any(|p| p.name == property) {
                        return Err(format!("claim type {name} has no property {property}").into());
                    }
                }
            }
            if claim.is_some() {
                setup.declare_events(&["resolve", "write_off"]);
            }
            let offset = period_offset(setup)?;
            let every = text(setup, "every")?;
            let mut config = Run {
                producer: text(setup, "producer")?,
                owner: text(setup, "owner")?,
                recipient: text(setup, "recipient")?,
                labour: text(setup, "labour")?,
                good: text(setup, "good")?,
                capital: text(setup, "capital")?,
                money: text(setup, "money")?,
                wear: whole(setup, "wear")?,
                close_below: whole(setup, "close_below")?,
                keep_per_hour: whole(setup, "keep_per_hour")?,
                stake: whole(setup, "stake")?,
                founding: whole(setup, "founding")?,
                hours_per_capital: whole(setup, "hours_per_capital")?,
                labour_per_capital: whole(setup, "labour_per_capital")?,
                invest: whole(setup, "invest")?,
                idle: None,
                liquidation: None,
                entry_price: optional_text(setup, "entry_price"),
                pledges: claim.as_ref().is_some_and(|name| {
                    let found = setup.world().entity_type(name);
                    found.is_some_and(|t| t.properties.iter().any(|p| p.name == "pledged"))
                }),
                claim,
            };
            refuse_unusable(setup, &config, &every)?;
            if idle_days > 0 {
                config.idle = Some(idle_setup(setup, &config.producer, idle_days)?);
            }
            if let Some(Value::Integer(percent)) = setup.parameter("liquidation") {
                let percent = *percent;
                // Checked here, not by the declared range, so the refusal names the parameter.
                if !(1..=100).contains(&percent) {
                    return Err(format!("liquidation must be from 1 to 100, not {percent}").into());
                }
                let (worker, wage) = worker_wage(setup, "liquidation")?;
                config.liquidation = Some(Liquidation {
                    percent,
                    worker,
                    wage,
                });
            }
            let (building, planning) = (config.clone(), config.clone());
            setup.add_process(daily("build", "planning", move |tick| {
                build(tick, &building)
            }));
            // By default the last tick of each period, the one whose number is a multiple of its
            // length; `at` = `start` moves it to the first.
            setup.add_process(Process {
                name: "run".to_string(),
                phase: "settlement".to_string(),
                every,
                offset,
                run: Box::new(move |tick| run(tick, &config)),
            });
            setup.add_process(daily("plan", "policy", move |tick| plan(tick, &planning)));
            Ok(())
        },
    }
}

/// Refuses, saying why, what the module cannot run on.
fn refuse_unusable(setup: &mut Setup<'_>, config: &Run, every: &str) -> Result<(), Failure> {
    if setup.ticks(every).is_none() {
        return Err(format!("{every} is not a unit or period of the calendar").into());
    }
    let world = setup.world();
    let Run {
        producer,
        owner,
        recipient,
        labour,
        good,
        capital,
        money,
        ..
    } = config;
    let types = [
        ("producer", producer),
        ("owner", owner),
        ("recipient", recipient),
    ];
    for (at, first) in types.into_iter().enumerate() {
        for second in types.into_iter().skip(at + 1) {
            check::different("type", (first.0, first.1), (second.0, second.1))?;
        }
    }
    let kinds = [("labour", labour), ("good", good), ("capital", capital)];
    for (at, first) in kinds.into_iter().enumerate() {
        for second in kinds.into_iter().skip(at + 1) {
            check::different("resource", (first.0, first.1), (second.0, second.1))?;
        }
    }
    for (_, resource) in kinds {
        check::transferable(world, resource)?;
    }
    check::transformable(world, labour)?;
    check::transformable(world, capital)?;
    if !check::resource(world, capital)?.storable {
        return Err(format!("resource {capital} is not storable").into());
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
            .find(|property| property.name == *money)
    });
    if starts_with.is_some_and(|property| property.default != Value::Integer(0).into()) {
        return Err(format!("property {money} of type {producer} must default to 0").into());
    }
    if let Some(entry) = &config.entry_price {
        check::any_whole(world, owner, entry)?;
        check::changeable_whole(world, producer, "price")?;
    }
    let recipients = active(world, recipient);
    if recipients.len() != 1 {
        let found = recipients.len();
        return Err(format!("need one active {recipient}, found {found}").into());
    }
    Ok(())
}

/// With `idle_days` above 0, the idle settings, or a refusal of a missing `worker`, `wage` or
/// `idle`, or of a property that cannot hold what the module reads or writes.
fn idle_setup(setup: &mut Setup<'_>, producer: &str, days: i64) -> Result<Idle, Failure> {
    let [worker, wage, idle] = required(setup, "idle_days", ["worker", "wage", "idle"])?;
    let world = setup.world();
    check::entity_type(world, &worker, &[&wage], &[])?;
    check::entity_type(world, producer, &[&idle], &[&idle])?;
    check::minimum(world, producer, &idle, 0)?;
    Ok(Idle {
        worker,
        wage,
        idle,
        days,
    })
}

/// The `worker` type and its `wage` property, or a refusal naming the parameter `by` that needs
/// them and each one missing, or of a worker type that cannot hold the wage.
fn worker_wage(setup: &mut Setup<'_>, by: &str) -> Result<(String, String), Failure> {
    let [worker, wage] = required(setup, by, ["worker", "wage"])?;
    check::entity_type(setup.world(), &worker, &[&wage], &[])?;
    Ok((worker, wage))
}

/// The text parameters `names`, or a refusal naming the parameter `by` that needs them and
/// each one missing.
fn required<const N: usize>(
    setup: &Setup<'_>,
    by: &str,
    names: [&str; N],
) -> Result<[String; N], Failure> {
    let values = names.map(|name| optional_text(setup, name));
    if values.iter().any(Option::is_none) {
        let missing: Vec<_> = names
            .iter()
            .zip(&values)
            .filter(|(_, value)| value.is_none())
            .map(|(name, _)| *name)
            .collect();
        return Err(format!("{by} needs {}", missing.join(", ")).into());
    }
    Ok(values.map(Option::unwrap_or_default))
}

/// The hours of labour the capital of a business employs each day.
fn capacity(world: &World, config: &Run, id: EntityId) -> Result<i64, Failure> {
    let held = world.stock(id, &config.capital)?;
    Ok(held.checked_mul(config.hours_per_capital).ok_or(OVERFLOW)?)
}

/// What a business hires tomorrow: its capacity (capital times `hours_per_capital`), and above
/// it `invest`% of that (at least `labour_per_capital`) when it sold out.
fn hiring(world: &World, config: &Run, id: EntityId) -> Result<i64, Failure> {
    let capacity = capacity(world, config, id)?;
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
fn build(tick: &mut Tick<'_>, config: &Run) -> Result<(), Failure> {
    let (labour, capital) = (&config.labour, &config.capital);
    let mut tx = tick.begin("build", None, &[], &[])?;
    for id in active(&tx, &config.producer) {
        let above = tx.stock(id, labour)? - capacity(&tx, config, id)?;
        let units = above.max(0) / config.labour_per_capital;
        if units > 0 {
            let used = units
                .checked_mul(config.labour_per_capital)
                .ok_or(OVERFLOW)?;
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
    idle: Option<Idle>,
    liquidation: Option<Liquidation>,
    /// The household property whose value a new business opens its `price` at.
    entry_price: Option<String>,
    /// The claim type whose open claims on a closing business are paid, then written off.
    claim: Option<String>,
    /// Whether the claim type has `pledged`, i.e. a lien the sale must lower.
    pledges: bool,
}

/// What closing idle businesses needs: the worker type and its wage property, the producer's
/// counter property, and the days in a row that close a business.
#[derive(Clone)]
struct Idle {
    worker: String,
    wage: String,
    idle: String,
    days: i64,
}

/// What selling the capital of a closing business needs: the percent of its value asked, and the
/// worker type and wage property that value comes from.
#[derive(Clone)]
struct Liquidation {
    percent: i64,
    worker: String,
    wage: String,
}

/// One run: Wear, then Idle, Close, Pay and Found. Idle: with `idle_days` set, a business with no
/// good and less money than the lowest wage a worker holding labour asks counts another run, and
/// closes at `idle_days` in a row. Wear: each unit of capital wears out with chance
/// `wear` in 100,000, drawn from the business's `wear` stream: one draw per unit up to
/// `maths::WEAR_LOOP_MAX` units, above that by skipping to each worn unit, so the cost follows
/// the units worn. Close: a business with less money than `close_below` gives all it has to its
/// owner, or else the recipient, and ends. Pay: a business pays what it holds above what
/// tomorrow's hiring needs. Found: households found businesses.
fn run(tick: &mut Tick<'_>, config: &Run) -> Result<(), Failure> {
    // Looked up once; it is only an error if a business needs it and there is not exactly one.
    let recipients = active(tick, &config.recipient);
    let recipient = match recipients.as_slice() {
        &[only] => Ok(only),
        _ => Err(format!("need one active {}", config.recipient)),
    };
    wear(tick, config)?;
    if let Some(liquidation) = &config.liquidation {
        liquidate(tick, config, liquidation, &recipient)?;
    } else if let Some(idle) = &config.idle {
        close_idle(tick, config, idle, &recipient, None)?;
    }
    for id in active(tick, &config.producer) {
        if config.liquidation.is_none() && integer(tick, id, &config.money)? < config.close_below {
            close(tick, config, &recipient, id)?;
        }
    }
    for id in active(tick, &config.producer) {
        pay(tick, config, &recipient, id)?;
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
        let price = match &config.entry_price {
            Some(property) => Some(integer(tick, id, property)?),
            None => None,
        };
        if price.is_some_and(|price| price <= 0) {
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
        if let Some(price) = price {
            set_whole(&mut tx, new, "price", price)?;
        }
        commit(tx)?;
    }
    Ok(())
}

fn wear(tick: &mut Tick<'_>, config: &Run) -> Result<(), Failure> {
    let chance = config.wear;
    if chance == 0 {
        return Ok(());
    }
    for id in active(tick, &config.producer) {
        let held = tick.stock(id, &config.capital)?;
        let worn = maths::worn(&mut tick.random("wear").for_entity(id), held, chance)?;
        if worn > 0 {
            let mut tx = tick.begin("wear", Some(id), &[], &[])?;
            tx.remove(id, &config.capital, worn)?;
            commit(tx)?;
        }
    }
    Ok(())
}

/// The business's owner if it is an active entity of the owner type, else the recipient.
fn heir(
    tick: &Tick<'_>,
    config: &Run,
    recipient: &Result<EntityId, String>,
    business: EntityId,
) -> Result<EntityId, Failure> {
    if let Value::Reference(owner) = tick.property(business, "owner")?
        && tick.type_name(owner).is_ok_and(|name| name == config.owner)
        && matches!(tick.status(owner), Ok(Status::Active))
    {
        return Ok(owner);
    }
    Ok(recipient.clone()?)
}

/// Pays the heir the money above `keep_per_hour` times tomorrow's hiring.
fn pay(
    tick: &mut Tick<'_>,
    config: &Run,
    recipient: &Result<EntityId, String>,
    id: EntityId,
) -> Result<(), Failure> {
    let keep = hiring(tick, config, id)?
        .checked_mul(config.keep_per_hour)
        .ok_or(OVERFLOW)?;
    let extra = integer(tick, id, &config.money)? - keep;
    if extra <= 0 {
        return Ok(());
    }
    let heir = heir(tick, config, recipient, id)?;
    let mut tx = tick.begin("pay", Some(id), &[heir], &[])?;
    let had = integer(&tx, heir, &config.money)?;
    let total = had.checked_add(extra).ok_or(OVERFLOW)?;
    set_whole(&mut tx, heir, &config.money, total)?;
    set_whole(&mut tx, id, &config.money, keep)?;
    commit(tx)
}

/// Gives money, good and labour to the heir and the capital to the recipient, and ends it. With
/// `claim` set it first resolves the open claims on the business (see `resolve`); if any is
/// written off, strict priority gives the heir nothing and the recipient takes it all.
fn close(
    tick: &mut Tick<'_>,
    config: &Run,
    recipient: &Result<EntityId, String>,
    id: EntityId,
) -> Result<(), Failure> {
    let written_off = resolve(tick, config, id)?;
    let heir = heir(tick, config, recipient, id)?;
    let recipient = recipient.clone()?;
    let heir = if written_off { recipient } else { heir };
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

/// The open claims whose debtor is `id`; none without `claim`. Refused, naming the claims, if
/// they have more than one creditor (ticket 126 will share the money among them).
fn debts(world: &World, config: &Run, id: EntityId) -> Result<Vec<EntityId>, Failure> {
    let mut owed = vec![];
    for claim in config.claim.iter().flat_map(|name| world.living(name)) {
        if world.property(claim, "debtor")? == Value::Reference(id) {
            owed.push(claim);
        }
    }
    let mut creditors = vec![];
    for claim in &owed {
        let creditor = world.property(*claim, "creditor")?;
        if !creditors.contains(&creditor) {
            creditors.push(creditor);
        }
    }
    if creditors.len() > 1 {
        return Err(format!("{id:?} owes several creditors by claims {owed:?}").into());
    }
    Ok(owed)
}

/// Pays each open claim on the closing business from its money, arrears first, destroying what
/// is paid, then writes off the rest; true if anything was written off.
fn resolve(tick: &mut Tick<'_>, config: &Run, id: EntityId) -> Result<bool, Failure> {
    if config.claim.is_none() {
        return Ok(false);
    }
    let mut written_off = false;
    for claim in debts(tick, config, id)? {
        let Value::Reference(creditor) = tick.property(claim, "creditor")? else {
            return Err("a claim's creditor must be a reference".into());
        };
        let (arrears, principal) = (
            integer(tick, claim, "arrears")?,
            integer(tick, claim, "principal")?,
        );
        let money = integer(tick, id, &config.money)?;
        let to_arrears = money.min(arrears);
        let to_principal = (money - to_arrears).min(principal);
        let paid = to_arrears + to_principal;
        let owed = arrears.checked_add(principal).ok_or(OVERFLOW)? - paid;
        if paid > 0 || owed == 0 {
            let mut tx = tick.begin("resolve", Some(id), &[creditor, claim], &[])?;
            set_whole(&mut tx, id, &config.money, money - paid)?;
            let destroyed = integer(&tx, creditor, "destroyed")?;
            set_whole(
                &mut tx,
                creditor,
                "destroyed",
                destroyed.checked_add(paid).ok_or(OVERFLOW)?,
            )?;
            set_whole(&mut tx, claim, "arrears", arrears - to_arrears)?;
            set_whole(&mut tx, claim, "principal", principal - to_principal)?;
            if owed == 0 {
                // Paid in full: the interest accrued since the last servicing is forgiven.
                set_whole(&mut tx, claim, "remainder", 0)?;
                tx.set_status(claim, Status::Ended)?;
            }
            commit(tx)?;
        }
        if owed > 0 {
            let mut tx = tick.begin("write_off", Some(id), &[creditor, claim], &[])?;
            for name in ["principal", "arrears", "remainder"] {
                set_whole(&mut tx, claim, name, 0)?;
            }
            tx.set_status(claim, Status::Ended)?;
            commit(tx)?;
            written_off = true;
        }
    }
    Ok(written_off)
}

/// Counts the runs in a row each business has had no good and less money than the lowest wage
/// asked by a worker holding labour, and closes it at `idle_days`. No such worker means
/// nobody is unable.
fn close_idle(
    tick: &mut Tick<'_>,
    config: &Run,
    Idle {
        worker,
        wage,
        idle,
        days: limit,
    }: &Idle,
    recipient: &Result<EntityId, String>,
    mut reached: Option<&mut Vec<EntityId>>,
) -> Result<(), Failure> {
    let lowest = lowest_wage(tick, &config.labour, worker, wage)?;
    for id in active(tick, &config.producer) {
        let unable = match lowest {
            Some(low) => {
                tick.stock(id, &config.good)? == 0 && integer(tick, id, &config.money)? < low
            }
            None => false,
        };
        let days = if unable {
            integer(tick, id, idle)?.checked_add(1).ok_or(OVERFLOW)?
        } else {
            0
        };
        let mut tx = tick.begin("idle", Some(id), &[], &[])?;
        set_whole(&mut tx, id, idle, days)?;
        commit(tx)?;
        if days >= *limit {
            match reached.as_deref_mut() {
                Some(closing) => closing.push(id),
                None => close(tick, config, recipient, id)?,
            }
        }
    }
    Ok(())
}

/// The lowest wage asked by an active worker holding labour, if any.
pub(crate) fn lowest_wage(
    world: &World,
    labour: &str,
    worker: &str,
    wage: &str,
) -> Result<Option<i64>, Failure> {
    let mut lowest: Option<i64> = None;
    for id in active(world, worker) {
        if world.stock(id, labour)? > 0 {
            let asked = integer(world, id, wage)?;
            lowest = Some(lowest.map_or(asked, |low| low.min(asked)));
        }
    }
    Ok(lowest)
}

/// Decides who closes (idle businesses reaching `idle_days`, and those with money below
/// `close_below`), then, in random order, sells each one's capital at `percent` of replacement
/// cost to the businesses that hold no good, and closes it. A buyer's want is fixed before any
/// sale and is the most it buys this run. With no worker holding labour, nothing is sold.
fn liquidate(
    tick: &mut Tick<'_>,
    config: &Run,
    liquidation: &Liquidation,
    recipient: &Result<EntityId, String>,
) -> Result<(), Failure> {
    let mut closing = vec![];
    if let Some(idle) = &config.idle {
        close_idle(tick, config, idle, recipient, Some(&mut closing))?;
    }
    for id in active(tick, &config.producer) {
        if integer(tick, id, &config.money)? < config.close_below && !closing.contains(&id) {
            closing.push(id);
        }
    }
    let price = match lowest_wage(tick, &config.labour, &liquidation.worker, &liquidation.wage)? {
        Some(wage) => {
            let cost = i128::from(liquidation.percent) * i128::from(config.labour_per_capital);
            Some(i64::try_from(cost * i128::from(wage) / 100)?.max(1))
        }
        None => None,
    };
    let mut buyers = vec![];
    for id in active(tick, &config.producer) {
        if price.is_some() && !closing.contains(&id) && tick.stock(id, &config.good)? == 0 {
            let hiring = hiring(tick, config, id)?;
            let more = hiring - capacity(tick, config, id)?;
            // What `pay` would hand to the heir: the money above tomorrow's hiring.
            let keep = hiring.checked_mul(config.keep_per_hour).ok_or(OVERFLOW)?;
            let spendable = integer(tick, id, &config.money)?
                .checked_sub(keep)
                .ok_or(OVERFLOW)?
                .max(0);
            buyers.push((id, more / config.labour_per_capital, spendable));
        }
    }
    tick.random("liquidation").shuffle(&mut closing);
    for seller in closing {
        // Refused before any sale is committed.
        debts(tick, config, seller)?;
        if let Some(price) = price {
            // Back in a fixed order, so the draw depends on this seller alone.
            buyers.sort_by_key(|(id, ..)| *id);
            tick.random("liquidation")
                .for_entity(seller)
                .shuffle(&mut buyers);
            for (buyer, want, spendable) in &mut buyers {
                let left = tick.stock(seller, &config.capital)?;
                let units = (*want).min(left).min(*spendable / price);
                if units > 0 {
                    sell(tick, config, recipient, (seller, *buyer), (units, price))?;
                    *want -= units;
                    *spendable -= units.checked_mul(price).ok_or(OVERFLOW)?;
                }
            }
        }
        close(tick, config, recipient, seller)?;
    }
    Ok(())
}

/// Moves `units` of capital from the seller to the buyer, and the money for them from the buyer
/// to the seller's heir.
fn sell(
    tick: &mut Tick<'_>,
    config: &Run,
    recipient: &Result<EntityId, String>,
    (seller, buyer): (EntityId, EntityId),
    (units, price): (i64, i64),
) -> Result<(), Failure> {
    // With `claim` set the seller is paid, so `resolve` can pay its creditors from the proceeds.
    let (heir, claims) = match &config.claim {
        Some(_) => (seller, debts(tick, config, seller)?),
        None => (heir(tick, config, recipient, seller)?, vec![]),
    };
    let mut related = vec![buyer, heir];
    related.extend(&claims);
    let mut tx = tick.begin("liquidate", Some(seller), &related, &[])?;
    tx.transfer(seller, buyer, &config.capital, units)?;
    // The lien follows the units: a claim pledges no more than the seller still holds.
    let left = tx.stock(seller, &config.capital)?;
    for claim in claims.iter().filter(|_| config.pledges) {
        let claim = *claim;
        let pledged = integer(&tx, claim, "pledged")?;
        set_whole(&mut tx, claim, "pledged", pledged.min(left))?;
    }
    let paid = units.checked_mul(price).ok_or(OVERFLOW)?;
    let had = integer(&tx, heir, &config.money)?;
    set_whole(
        &mut tx,
        heir,
        &config.money,
        had.checked_add(paid).ok_or(OVERFLOW)?,
    )?;
    let left = integer(&tx, buyer, &config.money)?
        .checked_sub(paid)
        .ok_or(OVERFLOW)?;
    set_whole(&mut tx, buyer, &config.money, left)?;
    commit(tx)
}
