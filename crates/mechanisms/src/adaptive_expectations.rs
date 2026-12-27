//! Each agent's expectation moves a share (its `speed`, a percentage) of the way to what it observed.
//!
//! The expectation is kept in hundredths of the observed unit, with the fraction left over from the
//! division stored in `carry` (0 to 99), so nothing is lost to rounding. All three live in the
//! agent's own properties, so checkpoints carry them.
//!
//! The update runs in the information phase (or in `add_phase` for an update at the period's end), and x is whatever `observed` holds then. A value
//! written by the previous tick's later phases gives e_t = e_{t-1} + λ(x_{t-1} − e_{t-1}). The
//! `expected` and `carry` must be mutable whole numbers from 0 with no maximum, even though carry
//! always stays within 0..99: a maximum makes install fail. A starting carry outside 0..99 affects
//! only the first update.
//!
//! The update runs once per `every` period (a unit or period of the calendar, default `day`), on the
//! period's last tick, or its first if `at` is `start`. With `at: start` there is no update on tick 1,
//! because no period has finished. With `sum`, a mutable whole-number property, a daily "add
//! observation" process adds `observed` to it, the update uses the sum in place of `observed`, and
//! then resets it to 0. At `end` the tick's observation is added before the update, at `start` after.

use econlab_kernel::{Process, Value, ValueType};
use econlab_model::{Category, Concept, Description, Module, Parameter};

