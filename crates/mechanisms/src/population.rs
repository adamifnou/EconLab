//! People who are born, grow up, leave home, grow old and die, inside the households.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};

use econlab_kernel::{
    EntityId, Process, Status, Tick, Transaction, TransactionInfo, Value, ValueType, World,
};
use econlab_model::{Category, Concept, Description, Module, Parameter, Setup};

use crate::{
    Failure, OVERFLOW, active, check, commit, integer, optional_text_parameter, period_offset,
    set_whole, share, text, text_parameter, whole, whole_parameter,
};

/// One row of the age table.
struct Row {
    from: i64,
    births: i64,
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
                per_agent: false,
            },
            text_parameter("year"),
            text_parameter("every"),
            optional_text_parameter("at"),
            whole_parameter("adult_age", 1, None),
        ],
        description: Description {
            inputs: "The person, household, age table and recipient types, each person's born date and home, the age table's chances of birth and death, and the calendar's year and period.".to_string(),
            outputs: "New people, deaths, new households and closed households; household need and hours totals, and the goods and money of closed households passed to heirs or the recipient.".to_string(),
            constraints: "Every person lives in a household; a household with no adult closes. The age table must have a row starting at 0 and no two with the same start.".to_string(),
            information: "Each person's age and age row, and who lives in each household.".to_string(),
            randomness: "Uses the streams `death`, `birth` and `orphans`, each keyed by the person or household concerned, so results do not depend on visiting order.".to_string(),
            failure: "Refuses to install if types clash or are missing a property, the year is not a whole number of periods, the age table is wrong, there is not exactly one recipient, or a person has no valid home. Stops the run with an error if an amount overflows or no age row applies. An `at` that is not `start`, `end` or null is refused.".to_string(),
            rule: "Each period new adults found households, people die with the chance of their age row, and each living person may give birth with the chance of theirs. A household left with no adult closes and its people, goods and money pass to heirs or the recipient. `at` picks the tick of each period: `start` the first, `end` (the default, also when `at` is null) the last. A period of one tick ignores it.".to_string(),
            source: "Age-specific birth and death rates are the standard demographic life-table approach; this module is EconLab's own implementation, with no single published source.".to_string(),
            concepts: vec![
                (Concept::Stochasticity, "Births, deaths and the homes of orphans are drawn by chance.".to_string()),
                (Concept::Heterogeneity, "People differ by age, and their chances follow their age row.".to_string()),
                (Concept::Collectives, "People live in households, which close when no adult remains.".to_string()),
            ],
        },
        repeatable: false,
        install: |setup| {
            setup.declare_events(&["settle", "count", "leave", "death", "birth"]);
            let offset = period_offset(setup)?;
            let config = configure(setup)?;
            settle(setup.world(), &config)?;
            // By default the last tick of each period, the one whose number is a multiple of its
            // length; `at` = `start` moves it to the first.
            let every = text(setup, "every")?;
            setup.add_process(Process {
                name: "life".to_string(),
                phase: "demographics".to_string(),
                every,
                offset,
                run: Box::new(move |tick| life(tick, &config)),
            });
            Ok(())
        },
    }
}

