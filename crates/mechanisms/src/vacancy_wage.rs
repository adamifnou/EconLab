//! A firm with an open vacancy raises its wage by a random step at the start of each period.

use econlab_kernel::{Process, Tick, Value, ValueType};
use econlab_model::{Category, Concept, Description, Module, Parameter};

use crate::{
    Failure, OVERFLOW, active, check, commit, integer, maths, optional_text,
    optional_text_parameter, period_offset, set_whole, text, text_parameter, whole,
    whole_parameter,
};

pub(crate) fn module() -> Module {
    Module {
        id: "vacancy_wage".to_string(),
        version: 1,
        categories: vec![Category::Behavior],
        provides: vec![],
        requires: vec![],
        conflicts: vec![],
        parameters: vec![
            text_parameter("firm"),
            text_parameter("every"),
            optional_text_parameter("at"),
            whole_parameter("delta_ppm", 0, None),
            whole_parameter("gamma", 1, None),
            Parameter {
                name: "reset".to_string(),
                value_type: ValueType::Boolean,
                default: Some(Value::Boolean(false)),
                unit: None,
                per_agent: false,
            },
        ],
        description: Description {
            inputs: "Each firm's wage, full_periods and vacancies properties, the name of the firm type, the period `every`, with `at`, which must be `start` (null and `end` are refused), `delta_ppm`, the largest step δ in parts per million from 0 to 1,000,000, and `gamma`, γ, a whole number of at least 1: the periods in a row without a vacancy after which a firm cuts its wage, and `reset`, a true or false flag, false unless set, that restarts that count after each cut (the sensitivity run S6).".to_string(),
            outputs: "Each active firm's wage and full_periods, set once at each period's start after the first.".to_string(),
            constraints: "A wage moves by at most δ of itself in a period, the step rounded down, and a cut never takes it below 1. full_periods is never below 0. A cut at wage 0 raises it to 1, the floor. full_periods should start at 0: a higher start counts as earlier history and can bring the first cut before period γ+1.".to_string(),
            information: "Each firm sees only its own wage, vacancies and full_periods.".to_string(),
            randomness: "Uses one stream, `step`, with one draw for each firm that raises or cuts, keyed by the firm so results do not depend on visiting order.".to_string(),
            failure: "Refuses to install if `at` is omitted, null or `end`, `gamma` is below 1, `delta_ppm` is outside 0 to 1,000,000, the type is missing, or it lacks a whole-number `wage`, `full_periods` (both writable) or `vacancies`. Stops the run with an error if an amount overflows.".to_string(),
            rule: "Nothing happens in the run's first period. At each later period's `start`, each active firm with at least one vacancy draws k from 0 to δ and raises its wage w to w plus w times k divided by 1,000,000, rounded down; its full_periods return to 0, restarting the count. A firm with no vacancy adds 1 to its full_periods, and once that reaches γ it draws k from 0 to δ and cuts its wage to w minus w times k divided by 1,000,000, rounded down, but at least 1. Without `reset` the count keeps growing, so a firm cuts in each period from the γth on until a vacancy opens (a sliding window). With `reset` true each cut sets full_periods back to 0, so a firm cuts every γ full periods (sensitivity run S6). With employment's `cut` = `period` it may be listed before or after employment.".to_string(),
            source: "Lengnick, M. (2013), \"Agent-based macroeconomics: A baseline model\", Journal of Economic Behavior & Organization 86, eq. 5, pp.106-107; the whole-number rounding is EconLab design.".to_string(),
            concepts: vec![
                (Concept::DecisionMaking, "A firm decides to offer a higher wage when it has a vacancy and a lower one after γ full periods.".to_string()),
                (Concept::Stochasticity, "The size of each raise is a random draw.".to_string()),
                (Concept::Heterogeneity, "Each firm holds its own wage and vacancies and draws its own step.".to_string()),
            ],
        },
        install: |setup| {
            setup.declare_events(&["vacancy_wage"]);
            // Refuses text other than start or end; only start is accepted, so its offset is not used.
            period_offset(setup)?;
            if optional_text(setup, "at").as_deref() != Some("start") {
                return Err("set at = start: wages are set on a period's first tick, so null and end are refused".into());
            }
            let every = text(setup, "every")?;
            let firm = text(setup, "firm")?;
            let delta = whole(setup, "delta_ppm")?;
            if delta > 1_000_000 {
                return Err(format!("delta_ppm must be from 0 to 1000000, not {delta}").into());
            }
            let gamma = whole(setup, "gamma")?;
            let reset = setup.parameter("reset") == Some(&Value::Boolean(true));
            let world = setup.world();
            check::entity_type(
                world,
                &firm,
                &["wage", "full_periods", "vacancies"],
                &["wage", "full_periods"],
            )?;
            let ticks = setup
                .ticks(&every)
                .filter(|ticks| *ticks > 0)
                .ok_or_else(|| format!("{every} is not a unit or period of the calendar"))?;
            setup.add_process(Process {
                name: "vacancy_wage".to_string(),
                phase: "planning".to_string(),
                every,
                offset: u64::from(ticks != 1),
                run: Box::new(move |tick| step(tick, &firm, delta, gamma, reset)),
            });
            Ok(())
        },
    }
}

/// A firm with a vacancy raises its wage by up to `delta_ppm` of itself; one without counts a full
/// period and, from `gamma` of them, cuts it. Nothing happens in the first period.
fn step(
    tick: &mut Tick<'_>,
    firm: &str,
    delta_ppm: i64,
    gamma: i64,
    reset: bool,
) -> Result<(), Failure> {
    if tick.number() == 1 {
        return Ok(());
    }
    // Each draw is keyed by the firm, so it does not depend on visiting order.
    let draws = tick.random("step");
    let mut tx = tick.begin("vacancy_wage", None, &[], &[])?;
    for id in active(&tx, firm) {
        let wage = integer(&tx, id, "wage")?;
        let (next, full) = if integer(&tx, id, "vacancies")? > 0 {
            let k = maths::draw_ppm(&mut draws.for_entity(id), delta_ppm)?;
            (maths::step(wage, k, true)?, 0)
        } else {
            let full = integer(&tx, id, "full_periods")?
                .checked_add(1)
                .ok_or(OVERFLOW)?;
            if full < gamma {
                (wage, full)
            } else {
                let k = maths::draw_ppm(&mut draws.for_entity(id), delta_ppm)?;
                (
                    maths::step(wage, k, false)?.max(1),
                    if reset { 0 } else { full },
                )
            }
        };
        set_whole(&mut tx, id, "wage", next)?;
        set_whole(&mut tx, id, "full_periods", full)?;
    }
    commit(tx)
}