use crate::{
    OVERFLOW, active, check, commit, daily, integer, optional_text, optional_text_parameter,
    per_agent, period_offset, set_whole, setting, text, text_parameter, whole_parameter,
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
        provides: vec![],
        requires: vec![],
        conflicts: vec![],
        parameters: vec![
            text_parameter("agent"),
            text_parameter("observed"),
            text_parameter("expected"),
            text_parameter("carry"),
            per_agent(speed),
            Parameter {
                default: Some(Value::String("day".to_string())),
                ..text_parameter("every")
            },
            optional_text_parameter("at"),
            optional_text_parameter("sum"),
            optional_text_parameter("add_phase"),
        ],
        description: Description {
            inputs: "Each agent's observed value, current expectation, carry and speed, and optionally a sum property.".to_string(),
            outputs: "A new expectation and carry for each agent each period (each tick by default).".to_string(),
            constraints: "Speed is a percentage from 0 to 100. `every` is a unit or period of the calendar (default day); `at` is `start`, `end` or null (the default, end); `add_phase` is a phase of the manifest (default `information`); the module runs in `information`, or in `add_phase` for the add and for an update at `end`. The expected and carry properties, and the sum property if given, must be mutable whole numbers from 0 with no maximum, even though carry always stays within 0 to 99. With `at` = `start` there is no update on tick 1, because no period has finished. The expectation is in hundredths of the observed unit and nothing is lost to rounding.".to_string(),
            information: "Each agent sees only the value it observed and its own earlier expectation.".to_string(),
            randomness: "It uses no random streams.".to_string(),
            failure: "Refuses to install if the agent type, a property or the speed is missing or invalid, or `every` or `at` is not usable, or `add_phase` is not one of the manifest's phases. Stops the run with an error if an amount or the sum overflows.".to_string(),
            rule: "Each period an agent moves its expectation a share, its speed, of the way from its old expectation to what it observed: new = old + speed x (observed - old), with the rounding remainder kept in carry. It updates once per `every` period, on its last tick, or its first if `at` is `start`. With `sum`, each tick logs an \"add observation\" event that adds the observed value to the sum property, and the update uses the sum in place of observed, then resets it to 0; at `end` the tick's observation is added before the update, at `start` after it. With `add_phase`, the daily add runs in that phase instead of `information` (so a value another module writes earlier in the tick is counted that tick); the update stays in `information` at `start`, and at `end` runs in `add_phase` right after the add.".to_string(),
            source: "Adaptive expectations, Cagan 1956 (The Monetary Dynamics of Hyperinflation) and Nerlove 1958 (Adaptive Expectations and Cobweb Phenomena).".to_string(),
            concepts: vec![
                (Concept::Prediction, "Each agent forms an expectation of the value it observes, moved toward each new observation.".to_string()),
                (Concept::Heterogeneity, "Each agent can have its own adjustment speed.".to_string()),
            ],
        },
        repeatable: false,
        install: |setup| {
            setup.declare_events(&["update expectations"]);
            let agent = text(setup, "agent")?;
            let observed = text(setup, "observed")?;
            let expected = text(setup, "expected")?;
            let carry = text(setup, "carry")?;
            let every = text(setup, "every")?;
            let offset = period_offset(setup)?;
            let sum = optional_text(setup, "sum");
            let add_phase = optional_text(setup, "add_phase");
            let mut used = vec![&*observed, &*expected, &*carry];
            let mut mutable = vec![&*expected, &*carry];
            if let Some(sum) = &sum {
                used.push(sum);
                mutable.push(sum);
            }
            check::entity_type(setup.world(), &agent, &used, &mutable)?;
            let speed = setting(setup, "speed", &agent)?;
            let add_in = add_phase.clone().unwrap_or_else(|| "information".to_string());
            // At the period's end with `add_phase`, the update follows the add in that phase.
            let update_in = if offset == 0 { add_in.clone() } else { "information".to_string() };
            let add = sum.clone().map(|sum| {
                setup.declare_events(&["add observation"]);
                let (agent, observed) = (agent.clone(), observed.clone());
                daily("add", &add_in, move |tick| {
                    let mut tx = tick.begin("add observation", None, &[], &[])?;
                    for id in active(&tx, &agent) {
                        let total = integer(&tx, id, &sum)?
                            .checked_add(integer(&tx, id, &observed)?)
                            .ok_or(OVERFLOW)?;
                        set_whole(&mut tx, id, &sum, total)?;
                    }
                    commit(tx)
                })
            });
            let update = Process {
                name: "update".to_string(),
                phase: update_in,
                every,
                offset,
                run: Box::new(move |tick| {
                    // At `start` of a longer period, tick 1 has no finished period to update from.
                    if offset == 1 && tick.number() == 1 {
                        return Ok(());
                    }
                    let mut tx = tick.begin("update expectations", None, &[], &[])?;
                    for id in active(&tx, &agent) {
                        let seen = match &sum {
                            Some(sum) => integer(&tx, id, sum)?,
                            None => integer(&tx, id, &observed)?,
                        };
                        let held = integer(&tx, id, &expected)?;
                        let share = speed.of(&tx, id)?;
                        let left = integer(&tx, id, &carry)?;
                        let n = seen
                            .checked_mul(100)
                            .and_then(|s| s.checked_sub(held))
                            .and_then(|d| d.checked_mul(share))
                            .and_then(|n| n.checked_add(left))
                            .ok_or(OVERFLOW)?;
                        let next = held.checked_add(n.div_euclid(100)).ok_or(OVERFLOW)?;
                        set_whole(&mut tx, id, &expected, next)?;
                        set_whole(&mut tx, id, &carry, n.rem_euclid(100))?;
                        if let Some(sum) = &sum {
                            set_whole(&mut tx, id, sum, 0)?;
                        }
                    }
                    commit(tx)
                }),
            };
            if add.is_none() && add_phase.is_some() {
                // shortcut: no accessor lists the manifest's phases, so an empty process in `add_phase` makes install refuse an unknown one; upgrade if Setup gains `phases()`.
                setup.add_process(daily("add_phase check", &add_in, |_| Ok(())));
            }
            // Processes in a phase run in the order added: at the period's end the tick is added first.
            let (before, after) = if offset == 0 {
                (add, Some(update))
            } else {
                (Some(update), add)
            };
            for process in before.into_iter().chain(after) {
                setup.add_process(process);
            }
            Ok(())
        },
    }
}