/// The parameters and the calendar, once the types and the recipient have been checked.
fn configure(setup: &mut Setup<'_>) -> Result<Config, Failure> {
    let (year, every) = (text(setup, "year")?, text(setup, "every")?);
    let ticks = |setup: &Setup<'_>, name: &str| -> Result<i64, Failure> {
        let found = setup
            .ticks(name)
            .ok_or_else(|| format!("{name} is not a unit or period of the calendar"))?;
        Ok(i64::try_from(found).map_err(|_| OVERFLOW)?)
    };
    let (ticks_in_year, run) = (ticks(setup, &year)?, ticks(setup, &every)?);
    // `checked_div` also refuses a period of 0 ticks, which the kernel already does.
    let runs = ticks_in_year
        .checked_div(run)
        .filter(|runs| *runs > 0 && ticks_in_year.checked_rem(run) == Some(0));
    let Some(runs) = runs else {
        return Err(format!("{year} must be a whole number of {every}").into());
    };
    let money = match setup.parameter("money") {
        Some(Value::String(name)) => Some(name.clone()),
        _ => None,
    };
    let adult_age = whole(setup, "adult_age")?;
    let (person, household) = (text(setup, "person")?, text(setup, "household")?);
    let (ages, good) = (text(setup, "ages")?, text(setup, "good")?);
    let kind = text(setup, "recipient")?;
    // `n` runs in a year, so a draw spans `n * 100000` before the chances so far are cut.
    let span = runs.checked_mul(100_000).ok_or(OVERFLOW)?;
    let world = setup.world();
    check_types(world, [&person, &household, &ages, &kind], &good, &money)?;
    let found = active(world, &kind);
    let &[recipient] = found.as_slice() else {
        let found = found.len();
        return Err(format!("need one active {kind}, found {found}").into());
    };
    Ok(Config {
        person,
        household,
        ages,
        good,
        money,
        recipient,
        year: ticks_in_year,
        run,
        adult_age,
        span,
    })
}

/// What the types must have, since the compiler cannot say. `types` are the person, household,
/// age table and recipient types.
fn check_types(
    world: &World,
    types: [&str; 4],
    good: &str,
    money: &Option<String>,
) -> Result<(), Failure> {
    let [person, household, ages, recipient] = types;
    let named = [
        ("person", person),
        ("household", household),
        ("ages", ages),
        ("recipient", recipient),
    ];
    for (index, first) in named.into_iter().enumerate() {
        for second in named.into_iter().skip(index + 1) {
            check::different("type", first, second)?;
        }
    }
    check::transferable(world, good)?;
    check::fixed_whole(world, person, "born")?;
    check::reference(world, person, "home")?;
    check::reference(world, person, "parent")?;
    let counted = ["need", "hours"];
    check::entity_type(world, household, &counted, &counted)?;
    let table = ["from", "births", "deaths", "need", "hours"];
    check::entity_type(world, ages, &table, &[])?;
    for property in counted {
        check::minimum(world, household, property, 0)?;
    }
    for property in table {
        check::minimum(world, ages, property, 0)?;
    }
    for property in ["births", "deaths"] {
        check::maximum(world, ages, property, 100_000)?;
    }
    if let Some(money) = money {
        for held in [household, recipient] {
            check::entity_type(world, held, &[money], &[money])?;
            check::minimum(world, held, money, 0)?;
        }
    }
    Ok(())
}

/// Places the homeless in turn and counts, in one `settle` event, after checking the table and
/// the people.
fn settle(world: &mut World, config: &Config) -> Result<(), Failure> {
    let rows = rows(world, &config.ages)?;
    if rows.first().is_none_or(|row| row.from != 0) {
        return Err(format!("no row of {} has `from` 0", config.ages).into());
    }
    if rows.windows(2).any(|pair| pair[0].from == pair[1].from) {
        return Err(format!("two rows of {} have the same `from`", config.ages).into());
    }
    let active_people = active(world, &config.person);
    for id in &active_people {
        let id = *id;
        if integer(world, id, "born")? > 0 {
            return Err(format!("a {} starts with `born` above 0", config.person).into());
        }
    }
    let (people, households) = (
        unended(world, &config.person),
        active(world, &config.household),
    );
    let mut tx = world.begin(TransactionInfo {
        kind: "settle".to_string(),
        tick: 0,
        source: None,
        related: vec![],
        causes: vec![],
    })?;
    // Those without a home move in turn, in identifier order, over the households.
    let mut turn = households.iter().cycle();
    let mut housed = BTreeSet::new();
    for id in &people {
        let home = match tx.property(*id, "home")? {
            Value::Reference(home) => home,
            _ => {
                let Some(home) = turn.next() else {
                    let kind = &config.household;
                    return Err(format!("no active {kind} for a person to live in").into());
                };
                tx.set_property(*id, "home", Value::Reference(*home))?;
                *home
            }
        };
        if matches!(tx.status(*id), Ok(Status::Active)) {
            if households.binary_search(&home).is_err() {
                let kind = &config.household;
                return Err(format!("`home` of an active person is not an active {kind}").into());
            }
            housed.insert(home);
        }
    }
    if households.iter().any(|home| !housed.contains(home)) {
        return Err(format!("a {} has nobody living in it", config.household).into());
    }
    count(&mut tx, &active_people, &households, &rows, 0, config.year)?;
    commit(tx)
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
    parent: Option<EntityId>,
    adult: bool,
    was_adult: bool,
    alive: bool,
}

