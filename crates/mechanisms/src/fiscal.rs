//! A state that collects a tax on balances.

use econlab_kernel::{Process, Tick, Value, ValueType};
use econlab_model::{Category, Description, Module, Parameter};

use crate::{
    Failure, OVERFLOW, active, check, commit, fixed_money, integer, interface,
    optional_text_parameter, period_offset, set_whole, share, text, text_parameter, whole,
    whole_parameter,
};

/// Whole basis points of the base, 0 to 10,000, default 0.
fn basis_points(name: &str) -> Parameter {
    Parameter {
        value_type: ValueType::Integer {
            min: Some(0),
            max: Some(10_000),
        },
        ..whole_parameter(name, 0, Some(0))
    }
}

/// A whole number that may be left null.
fn optional_whole(name: &str, min: i64) -> Parameter {
    Parameter {
        default: Some(Value::Null),
        ..whole_parameter(name, min, None)
    }
}

pub(crate) fn module() -> Module {
    Module {
        id: "fiscal".to_string(),
        version: 1,
        categories: vec![Category::Institutions],
        provides: vec![],
        requires: vec![interface("money", 1)],
        conflicts: vec![],
        parameters: vec![
            text_parameter("state"),
            text_parameter("money"),
            text_parameter("taxed"),
            basis_points("tax"),
            whole_parameter("exempt", 0, Some(0)),
            text_parameter("paid"),
            optional_text_parameter("eligible"),
            whole_parameter("eligible_at_most", i64::MIN, Some(0)),
            whole_parameter("reserve", 0, Some(0)),
            optional_whole("at_most", 0),
            text_parameter("every"),
            optional_text_parameter("at"),
            whole_parameter("announced", 0, Some(1)),
            optional_whole("effective", 0),
        ],
        description: Description {
            inputs: "The money of each taxed agent and the tax rate and exemption. `at` picks the tick of the period.".to_string(),
            outputs: "Money moved from taxed agents to the state each period.".to_string(),
            constraints: "Money is conserved, and no agent pays more than its base or goes into debt. Transfers, eligibility, the reserve and the announced and effective ticks are declared but not yet applied.".to_string(),
            information: "The policy sees every taxed agent's money.".to_string(),
            randomness: "Uses the stream `tax` to decide by chance which agents pay the unit that does not divide evenly.".to_string(),
            failure: "Refuses to install if a type or the money property is missing or invalid, or there is not exactly one active state. An `at` that is not `start`, `end` or null is refused.".to_string(),
            rule: "On the last tick of each period the state takes `tax` basis points of what the taxed agents hold above `exempt`, each paying in proportion to its base, rounded up or down by chance. `at` picks the tick of each period: `start` the first, `end` (the default, also when `at` is null) the last. A period of one tick ignores it.".to_string(),
            source: "EconLab design; no published source.".to_string(),
            concepts: vec![],
        },
        install: |setup| {
            setup.declare_events(&["tax"]);
            let offset = period_offset(setup)?;
            let state = text(setup, "state")?;
            let money = text(setup, "money")?;
            let taxed = text(setup, "taxed")?;
            let tax = whole(setup, "tax")?;
            let exempt = whole(setup, "exempt")?;
            let every = text(setup, "every")?;
            let world = setup.world();
            check::entity_type(world, &state, &[&money], &[&money])?;
            check::entity_type(world, &taxed, &[&money], &[&money])?;
            let states = active(world, &state);
            let &[state] = states.as_slice() else {
                let found = states.len();
                return Err(format!("need one active {state}, found {found}").into());
            };
            fixed_money::guard(setup, &money);
            setup.add_process(Process {
                name: "policy".to_string(),
                phase: "policy".to_string(),
                every,
                offset,
                run: Box::new(move |tick| collect(tick, state, &taxed, &money, tax, exempt)),
            });
            Ok(())
        },
    }
}

/// Moves `tax` basis points of what the taxed agents hold above `exempt` to the state, each
/// paying in proportion to its base.
fn collect(
    tick: &mut Tick<'_>,
    state: econlab_kernel::EntityId,
    taxed: &str,
    money: &str,
    tax: i64,
    exempt: i64,
) -> Result<(), Failure> {
    let payers = active(tick, taxed);
    let held = payers
        .iter()
        .map(|id| integer(tick, *id, money))
        .collect::<Result<Vec<_>, _>>()?;
    let bases: Vec<i64> = held.iter().map(|m| (m - exempt).max(0)).collect();
    let all = share::sum(&bases)?;
    let due = i64::try_from(i128::from(tax) * i128::from(all) / 10_000).map_err(|_| OVERFLOW)?;
    if due == 0 {
        return Ok(());
    }
    let u = tick.random("tax").between(0, all - 1)?;
    let shares = share::split(&bases, due, u);
    let mut tx = tick.begin("tax", Some(state), &[], &[])?;
    for ((id, was), part) in payers.iter().zip(&held).zip(&shares) {
        set_whole(&mut tx, *id, money, was - part)?;
    }
    let before = integer(&tx, state, money)?;
    set_whole(
        &mut tx,
        state,
        money,
        before.checked_add(due).ok_or(OVERFLOW)?,
    )?;
    commit(tx)
}
