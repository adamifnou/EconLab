//! A jobless worker lowers its reservation wage each period; a better income raises it.

use econlab_kernel::{Process, Tick, Value};
use econlab_model::{Category, Concept, Description, Module};

use crate::{
    Failure, active, check, commit, integer, optional_text, optional_text_parameter, period_offset,
    set_whole, text, text_parameter, whole, whole_parameter,
};

pub(crate) fn module() -> Module {
    Module {
        id: "reservation_wage".to_string(),
        version: 1,
        categories: vec![Category::Behavior],
        provides: vec![],
        requires: vec![],
        conflicts: vec![],
        parameters: vec![
            text_parameter("worker"),
            text_parameter("every"),
            optional_text_parameter("at"),
            whole_parameter("cut_pct", 0, None),
        ],
        description: Description {
            inputs: "Each worker's income, jobless and reservation_wage properties, the name of the worker type, the period `every`, with `at` that can only be `end` or null (`start` is refused), and `cut_pct`, the percentage κ from 0 to 100 by which a jobless worker cuts its reservation wage. It reads `income` and `jobless` after the wages are paid, so list it after `employment`, and set `every` to employment's pay period so that `income` is the whole period's pay. If it is listed before `employment`, or `employment` is absent, the stale `income` and `jobless` are used.".to_string(),
            outputs: "Each active worker's reservation wage, set once each period.".to_string(),
            constraints: "A reservation wage never falls below 1. The cut floors at 1, so a jobless worker at 0 rises to 1.".to_string(),
            information: "Each worker sees only its own income, jobless flag and reservation wage.".to_string(),
            randomness: "Uses no random streams.".to_string(),
            failure: "Refuses to install if `at` is `start`, `cut_pct` is outside 0 to 100, the type is missing, or it lacks a whole-number `income` and `reservation_wage` (the latter required and writable) or a `jobless` flag. Stops the run with an error if an amount overflows.".to_string(),
            rule: "At the period's `end`, each active worker whose income is above its reservation wage ω takes that income as its new ω, even if jobless. Otherwise a jobless worker sets ω to the larger of 1 and ω times (100 - κ) divided by 100, rounded down. Any other worker keeps its ω.".to_string(),
            source: "Lengnick, M. (2013), \"Agent-based macroeconomics: A baseline model\", Journal of Economic Behavior & Organization 86, p.109, fn 25; the whole-number rounding and the floor of 1 are EconLab design.".to_string(),
            concepts: vec![
                (Concept::DecisionMaking, "A worker decides what wage it will accept.".to_string()),
                (Concept::Learning, "A jobless worker adapts its demands downward and a better income lifts them.".to_string()),
                (Concept::Heterogeneity, "Each worker holds its own reservation wage.".to_string()),
            ],
        },
        repeatable: false,
        install: |setup| {
            setup.declare_events(&["reservation_wage"]);
            let offset = period_offset(setup)?;
            if optional_text(setup, "at").as_deref() == Some("start") {
                return Err("at = start is refused: reservation wages follow the period's last tick".into());
            }
            let every = text(setup, "every")?;
            let worker = text(setup, "worker")?;
            let cut = whole(setup, "cut_pct")?;
            if cut > 100 {
                return Err(format!("cut_pct must be from 0 to 100, not {cut}").into());
            }
            let world = setup.world();
            check::entity_type(world, &worker, &["income", "reservation_wage"], &["reservation_wage"])?;
            check::flag(world, &worker, "jobless")?;
            setup
                .ticks(&every)
                .filter(|ticks| *ticks > 0)
                .ok_or_else(|| format!("{every} is not a unit or period of the calendar"))?;
            setup.add_process(Process {
                name: "reservation_wage".to_string(),
                phase: "settlement".to_string(),
                every,
                offset,
                run: Box::new(move |tick| adjust(tick, &worker, cut)),
            });
            Ok(())
        },
    }
}

/// Each worker's reservation wage follows its income up, or falls by `cut_pct` if it is jobless.
fn adjust(tick: &mut Tick<'_>, worker: &str, cut_pct: i64) -> Result<(), Failure> {
    let mut tx = tick.begin("reservation_wage", None, &[], &[])?;
    for id in active(&tx, worker) {
        let wage = integer(&tx, id, "reservation_wage")?;
        let income = integer(&tx, id, "income")?;
        let next = if income > wage {
            income
        } else if tx.property(id, "jobless")? == Value::Boolean(true) {
            let cut = i128::from(wage) * i128::from(100 - cut_pct) / 100;
            i64::try_from(cut)?.max(1)
        } else {
            wage
        };
        set_whole(&mut tx, id, "reservation_wage", next)?;
    }
    commit(tx)
}
