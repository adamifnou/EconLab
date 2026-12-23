//! Firms keep a buffer of their wage bill and pay the rest to households in proportion to money.

use econlab_kernel::{Process, Tick};
use econlab_model::{Category, Concept, Description, Module};

use crate::{
    Failure, OVERFLOW, active, check, commit, integer, optional_text_parameter, period_offset,
    set_whole, share, text, text_parameter, whole, whole_parameter,
};

pub(crate) fn module() -> Module {
    Module {
        id: "payout".to_string(),
        version: 1,
        categories: vec![Category::Behavior],
        provides: vec![],
        requires: vec![],
        conflicts: vec![],
        parameters: vec![
            text_parameter("holder"),
            text_parameter("firm"),
            text_parameter("money"),
            text_parameter("every"),
            optional_text_parameter("at"),
            whole_parameter("buffer_ppm", 0, Some(0)),
        ],
        description: Description {
            inputs: "Each holder's money, each firm's money, wage and employees properties, the names of the holder and firm types and the money property, the pay period `every`, with `at` that can be `start` or `end` (the default, also when `at` is null), and `buffer_ppm`, the share of a firm's wage bill it keeps, in parts per million (default 0, no buffer). It must run after the wages are paid, so list it after `employment`.".to_string(),
            outputs: "Each firm's money falls by its profit and each holder's rises by its share of all profits, once each period, in a `payout` event.".to_string(),
            constraints: "Money is conserved: what firms pay out is exactly what holders receive, and no firm pays out more than it holds above its buffer. A firm never pays out when its money is at or below its buffer. When holders hold no money, nothing is paid.".to_string(),
            information: "Each firm sees its own money, wage and employees; the payout shares depend on every holder's money.".to_string(),
            randomness: "Uses one stream, `payout`, to decide by chance who gets the units that do not divide evenly; none when nothing is paid.".to_string(),
            failure: "Refuses to install if a type is missing or lacks a needed property. Stops the run with an error if an amount overflows.".to_string(),
            rule: "At the period's `end` (or `start`, by `at`) each active firm sets aside a buffer of `buffer_ppm` millionths of its wage times its employees, rounded down, and its profit is its money above that buffer, or 0. All profits form one pool, shared among the active holders in proportion to their money by chance-rounded shares that add up to the pool. The firm pays its profit; each holder receives its share.".to_string(),
            source: "EconLab design; no published source.".to_string(),
            concepts: vec![
                (Concept::DecisionMaking, "A firm decides how much of its money to keep as a buffer and how much to pay out.".to_string()),
            ],
        },
        install: |setup| {
            setup.declare_events(&["payout"]);
            let offset = period_offset(setup)?;
            let every = text(setup, "every")?;
            let holder = text(setup, "holder")?;
            let firm = text(setup, "firm")?;
            let money = text(setup, "money")?;
            let buffer = whole(setup, "buffer_ppm")?;
            let world = setup.world();
            check::different("type", ("holder", &holder), ("firm", &firm))?;
            check::entity_type(world, &holder, &[&money], &[&money])?;
            check::entity_type(world, &firm, &[&money, "wage", "employees"], &[&money])?;
            setup
                .ticks(&every)
                .filter(|ticks| *ticks > 0)
                .ok_or_else(|| format!("{every} is not a unit or period of the calendar"))?;
            setup.add_process(Process {
                name: "payout".to_string(),
                phase: "settlement".to_string(),
                every,
                offset,
                run: Box::new(move |tick| pay(tick, &holder, &firm, &money, buffer)),
            });
            Ok(())
        },
    }
}

/// Every firm pays its profit into one pool that the holders share in proportion to their money.
fn pay(
    tick: &mut Tick<'_>,
    holder: &str,
    firm: &str,
    money: &str,
    buffer_ppm: i64,
) -> Result<(), Failure> {
    let mut profits = Vec::new();
    for id in active(tick, firm) {
        let wage_bill =
            i128::from(integer(tick, id, "wage")?) * i128::from(integer(tick, id, "employees")?);
        let buffer = i64::try_from(wage_bill * i128::from(buffer_ppm) / 1_000_000)?;
        let held = integer(tick, id, money)?;
        profits.push((id, held, held.saturating_sub(buffer).max(0)));
    }
    let pool = share::sum(
        &profits
            .iter()
            .map(|(_, _, profit)| *profit)
            .collect::<Vec<_>>(),
    )?;
    let holders = active(tick, holder);
    let held = holders
        .iter()
        .map(|id| integer(tick, *id, money))
        .collect::<Result<Vec<_>, _>>()?;
    let all = share::sum(&held)?;
    if pool == 0 || all == 0 {
        return Ok(());
    }
    let u = tick.random("payout").between(0, all - 1)?;
    let shares = share::split(&held, pool, u);
    let mut tx = tick.begin("payout", None, &[], &[])?;
    for (id, had, profit) in profits {
        set_whole(&mut tx, id, money, had - profit)?;
    }
    for ((id, was), part) in holders.iter().zip(&held).zip(&shares) {
        set_whole(&mut tx, *id, money, was.checked_add(*part).ok_or(OVERFLOW)?)?;
    }
    commit(tx)
}
