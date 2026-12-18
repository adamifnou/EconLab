//! Each agent's expectation moves a share (its `speed`, a percentage) of the way to what it observed.
//!
//! The expectation is kept in hundredths of the observed unit, with the fraction left over from the
//! division stored in `carry` (0 to 99), so nothing is lost to rounding. All three live in the
//! agent's own properties, so checkpoints carry them.

use econlab_kernel::ValueType;
use econlab_model::{Category, Module, Parameter};

use crate::{
    OVERFLOW, active, check, commit, daily, integer, interface, per_agent, set_whole, setting,
    text, text_parameter, whole_parameter,
};

pub(crate) fn module() -> Module {
    let speed = Parameter {
        value_type: ValueType::Integer {
            min: Some(0),
            max: Some(100),
        },
        ..whole_parameter("speed", 0, None)
    };
    Module {
        id: "adaptive_expectations".to_string(),
        version: 1,
        categories: vec![Category::Information],
        provides: vec![interface("expectations", 1)],
        requires: vec![],
        conflicts: vec![],
        parameters: vec![
            text_parameter("agent"),
            text_parameter("observed"),
            text_parameter("expected"),
            text_parameter("carry"),
            per_agent(speed),
        ],
        install: |setup| {
            let agent = text(setup, "agent")?;
            let observed = text(setup, "observed")?;
            let expected = text(setup, "expected")?;
            let carry = text(setup, "carry")?;
            let used = [&*observed, &*expected, &*carry];
            check::entity_type(setup.world(), &agent, &used, &[&expected, &carry])?;
            let speed = setting(setup, "speed", &agent)?;
            setup.add_process(daily("update", "planning", move |tick| {
                let mut tx = tick.begin("update expectations", None, &[], &[])?;
                for id in active(&tx, &agent) {
                    let seen = integer(&tx, id, &observed)?;
                    let held = integer(&tx, id, &expected)?;
                    let gap = seen.checked_mul(100).and_then(|s| s.checked_sub(held));
                    let n = gap
                        .and_then(|d| d.checked_mul(speed.of(&tx, id).ok()?))
                        .and_then(|n| n.checked_add(integer(&tx, id, &carry).ok()?))
                        .ok_or(OVERFLOW)?;
                    let next = held.checked_add(n.div_euclid(100)).ok_or(OVERFLOW)?;
                    set_whole(&mut tx, id, &expected, next)?;
                    set_whole(&mut tx, id, &carry, n.rem_euclid(100))?;
                }
                commit(tx)
            }));
            Ok(())
        },
    }
}
