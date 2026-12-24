//! A firm whose stock of its good falls below a band of its expected demand opens a vacancy.

use econlab_kernel::{Process, Tick, Value, ValueType};
use econlab_model::{Category, Concept, Description, Module, Parameter};

use crate::{
    Failure, OVERFLOW, active, check, commit, integer, optional_text, optional_text_parameter,
    per_agent, period_offset, set_whole, setting, text, text_parameter, whole, whole_parameter,
};

/// A whole number of parts per million from 0 to 1,000,000, with no default.
fn ppm(name: &str) -> Parameter {
    Parameter {
        value_type: ValueType::Integer {
            min: Some(0),
            max: Some(1_000_000),
        },
        ..whole_parameter(name, 0, None)
    }
}

pub(crate) fn module() -> Module {
    Module {
        id: "inventory_pricing".to_string(),
        version: 1,
        categories: vec![Category::Behavior],
        provides: vec![],
        requires: vec![],
        conflicts: vec![],
        parameters: vec![
            text_parameter("worker"),
            text_parameter("firm"),
            text_parameter("good"),
            text_parameter("demand"),
            text_parameter("every"),
            optional_text_parameter("at"),
            whole_parameter("lower_band_ppm", 0, None),
            whole_parameter("upper_band_ppm", 0, None),
            whole_parameter("lower_bound_ppm", 0, None),
            whole_parameter("upper_bound_ppm", 0, None),
            whole_parameter("output", 1, None),
            per_agent(ppm("raise_ppm")),
            per_agent(ppm("cut_ppm")),
        ],
        description: Description {
            inputs: "Each firm's stock of the good and its demand and vacancies properties, the names of the worker and firm types, the good and the demand property, the period `every`, with `at`, which must be `start` (null and `end` are refused), the band limits `lower_band_ppm` and `upper_band_ppm` and price bounds `lower_bound_ppm` and `upper_bound_ppm` in parts per million, `output` per worker a period, and the per-firm price steps `raise_ppm` and `cut_ppm` from 0 to 1,000,000 (a number, or the property each firm reads it from). The bounds, output and steps are read at install but not yet used.".to_string(),
            outputs: "Each active firm's vacancies, raised by at most 1 at each period's start, and the `employer` of at most one worker a period, set to none.".to_string(),
            constraints: "vacancies grows by at most 1 a period and at most one worker is unlinked from a firm a period. A firm's stock is whole and never negative.".to_string(),
            information: "Each firm sees only its own stock and its own demand; it unlinks only workers whose employer is itself.".to_string(),
            randomness: "Uses one stream, `fire`, with one draw for each firm above its upper band, keyed by the firm so results do not depend on visiting order.".to_string(),
            failure: "Refuses to install if the worker type lacks an `employer` reference that can be changed, `at` is omitted, null or `end`, `lower_band_ppm` exceeds `upper_band_ppm`, `lower_bound_ppm` exceeds `upper_bound_ppm`, a step is outside 0 to 1,000,000, a type or the good is missing, or the firm type lacks a whole-number `demand` or a writable whole-number `vacancies`. Stops the run with an error if an amount overflows.".to_string(),
            rule: "At each period's `start`, including the run's first, each active firm whose stock i of the good satisfies i times 1,000,000 below `lower_band_ppm` times its demand d adds 1 to its vacancies. Each active firm whose stock satisfies i times 1,000,000 above `upper_band_ppm` times d unlinks one of its active workers, chosen at random with equal chances, by setting that worker's employer to none; a firm with no workers does nothing. Price changes are not yet implemented.".to_string(),
            source: "Lengnick, M. (2013), \"Agent-based macroeconomics: A baseline model\", Journal of Economic Behavior & Organization 86, p.107; the parts-per-million form is EconLab design.".to_string(),
            concepts: vec![
                (Concept::DecisionMaking, "A firm decides to hire when its stock is low against the demand it expects.".to_string()),
                (Concept::Heterogeneity, "Each firm holds its own stock, demand and vacancies.".to_string()),
            ],
        },
        install: |setup| {
            setup.declare_events(&["inventory_pricing"]);
            // Names any `at` other than start or end in its refusal; the offset itself is not used.
            period_offset(setup)?;
            if optional_text(setup, "at").as_deref() != Some("start") {
                return Err("set at = start: prices are set on a period's first tick, so null and end are refused".into());
            }
            let (worker, firm) = (text(setup, "worker")?, text(setup, "firm")?);
            let (good, demand) = (text(setup, "good")?, text(setup, "demand")?);
            let every = text(setup, "every")?;
            let lower_band = whole(setup, "lower_band_ppm")?;
            let upper_band = whole(setup, "upper_band_ppm")?;
            if lower_band > upper_band {
                return Err(format!("lower_band_ppm {lower_band} is above upper_band_ppm {upper_band}").into());
            }
            let lower_bound = whole(setup, "lower_bound_ppm")?;
            let upper_bound = whole(setup, "upper_bound_ppm")?;
            if lower_bound > upper_bound {
                return Err(format!("lower_bound_ppm {lower_bound} is above upper_bound_ppm {upper_bound}").into());
            }
            setting(setup, "raise_ppm", &firm)?;
            setting(setup, "cut_ppm", &firm)?;
            let world = setup.world();
            check::entity_type(world, &worker, &[], &[])?;
            check::reference(world, &worker, "employer")?;
            check::entity_type(world, &firm, &[&demand, "vacancies"], &["vacancies"])?;
            check::resource(world, &good)?;
            let ticks = setup
                .ticks(&every)
                .filter(|ticks| *ticks > 0)
                .ok_or_else(|| format!("{every} is not a unit or period of the calendar"))?;
            setup.add_process(Process {
                name: "inventory_pricing".to_string(),
                phase: "planning".to_string(),
                every,
                offset: u64::from(ticks != 1),
                run: Box::new(move |tick| step(tick, &worker, &firm, &good, &demand, lower_band, upper_band)),
            });
            Ok(())
        },
    }
}

/// A firm whose stock is below `lower_band_ppm` of its demand adds a vacancy.
fn step(
    tick: &mut Tick<'_>,
    worker: &str,
    firm: &str,
    good: &str,
    demand: &str,
    lower_band_ppm: i64,
    upper_band_ppm: i64,
) -> Result<(), Failure> {
    // Each draw is keyed by the firm, so it does not depend on visiting order.
    let draws = tick.random("fire");
    let mut tx = tick.begin("inventory_pricing", None, &[], &[])?;
    for id in active(&tx, firm) {
        let stock = i128::from(tx.stock(id, good)?);
        let expected = i128::from(integer(&tx, id, demand)?);
        if stock * 1_000_000 < i128::from(lower_band_ppm) * expected {
            let vacancies = integer(&tx, id, "vacancies")?
                .checked_add(1)
                .ok_or(OVERFLOW)?;
            set_whole(&mut tx, id, "vacancies", vacancies)?;
        }
        if stock * 1_000_000 > i128::from(upper_band_ppm) * expected {
            let staff: Vec<_> = active(&tx, worker)
                .into_iter()
                .filter(|w| {
                    tx.property(*w, "employer")
                        .is_ok_and(|e| e == Value::Reference(id))
                })
                .collect();
            if !staff.is_empty() {
                let last = i64::try_from(staff.len() - 1).map_err(|_| OVERFLOW)?;
                let pick = draws.for_entity(id).between(0, last)?;
                tx.set_property(staff[usize::try_from(pick)?], "employer", Value::Null)?;
            }
        }
    }
    commit(tx)
}
