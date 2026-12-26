//! A state that collects a tax on balances.

use econlab_kernel::{EntityId, Process, Tick, Value, ValueType};
use econlab_model::{Category, Description, Module, Parameter};

use crate::{
    Failure, OVERFLOW, active, check, commit, fixed_money, integer, interface, optional_text,
    optional_text_parameter, period_offset, set_whole, share, text, text_parameter, whole,
    whole_parameter,
};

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
            Parameter {
                value_type: ValueType::Integer {
                    min: Some(0),
                    max: Some(10_000),
                },
                ..whole_parameter("tax", 0, Some(0))
            },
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
            inputs: "The money of each taxed agent and of the state, the tax rate and exemption, the `eligible` property of each paid agent and its limit, the reserve, the cap, and the announced and effective ticks. `at` picks the tick of the period.".to_string(),
            outputs: "Money moved from taxed agents to the state, and from the state to the paid agents, each period.".to_string(),
            constraints: "Money is conserved, no agent pays more than its base or goes into debt, and the state pays out no more than it holds above its reserve. Nothing happens before the `effective` tick.".to_string(),
            information: "The policy sees every taxed agent's money, the state's, and each paid agent's money and `eligible` property.".to_string(),
            randomness: "Uses the streams `tax` and `transfer` to decide by chance who pays, or receives, the unit that does not divide evenly.".to_string(),
            failure: "Refuses to install if `paid` is the state's own type, `effective` is earlier than `announced`, a type or the money property is missing or not a required whole number, the `eligible` property is missing or not a required whole number, or there is not exactly one active state. An `at` that is not `start`, `end` or null is refused.".to_string(),
            rule: "On the last tick of each period the state takes `tax` basis points of what the taxed agents hold above `exempt`, each paying in proportion to its base, rounded up or down by chance. Then the state pays what it holds above `reserve`, at most `at_most` for each eligible agent (no cap if null), shared equally among the active paid agents whose `eligible` property is at most `eligible_at_most` (everyone if `eligible` is null), rounded the same way. Nothing is taxed or paid before `effective` (default `announced`, default 1); agents do not read the announcement. `at` picks the tick of each period: `start` the first, `end` (the default, also when `at` is null) the last. A period of one tick ignores it.".to_string(),
            source: "EconLab design; no published source.".to_string(),
            concepts: vec![],
        },
        repeatable: false,
        install: |setup| {
            setup.declare_events(&["tax", "transfer"]);
            let offset = period_offset(setup)?;
            let state = text(setup, "state")?;
            let money = text(setup, "money")?;
            let limit = whole(setup, "eligible_at_most")?;
            let announced = whole(setup, "announced")?;
            let effective = match setup.parameter("effective") {
                Some(Value::Integer(tick)) => *tick,
                _ => announced,
            };
            if text(setup, "paid")? == state {
                return Err(format!("paid is the state's type, {state}").into());
            }
            if effective < announced {
                return Err(format!("effective {effective}, announced {announced}: effective may not be earlier").into());
            }
            let states = active(setup.world(), &state);
            let &[state_id] = states.as_slice() else {
                let found = states.len();
                return Err(format!("need one active {state}, found {found}").into());
            };
            let policy = Policy {
                taxed: text(setup, "taxed")?,
                paid: text(setup, "paid")?,
                eligible: optional_text(setup, "eligible").map(|property| (property, limit)),
                reserve: whole(setup, "reserve")?,
                at_most: match setup.parameter("at_most") {
                    Some(Value::Integer(cap)) => Some(*cap),
                    _ => None,
                },
                tax: whole(setup, "tax")?,
                exempt: whole(setup, "exempt")?,
                effective: u64::try_from(effective)?,
                state: state_id,
                money,
            };
            let every = text(setup, "every")?;
            let world = setup.world();
            check::entity_type(world, &state, &[&policy.money], &[&policy.money])?;
            check::entity_type(world, &policy.taxed, &[&policy.money], &[&policy.money])?;
            check::entity_type(world, &policy.paid, &[&policy.money], &[&policy.money])?;
            if let Some((property, _)) = &policy.eligible {
                check::own_setting(world, &policy.paid, property, None, None)?;
            }
            fixed_money::guard(setup, &policy.money);
            setup.add_process(Process {
                name: "policy".to_string(),
                phase: "policy".to_string(),
                every,
                offset,
                run: Box::new(move |tick| {
                    if tick.number() < policy.effective {
                        return Ok(());
                    }
                    policy.collect(tick)?;
                    policy.pay(tick)
                }),
            });
            Ok(())
        },
    }
}

/// What the state collects and pays, read once at install.
struct Policy {
    state: EntityId,
    money: String,
    taxed: String,
    tax: i64,
    exempt: i64,
    paid: String,
    eligible: Option<(String, i64)>,
    reserve: i64,
    at_most: Option<i64>,
    effective: u64,
}

impl Policy {
    /// Moves `tax` basis points of what the taxed agents hold above `exempt` to the state, each
    /// paying in proportion to its base.
    fn collect(&self, tick: &mut Tick<'_>) -> Result<(), Failure> {
        let (state, money) = (self.state, self.money.as_str());
        let payers = active(tick, &self.taxed);
        let held = payers
            .iter()
            .map(|id| integer(tick, *id, money))
            .collect::<Result<Vec<_>, _>>()?;
        let bases: Vec<i64> = held.iter().map(|m| (m - self.exempt).max(0)).collect();
        let all = share::sum(&bases)?;
        let due =
            i64::try_from(i128::from(self.tax) * i128::from(all) / 10_000).map_err(|_| OVERFLOW)?;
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

    /// Pays what the state holds above `reserve`, up to `at_most` each, to the eligible active
    /// `paid` agents, shared equally.
    fn pay(&self, tick: &mut Tick<'_>) -> Result<(), Failure> {
        let (state, money) = (self.state, self.money.as_str());
        let mut payees = Vec::new();
        for id in active(tick, &self.paid) {
            let counts = match &self.eligible {
                Some((property, limit)) => integer(tick, id, property)? <= *limit,
                None => true,
            };
            if counts {
                payees.push(id);
            }
        }
        let held = integer(tick, state, money)?;
        let spendable = (held - self.reserve).max(0);
        let count = i64::try_from(payees.len()).map_err(|_| OVERFLOW)?;
        let available = match self.at_most {
            Some(cap) => spendable.min(cap.saturating_mul(count)),
            None => spendable,
        };
        if available == 0 || payees.is_empty() {
            return Ok(());
        }
        let u = tick.random("transfer").between(0, count - 1)?;
        let shares = share::split(&vec![1; payees.len()], available, u);
        let mut tx = tick.begin("transfer", Some(state), &[], &[])?;
        for (id, part) in payees.iter().zip(&shares) {
            let now = integer(&tx, *id, money)?.checked_add(*part);
            set_whole(&mut tx, *id, money, now.ok_or(OVERFLOW)?)?;
        }
        set_whole(&mut tx, state, money, held - available)?;
        commit(tx)
    }
}