/// Who lives in a household, as read at the start of a run and kept current.
#[derive(Default)]
struct Home {
    adults: usize,
    /// Indices into `People::members` of the active people.
    active: BTreeSet<usize>,
    /// The inactive people who are not ended, in identifier order.
    idle: Vec<EntityId>,
}

/// The active people in identifier order, who lives in each household, and the active households
/// in identifier order.
struct People {
    members: Vec<Member>,
    homes: BTreeMap<EntityId, Home>,
    households: Vec<EntityId>,
}

impl People {
    /// The homes of the first group with anyone alive in it: the children of the dead person and
    /// those who just `moved` in with someone, their siblings, their parent. Each heir counts once,
    /// in identifier order.
    fn heirs(&self, dead: usize, moved: &[EntityId]) -> Vec<EntityId> {
        let dead = &self.members[dead];
        let alive = || self.members.iter().filter(|m| m.alive && m.home.is_some());
        let groups: [Vec<&Member>; 3] = [
            alive()
                .filter(|m| m.parent == Some(dead.id) || moved.binary_search(&m.id).is_ok())
                .collect(),
            alive()
                .filter(|m| dead.parent.is_some() && m.parent == dead.parent)
                .collect(),
            alive().filter(|m| Some(m.id) == dead.parent).collect(),
        ];
        let first = groups.into_iter().find(|group| !group.is_empty());
        first.map_or(vec![], |group| {
            group.iter().filter_map(|m| m.home).collect()
        })
    }

