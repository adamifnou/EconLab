//! Copies one property into another at the start of each period, to keep a value as it stood then.

use econlab_kernel::{Process, Property, ValueType};
use econlab_model::{Concept, Description, Module};

use crate::{
    active, check, commit, optional_text, optional_text_parameter, period_offset, text,
    text_parameter,
};

pub(crate) fn module() -> Module {
    Module {
        id: "snapshot".to_string(),
        version: 1,
        categories: vec![],
        provides: vec![],
        requires: vec![],
        conflicts: vec![],
        parameters: vec![
            text_parameter("type"),
            text_parameter("from"),
            text_parameter("to"),
            text_parameter("every"),
            optional_text_parameter("at"),
        ],
        description: Description {
            inputs: "The entity type `type`, its property `from`, its mutable property `to`, the period `every`, and `at`, which must be `start` (null and `end` are refused).".to_string(),
            outputs: "Each active entity's `to`, set once each period.".to_string(),
            constraints: "Both properties must exist on the type and `to` must be mutable. The value is copied as it is, whatever its type, null and references included, so `to` must be able to hold every value `from` can take: the same kind of value, bounds no narrower, allowed values no fewer, and optional if `from` is.".to_string(),
            information: "Each entity's own `from` only.".to_string(),
            randomness: "Uses no random streams.".to_string(),
            failure: "Refuses to install if the type or a property is missing, `to` is immutable or cannot hold every value `from` can take, `at` is omitted, null or `end`, or `every` is omitted or not a unit or period of the calendar.".to_string(),
            rule: "At each period's `start`, on its first tick, in phase `planning`, every active entity of `type` gets the value of `from` in `to`. The order within `planning` follows the manifest: list the module before the one whose values it should catch to keep the previous period's, or after it to keep the values that module has just set. Only entities active on a period's first tick are copied: one created later in the period keeps its starting `to` until the next period's first tick, so a copy of `employer` reads null for a worker created mid-month. The module may be listed more than once, with different `to` properties.".to_string(),
            source: "EconLab design; no published source.".to_string(),
            concepts: vec![(Concept::Observation, "Keeps a value as it stood at the start of the period, for others to read.".to_string())],
        },
        repeatable: true,
        install: |setup| {
            setup.declare_events(&["snapshot"]);
            let offset = period_offset(setup)?;
            if optional_text(setup, "at").as_deref() != Some("start") {
                return Err("set at = start: the copy belongs on a period's first tick, so null and end are refused".into());
            }
            let every = text(setup, "every")?;
            let (entity, from, to) = (text(setup, "type")?, text(setup, "from")?, text(setup, "to")?);
            let world = setup.world();
            let source = check::found(world, &entity, &from)?;
            let target = check::found(world, &entity, &to)?;
            if !target.mutable {
                return Err(format!("property {to} of type {entity} is immutable").into());
            }
            if !holds(target, source) {
                return Err(format!("property {to} of type {entity} cannot hold every value of {from}").into());
            }
            setup
                .ticks(&every)
                .filter(|ticks| *ticks > 0)
                .ok_or_else(|| format!("{every} is not a unit or period of the calendar"))?;
            setup.add_process(Process {
                name: format!("{entity}_{to}"),
                phase: "planning".to_string(),
                every,
                offset,
                run: Box::new(move |tick| {
                    let mut tx = tick.begin("snapshot", None, &[], &[])?;
                    for id in active(&tx, &entity) {
                        let value = tx.property(id, &from)?;
                        tx.set_property(id, &to, value)?;
                    }
                    commit(tx)
                }),
            });
            Ok(())
        },
    }
}

/// Whether `to` can hold every value `from` can take.
fn holds(to: &Property, from: &Property) -> bool {
    // A bound of None is unbounded: `to` keeps `from`'s range if its lower bound is no higher
    // and its upper bound no lower.
    fn covers<T: PartialOrd>(to: (Option<T>, Option<T>), from: (Option<T>, Option<T>)) -> bool {
        let low = to.0.is_none()
            || from
                .0
                .as_ref()
                .zip(to.0.as_ref())
                .is_some_and(|(f, t)| t <= f);
        let high = to.1.is_none()
            || from
                .1
                .as_ref()
                .zip(to.1.as_ref())
                .is_some_and(|(f, t)| t >= f);
        low && high
    }
    (to.optional || !from.optional)
        && match (&to.value_type, &from.value_type) {
            (ValueType::Integer { min, max }, ValueType::Integer { min: lo, max: hi }) => {
                covers((*min, *max), (*lo, *hi))
            }
            (ValueType::Float { min, max }, ValueType::Float { min: lo, max: hi }) => {
                covers((*min, *max), (*lo, *hi))
            }
            (ValueType::Enumeration { allowed }, ValueType::Enumeration { allowed: wanted }) => {
                wanted.iter().all(|value| allowed.contains(value))
            }
            (to, from) => std::mem::discriminant(to) == std::mem::discriminant(from),
        }
}
