//! A state that collects a tax on balances.

use econlab_kernel::{EntityId, Process, Tick, Value, ValueType};
use econlab_model::{Category, Description, Module, Parameter};

use crate::{
    Failure, OVERFLOW, active, check, commit, fixed_money, integer, interface, optional_text,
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
            outputs: "Money moved from taxed agents to the state, and from the state to the paid agents, each period.".to_string(),
            constraints: "Money is conserved, and no agent pays more than its base or goes into debt. Eligibility, the reserve, the announced and effective ticks are declared but not yet applied.".to_string(),
            information: "The policy sees every taxed agent's money and the state's.".to_string(),
            randomness: "Uses the streams `tax` and `transfer` to decide by chance who pays, or receives, the unit that does not divide evenly.".to_string(),
            failure: "Refuses to install if a type or the money property is missing or invalid, or there is not exactly one active state. An `at` that is not `start`, `end` or null is refused.".to_string(),
            rule: "On the last tick of each period the state takes `tax` basis points of what the taxed agents hold above `exempt`, each paying in proportion to its base, rounded up or down by chance. Then the state pays all it holds, what it holds above `reserve`, up to `at_most` for each eligible agent, shared equally among the active paid agents whose `eligible` property is at most `eligible_at_most` (everyone if `eligible` is null), rounded the same way. `at` picks the tick of each period: `start` the first, `end` (the default, also when `at` is null) the last. A period of one tick ignores it.".to_string(),
            source: "EconLab design; no published source.".to_string(),
            concepts: vec![],
        },
        install: |setup| {
            setup.declare_events(&["tax", "transfer"]);
            let offset = period_offset(setup)?;
            let state = text(setup, "state")?;
            let money = text(setup, "money")?;
            let taxed = text(setup, "taxed")?;
            let paid = text(setup, "paid")?;
            let limit = whole(setup, "eligible_at_most")?;
            let eligible = optional_text(setup, "eligible").map(|property| (property, limit));
            let reserve = whole(setup, "reserve")?;
            let at_most = match setup.parameter("at_most") {
                Some(Value::Integer(cap)) => Some(*cap),
                _ => None,
            };
            let tax = whole(setup, "tax")?;
            let exempt = whole(setup, "exempt")?;
            let every = text(setup, "every")?;
            let world = setup.world();
            check::entity_type(world, &state, &[&money], &[&money])?;
            check::entity_type(world, &taxed, &[&money], &[&money])?;
            check::entity_type(world, &paid, &[&money], &[&money])?;
            if let Some((property, _)) = &eligible {
                check::own_setting(world, &paid, property, None, None)?;
            }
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
                run: Box::new(move |tick| {
                    collect(tick, state, &taxed, &money, tax, exempt)?;
                    pay(tick, state, &paid, &money, eligible.as_ref().map(|(p, m)| (p.as_str(), *m)), reserve, at_most)
                }),
            });
            Ok(())
        },
    }
}

/// Moves `tax` basis points of what the taxed agents hold above `exempt` to the state, each
/// paying in proportion to its base.
fn collect(
    tick: &mut Tick<'_>,
    state: EntityId,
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

/// Pays the state's money, up to `at_most` each, to the active `paid` agents, shared equally.
fn pay(
    tick: &mut Tick<'_>,
    state: EntityId,
    paid: &str,
    money: &str,
    eligible: Option<(&str, i64)>,
    reserve: i64,
    at_most: Option<i64>,
) -> Result<(), Failure> {
    let mut payees = Vec::new();
    for id in active(tick, paid) {
        let counts = match eligible {
            Some((property, limit)) => integer(tick, id, property)? <= limit,
            None => true,
        };
        if counts {
            payees.push(id);
        }
    }
    let held = integer(tick, state, money)?;
    let spendable = (held - reserve).max(0);
    let available = match at_most {
        Some(cap) => {
            spendable.min(cap.saturating_mul(i64::try_from(payees.len()).map_err(|_| OVERFLOW)?))
        }
        None => spendable,
    };
    if available == 0 || payees.is_empty() {
        return Ok(());
    }
    let weights = vec![1; payees.len()];
    let all = share::sum(&weights)?;
    let u = tick.random("transfer").between(0, all - 1)?;
    let shares = share::split(&weights, available, u);
    let mut tx = tick.begin("transfer", Some(state), &[], &[])?;
    for (id, part) in payees.iter().zip(&shares) {
        let now = integer(&tx, *id, money)?.checked_add(*part);
        set_whole(&mut tx, *id, money, now.ok_or(OVERFLOW)?)?;
    }
    set_whole(&mut tx, state, money, held - available)?;
    commit(tx)
}
