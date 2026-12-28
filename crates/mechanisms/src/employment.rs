//! One employer per worker: workers' labour goes to the employer each day.

use econlab_kernel::{EntityId, Process, Status, Tick, Value, World};
use econlab_model::{Category, Concept, Description, Module};

use crate::{
    Failure, OVERFLOW, active, check, commit, daily, integer, optional_text,
    optional_text_parameter, period_offset, set_whole, text, text_parameter,
};

pub(crate) fn module() -> Module {
    Module {
        id: "employment".to_string(),
        version: 1,
        categories: vec![Category::Behavior],
        provides: vec![],
        requires: vec![],
        conflicts: vec![
            "posted_prices".to_string(),
            "adjusting_prices".to_string(),
            "subsistence".to_string(),
            "random_need".to_string(),
        ],
        parameters: vec![
            text_parameter("worker"),
            text_parameter("firm"),
            text_parameter("labour"),
            text_parameter("money"),
            text_parameter("every"),
            optional_text_parameter("at"),
            optional_text_parameter("cut"),
            optional_text_parameter("cut_size"),
        ],
        description: Description {
            inputs: "Each worker's employer, hours, worked, income and jobless properties and money, each firm's money and wage, the names of the worker and firm types, the labour resource and the money property, and the pay period `every`, with `at` that can only be `end` or null, and an optional `cut_size`, the name of a whole-number firm property. A firm's employees and vacancies properties must exist; vacancies is only checked to exist, for hiring rules, and employees is written, not read.".to_string(),
            outputs: "Labour added to each employer each day; each worker's worked, jobless, income and employer (set to none when it links to a closed firm or anything that is not a firm); each firm's employees; wages moved from firm to worker at each period's end; and, from a firm that cannot pay, a `wage_cut` event whose first wage change is the cut (old to new); with `cut_size` set, each firm's property of that name is set at each pay to the size of its cut in parts per million, rounded down (0 if it did not cut), before any `cut` = `period` undo; with `cut` = `period` a second change sets the wage back, so the posted wage is unchanged. `income` and `jobless` are read on the period's last tick, after `settlement`.".to_string(),
            constraints: "Money is conserved: wages move from firm to worker and never exceed what the firm holds, and any remainder stays in the firm. Labour reaches only an active firm. The conflicts are whole modules, posted_prices, adjusting_prices, subsistence and random_need, whatever resource they use.".to_string(),
            information: "A worker's own employer and hours; a firm sees its own money, wage and linked workers; nobody sees prices or other firms.".to_string(),
            randomness: "It uses no random streams.".to_string(),
            failure: "Refuses to install if a type or resource is missing, lacks a needed property, `cut_size` names a property that is not a writable whole number of the firm type, or conflicts with posted_prices, adjusting_prices, subsistence or random_need. Stops the run with an error if an amount overflows.".to_string(),
            rule: "Each day an employed worker's hours of labour go to its employer, and an unemployed worker supplies none; a link to a closed firm or to anything that is not a firm is set to none. At each period's end the employer then linked pays each linked worker the wage in proportion to the days the worker was linked in the period, all of them, whichever firm it served; a worker unlinked before the period end is paid nothing for that period, so hiring modules should move links accordingly. A firm that cannot pay the whole bill pays each worker its due scaled by its money over the bill, rounded down, keeps the remainder, and cuts its wage in the same proportion, to at least 1, in a `wage_cut` event carrying the old and new wage. With `cut_size` set, each pay writes the cut's size, (old wage - new wage) x 1,000,000 / old wage rounded down, to each active firm, 0 if it did not cut; no draws, no money moved. With `cut` = `period` the cut applies to this period's pay only: the `wage_cut` event records the old and new wage but the wage is left unchanged, so modules that set wages (vacancy_wage) may run before or after it. `at` is `end` (the default, also when `at` is null): pay follows the period's last working tick, so `start` is refused.".to_string(),
            source: "EconLab design; no published source.".to_string(),
            concepts: vec![
                (Concept::DecisionMaking, "A firm that cannot pay its wage bill decides to cut the wage.".to_string()),
                (Concept::Heterogeneity, "Each worker has its own hours and employer, and each firm its own wage.".to_string()),
            ],
        },
        repeatable: false,
        install: |setup| {
            setup.declare_events(&["work", "pay", "wage_cut"]);
            let offset = period_offset(setup)?;
            if optional_text(setup, "at").as_deref() == Some("start") {
                return Err("at = start is refused: pay must follow the period's last tick".into());
            }
            let every = text(setup, "every")?;
            let worker = text(setup, "worker")?;
            let firm = text(setup, "firm")?;
            let labour = text(setup, "labour")?;
            let money = text(setup, "money")?;
            // Whether a cut applies to this period's pay only.
            let period_cut = match optional_text(setup, "cut").as_deref() {
                None | Some("lasting") => false,
                Some("period") => true,
                Some(other) => {
                    return Err(format!("cut must be lasting or period, not {other:?}").into());
                }
            };
            let cut_size = optional_text(setup, "cut_size");
            let world = setup.world();
            check::different("type", ("worker", &worker), ("firm", &firm))?;
            check::resource(world, &labour)?;
            check::entity_type(
                world,
                &worker,
                &[&money, "hours", "worked", "income"],
                &[&money, "worked", "income"],
            )?;
            check::entity_type(
                world,
                &firm,
                &[&money, "wage", "employees", "vacancies"],
                &[&money, "wage", "employees"],
            )?;
            if let Some(name) = &cut_size {
                check::entity_type(world, &firm, &[name], &[name])
                    .map_err(|why| format!("cut_size: {why}"))?;
            }
            check::reference(world, &worker, "employer")?;
            check::flag(world, &worker, "jobless")?;
            let ticks = setup
                .ticks(&every)
                .filter(|ticks| *ticks > 0)
                .ok_or_else(|| format!("{every} is not a unit or period of the calendar"))?;
            check::transferable(setup.world(), &labour)?;
            let names = Names { worker, firm, labour, money, period_cut, cut_size };
            let paying = names.clone();
            setup.add_process(daily("work", "planning", move |tick| {
                work(tick, &names, ticks)
            }));
            setup.add_process(Process {
                name: "pay".to_string(),
                phase: "settlement".to_string(),
                every,
                offset,
                run: Box::new(move |tick| pay(tick, &paying, ticks)),
            });
            Ok(())
        },
    }
}