    fn read(tick: &Tick<'_>, config: &Config, t: i64) -> Result<People, Failure> {
        let before = t.checked_sub(config.run).ok_or(OVERFLOW)?;
        let adult_at = |lived: i64| lived / config.year >= config.adult_age;
        let mut members = vec![];
        let mut homes: BTreeMap<EntityId, Home> = BTreeMap::new();
        for id in active(tick, &config.person) {
            let reference = |name| match tick.property(id, name) {
                Ok(Value::Reference(found)) => Ok(Some(found)),
                Ok(_) => Ok(None),
                Err(refused) => Err(refused),
            };
            let (home, parent) = (reference("home")?, reference("parent")?);
            let born = integer(tick, id, "born")?;
            let lived = lived(t, born)?;
            let adult = adult_at(lived);
            if let Some(home) = home {
                let at = homes.entry(home).or_default();
                at.adults += usize::from(adult);
                at.active.insert(members.len());
            }
            members.push(Member {
                id,
                lived,
                home,
                parent,
                adult,
                was_adult: adult_at(self::lived(before, born)?),
                alive: true,
            });
        }
        for id in unended(tick, &config.person) {
            let idle = !matches!(tick.status(id), Ok(Status::Active));
            if let (true, Ok(Value::Reference(home))) = (idle, tick.property(id, "home")) {
                homes.entry(home).or_default().idle.push(id);
            }
        }
        let households = active(tick, &config.household);
        Ok(People {
            members,
            homes,
            households,
        })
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
    give_birth(tick, config, &people, &rows, t)?;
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
    for (index, member) in people.members.iter_mut().enumerate() {
        let Some(home) = member.home else { continue };
        let at_home = people.homes.entry(home).or_default();
        if !member.adult || member.was_adult || at_home.adults < 2 {
            continue;
        }
        at_home.adults -= 1;
        at_home.active.remove(&index);
        let mut tx = tick.begin("leave", Some(member.id), &[], &[])?;
        let founded = tx.create_entity(&config.household, &[])?;
        tx.set_status(founded, Status::Active)?;
        tx.set_property(member.id, "home", Value::Reference(founded))?;
        commit(tx)?;
        people.homes.insert(
            founded,
            Home {
                adults: 1,
                active: BTreeSet::from([index]),
                idle: vec![],
            },
        );
        people.households.push(founded);
        member.home = Some(founded);
    }
    Ok(())
}

/// Step 2: each person dies by the chance of their age row. A household left without an adult
/// closes.
fn die(
    tick: &mut Tick<'_>,
    config: &Config,
    people: &mut People,
    rows: &[Row],
) -> Result<(), Failure> {
    for index in 0..people.members.len() {
        let member = &mut people.members[index];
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
        let (id, home, adult) = (member.id, member.home, member.adult);
        member.alive = false;
        let Some(home) = home else {
            bury(tick, id)?;
            continue;
        };
        let at_home = people.homes.entry(home).or_default();
        at_home.adults -= usize::from(adult);
        at_home.active.remove(&index);
        if at_home.adults > 0 {
            bury(tick, id)?;
        } else {
            close(tick, config, people, index, home)?;
        }
    }
    Ok(())
}

/// Ends the dead person's household, whose last adult has died. Those left in it, active or not,
/// move together to a new home, or the household stays open if there is nowhere to go. Its goods
/// and money go to the heirs, or to the recipient if there are none.
fn close(
    tick: &mut Tick<'_>,
    config: &Config,
    people: &mut People,
    dead: usize,
    home: EntityId,
) -> Result<(), Failure> {
    let id = people.members[dead].id;
    // Nowhere to go for those left: the household stays open.
    let nobody_left = people
        .homes
        .get(&home)
        .is_none_or(|at| at.active.is_empty() && at.idle.is_empty());
    if !nobody_left && matches!(people.households.as_slice(), [only] if *only == home) {
        return bury(tick, id);
    }
    let (left, idle): (Vec<usize>, Vec<EntityId>) = match people.homes.get(&home) {
        Some(at_home) => (
            at_home.active.iter().copied().collect(),
            at_home.idle.clone(),
        ),
        None => (vec![], vec![]),
    };
    let mut target = None;
    if !left.is_empty() || !idle.is_empty() {
        target = new_home(tick, people, id, home)?;
        let Some(target) = target else {
            return bury(tick, id);
        };
        for n in &left {
            people.members[*n].home = Some(target);
        }
        let at_target = people.homes.entry(target).or_default();
        at_target.active.extend(&left);
        at_target.idle.extend(&idle);
        at_target.idle.sort_unstable();
    }
    people.homes.remove(&home);
    if let Ok(at) = people.households.binary_search(&home) {
        people.households.remove(at);
    }
    let moved: Vec<EntityId> = left.iter().map(|n| people.members[*n].id).collect();
    let mut heirs = people.heirs(dead, &moved);
    if heirs.is_empty() {
        heirs.push(config.recipient);
    }
    let money = match &config.money {
        Some(name) => integer(tick, home, name)?,
        None => 0,
    };
    let goods = tick.stock(home, &config.good)?;
    // Nothing is drawn for an amount of 0.
    let draw = |stream: &str, amount: i64| {
        if amount == 0 {
            return Ok(vec![]);
        }
        let last = i64::try_from(heirs.len() - 1).map_err(|_| OVERFLOW)?;
        let u = tick.random(stream).for_entity(id).between(0, last)?;
        Ok::<_, Failure>(share::split(&vec![1; heirs.len()], amount, u))
    };
    let (money_shares, goods_shares) = (draw("money", money)?, draw("goods", goods)?);
    let mut tx = tick.begin("death", Some(id), &[], &[])?;
    tx.set_status(id, Status::Ended)?;
    if let Some(target) = target {
        for moving in moved.iter().chain(&idle) {
            tx.set_property(*moving, "home", Value::Reference(target))?;
        }
    }
    for (number, heir) in heirs.iter().enumerate() {
        let shares = (
            money_shares.get(number).copied().unwrap_or(0),
            goods_shares.get(number).copied().unwrap_or(0),
        );
        give(&mut tx, config, home, *heir, shares)?;
    }
    tx.set_status(home, Status::Ended)?;
    commit(tx)
}

/// Step 3: each person still alive may give birth, by the chance of their age row. The newborn
/// is a person of this tick, in the parent's household.
fn give_birth(
    tick: &mut Tick<'_>,
    config: &Config,
    people: &People,
    rows: &[Row],
    t: i64,
) -> Result<(), Failure> {
    for member in people.members.iter().filter(|m| m.alive) {
        let Some(home) = member.home else { continue };
        let chance = row_at(rows, member.lived / config.year)?.births;
        let draw = tick
            .random("birth")
            .for_entity(member.id)
            .between(0, config.span - 1)?;
        if draw >= chance {
            continue;
        }
        let mut tx = tick.begin("birth", Some(member.id), &[], &[])?;
        let baby = tx.create_entity(
            &config.person,
            &[
                ("born", Value::Integer(t)),
                ("parent", Value::Reference(member.id)),
                ("home", Value::Reference(home)),
            ],
        )?;
        tx.set_status(baby, Status::Active)?;
        commit(tx)?;
    }
    Ok(())
}

/// Ends a person whose household stays as it is.
fn bury(tick: &mut Tick<'_>, id: EntityId) -> Result<(), Failure> {
    let mut tx = tick.begin("death", Some(id), &[], &[])?;
    tx.set_status(id, Status::Ended)?;
    commit(tx)
}

/// Where those left in the dead person's household go: the home of their oldest living adult
/// child, else a household drawn among the others. `None` if there is no other household.
fn new_home(
    tick: &Tick<'_>,
    people: &People,
    dead: EntityId,
    home: EntityId,
) -> Result<Option<EntityId>, Failure> {
    let oldest = people
        .members
        .iter()
        .filter(|m| m.alive && m.adult && m.parent == Some(dead))
        .min_by_key(|m| (Reverse(m.lived), m.id))
        .and_then(|m| m.home);
    if oldest.is_some() {
        return Ok(oldest);
    }
    let others: Vec<_> = people
        .households
        .iter()
        .filter(|other| **other != home)
        .collect();
    let Some(last) = others.len().checked_sub(1) else {
        return Ok(None);
    };
    let last = i64::try_from(last).map_err(|_| OVERFLOW)?;
    let at = tick.random("orphans").for_entity(dead).between(0, last)?;
    Ok(others.get(usize::try_from(at)?).map(|other| **other))
}

/// Moves money and goods from one household to another, leaving out an amount of 0.
fn give(
    tx: &mut Transaction<'_>,
    config: &Config,
    from: EntityId,
    to: EntityId,
    (money, goods): (i64, i64),
) -> Result<(), Failure> {
    if goods > 0 {
        tx.transfer(from, to, &config.good, goods)?;
    }
    if let (Some(name), true) = (&config.money, money > 0) {
        let had = integer(tx, to, name)?;
        set_whole(tx, to, name, had.checked_add(money).ok_or(OVERFLOW)?)?;
        let left = integer(tx, from, name)? - money;
        set_whole(tx, from, name, left)?;
    }
    Ok(())
}

/// The age table, from the active rows, in order of `from`.
fn rows(world: &World, ages: &str) -> Result<Vec<Row>, Failure> {
    let mut rows = vec![];
    for id in active(world, ages) {
        rows.push(Row {
            from: integer(world, id, "from")?,
            births: integer(world, id, "births")?,
            deaths: integer(world, id, "deaths")?,
            need: integer(world, id, "need")?,
            hours: integer(world, id, "hours")?,
        });
    }
    rows.sort_by_key(|row| row.from);
    Ok(rows)
}

/// The people who are not ended, in identifier order.
fn unended(world: &World, person: &str) -> Vec<EntityId> {
    world.living(person).collect()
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

/// Sets each active household's `need` and `hours` to the totals of the active `people` living in
/// it, in one pass.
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
