//! A firm with an open vacancy raises its wage by a random step at the start of each period.

use econlab_kernel::{Process, Tick};
use econlab_model::{Category, Concept, Description, Module};

use crate::{
    Failure, active, check, commit, integer, maths, optional_text, optional_text_parameter,
    set_whole, text, text_parameter, whole, whole_parameter,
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
        ],
        description: Description {
            inputs: "Each firm's wage, full_periods and vacancies properties, the name of the firm type, the period `every`, with `at` that can only be `start` or null (`end` is refused), `delta_ppm`, the largest step δ in parts per million from 0 to 1,000,000, and `gamma`, a whole number of at least 1 that the wage cut will use.".to_string(),
            outputs: "Each active firm's wage and full_periods, set once at each period's start after the first.".to_string(),
            constraints: "A wage never falls here and rises by at most δ of itself; the raise is rounded down. full_periods is never below 0.".to_string(),
            information: "Each firm sees only its own wage and vacancies.".to_string(),
            randomness: "Uses one stream, `raise`, with one draw for each firm with a vacancy, keyed by the firm so results do not depend on visiting order.".to_string(),
            failure: "Refuses to install if `at` is `end`, `delta_ppm` is outside 0 to 1,000,000, the type is missing, or it lacks a whole-number `wage`, `full_periods` (both writable) or `vacancies`. Stops the run with an error if an amount overflows.".to_string(),
            rule: "Nothing happens in the run's first period. At each later period's `start`, each active firm with at least one vacancy draws k from 0 to δ and raises its wage w to w plus w times k divided by 1,000,000, rounded down; its full_periods return to 0. A firm with no vacancy keeps its wage. The cut is not yet implemented.".to_string(),
            source: "Lengnick, M. (2013), \"Agent-based macroeconomics: A baseline model\", Journal of Economic Behavior & Organization 86, eq. 5, pp.106-107; the whole-number rounding is EconLab design.".to_string(),
            concepts: vec![
                (Concept::DecisionMaking, "A firm that cannot fill a vacancy decides to offer a higher wage.".to_string()),
                (Concept::Stochasticity, "The size of each raise is a random draw.".to_string()),
                (Concept::Heterogeneity, "Each firm holds its own wage and vacancies and draws its own step.".to_string()),
            ],
        },
        install: |setup| {
            if optional_text(setup, "at").as_deref() == Some("end") {
                return Err("at = end is refused: wages are set on a period's first tick".into());
            }
            let every = text(setup, "every")?;
            let firm = text(setup, "firm")?;
            let delta = whole(setup, "delta_ppm")?;
            if delta > 1_000_000 {
                return Err(format!("delta_ppm must be from 0 to 1000000, not {delta}").into());
            }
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
                run: Box::new(move |tick| raise(tick, &firm, delta)),
            });
            Ok(())
        },
    }
}

/// Each firm with a vacancy raises its wage by up to `delta_ppm` of itself, after the first period.
fn raise(tick: &mut Tick<'_>, firm: &str, delta_ppm: i64) -> Result<(), Failure> {
    if tick.number() == 1 {
        return Ok(());
    }
    // Each draw is keyed by the firm, so it does not depend on visiting order.
    let draws = tick.random("raise");
    let mut tx = tick.begin("vacancy_wage", None, &[], &[])?;
    for id in active(&tx, firm) {
        if integer(&tx, id, "vacancies")? > 0 {
            let k = maths::draw_ppm(&mut draws.for_entity(id), delta_ppm)?;
            let wage = maths::step(integer(&tx, id, "wage")?, k, true)?;
            set_whole(&mut tx, id, "wage", wage)?;
            set_whole(&mut tx, id, "full_periods", 0)?;
        }
    }
    commit(tx)
}