/// The firm a worker is linked to: its employer if that is an active entity of the firm type.
fn employer_of(world: &World, id: EntityId, firm: &str) -> Result<Option<EntityId>, Failure> {
    let Value::Reference(employer) = world.property(id, "employer")? else {
        return Ok(None);
    };
    let linked = world.type_name(employer).is_ok_and(|name| name == firm)
        && matches!(world.status(employer), Ok(Status::Active));
    Ok(linked.then_some(employer))
}

/// Each worker counts the tick it is linked or jobless (both start afresh on a period's first
/// tick), and an employed worker's hours of labour go straight to its employer.
fn work(tick: &mut Tick<'_>, names: &Names, ticks: u64) -> Result<(), Failure> {
    let first = (tick.number() - 1) % ticks == 0;
    let mut tx = tick.begin("work", None, &[], &[])?;
    let mut staff: Vec<(EntityId, i64)> = active(&tx, &names.firm)
        .into_iter()
        .map(|firm| (firm, 0))
        .collect();
    for id in active(&tx, &names.worker) {
        let mut worked = if first {
            0
        } else {
            integer(&tx, id, "worked")?
        };
        let mut jobless = !first && tx.property(id, "jobless")? == Value::Boolean(true);
        if let Some(employer) = employer_of(&tx, id, &names.firm)? {
            worked = worked.checked_add(1).ok_or(OVERFLOW)?;
            if let Some((_, count)) = staff.iter_mut().find(|(firm, _)| *firm == employer) {
                *count = count.checked_add(1).ok_or(OVERFLOW)?;
            }
            let hours = integer(&tx, id, "hours")?;
            if hours > 0 {
                tx.add(id, &names.labour, hours)?;
                tx.transfer(id, employer, &names.labour, hours)?;
            }
        } else {
            jobless = true;
            // A link to a closed firm, or to anything not a firm, is cut.
            if tx.property(id, "employer")? != Value::Null {
                tx.set_property(id, "employer", Value::Null)?;
            }
        }
        set_whole(&mut tx, id, "worked", worked)?;
        if tx.property(id, "jobless")? != Value::Boolean(jobless) {
            tx.set_property(id, "jobless", Value::Boolean(jobless))?;
        }
    }
    for (firm, count) in staff {
        set_whole(&mut tx, firm, "employees", count)?;
    }
    commit(tx)
}

/// Each firm pays each linked worker the wage for the ticks it was linked this period, and the
/// worker's `income` is what it was paid. A firm whose money is below that bill pays each linked
/// worker its due scaled by money over bill instead and cuts its wage in the same proportion (at least 1).
fn pay(tick: &mut Tick<'_>, names: &Names, ticks: u64) -> Result<(), Failure> {
    let ticks = i64::try_from(ticks).map_err(|_| OVERFLOW)?;
    let money = &names.money;
    let mut linked = Vec::new();
    for id in active(tick, &names.worker) {
        linked.push((id, employer_of(tick, id, &names.firm)?));
    }
    let mut cuts = Vec::new();
    let mut tx = tick.begin("pay", None, &[], &[])?;
    for (id, employer) in &linked {
        if employer.is_none() {
            set_whole(&mut tx, *id, "income", 0)?;
        }
    }
    for firm in active(&tx, &names.firm) {
        let team: Vec<EntityId> = linked
            .iter()
            .filter(|(_, employer)| *employer == Some(firm))
            .map(|(id, _)| *id)
            .collect();
        let wage = integer(&tx, firm, "wage")?;
        let mut dues = Vec::new();
        let mut bill = 0_i64;
        for id in &team {
            let due = wage
                .checked_mul(integer(&tx, *id, "worked")?)
                .ok_or(OVERFLOW)?
                / ticks;
            bill = bill.checked_add(due).ok_or(OVERFLOW)?;
            dues.push(due);
        }
        let held = integer(&tx, firm, money)?;
        let mut ppm = 0_i64;
        if held < bill {
            // Here the bill is above `held`, so above 0. Each due is scaled by held / bill.
            let scale = |amount: i64| -> Result<i64, Failure> {
                Ok(i64::try_from(
                    i128::from(amount) * i128::from(held) / i128::from(bill),
                )?)
            };
            for due in &mut dues {
                *due = scale(*due)?;
            }
            let new = scale(wage)?.max(1);
            ppm = i64::try_from(
                i128::from(wage.checked_sub(new).ok_or(OVERFLOW)?) * 1_000_000 / i128::from(wage),
            )?;
            cuts.push((firm, wage, new));
        }
        if let Some(name) = &names.cut_size {
            set_whole(&mut tx, firm, name, ppm)?;
        }
        let paid = dues
            .iter()
            .try_fold(0_i64, |total, due| total.checked_add(*due))
            .ok_or(OVERFLOW)?;
        for (id, due) in team.iter().zip(dues) {
            let had = integer(&tx, *id, money)?;
            set_whole(&mut tx, *id, money, had.checked_add(due).ok_or(OVERFLOW)?)?;
            set_whole(&mut tx, *id, "income", due)?;
        }
        set_whole(
            &mut tx,
            firm,
            money,
            held.checked_sub(paid).ok_or(OVERFLOW)?,
        )?;
    }
    commit(tx)?;
    for (firm, old, wage) in cuts {
        let mut tx = tick.begin("wage_cut", Some(firm), &[], &[])?;
        set_whole(&mut tx, firm, "wage", wage)?;
        if names.period_cut {
            // A period-only cut is announced by the event, then undone at once.
            set_whole(&mut tx, firm, "wage", old)?;
        }
        commit(tx)?;
    }
    Ok(())
}

/// The names the module works with.
#[derive(Clone)]
struct Names {
    worker: String,
    firm: String,
    labour: String,
    money: String,
    period_cut: bool,
    cut_size: Option<String>,
}
