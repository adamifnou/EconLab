//! One employer per worker: workers' labour goes to the employer each day.

use econlab_kernel::{Status, Tick, Value};
use econlab_model::{Category, Concept, Description, Module};

use crate::{
    Failure, active, check, commit, daily, integer, optional_text_parameter, period_offset, text,
    text_parameter,
};

pub(crate) fn module() -> Module {
    Module {
        id: "employment".to_string(),
        version: 1,
        categories: vec![Category::Behavior],
        provides: vec![],
        requires: vec![],
        conflicts: vec![
            "posted_prices".to_string(),
            "adjusting_prices".to_string(),
            "subsistence".to_string(),
        ],
        parameters: vec![
            text_parameter("worker"),
            text_parameter("firm"),
            text_parameter("labour"),
            text_parameter("money"),
            text_parameter("every"),
            optional_text_parameter("at"),
            optional_text_parameter("cut"),
        ],
        description: Description {
            inputs: "Each worker's employer, hours, worked, income and jobless properties, each firm's money, wage, employees, vacancies and usual wage, and the names of the worker and firm types, the labour resource, the money property and the pay period `every`, with `at` choosing its tick (`start` or `end`).".to_string(),
            outputs: "Labour added to each employer each day, workers' worked, jobless and income properties, firms' employees, and wages paid from firm to worker at the end of each period.".to_string(),
            constraints: "Money is conserved: wages move from firm to worker and never exceed what the firm holds. A firm that cannot pay the full wage cuts it. Labour reaches only an active firm.".to_string(),
            information: "A worker's own employer and hours; a firm sees its own money, wage and linked workers; nobody sees prices or other firms.".to_string(),
            randomness: "It uses no random streams.".to_string(),
            failure: "Refuses to install if a type or resource is missing, lacks a needed property, or conflicts with posted_prices, adjusting_prices or subsistence. Stops the run with an error if an amount overflows.".to_string(),
            rule: "Each day an employed worker's hours of labour go to its employer, and an unemployed worker supplies none. At each period's end a firm pays each linked worker the wage in proportion to the days it was linked; a firm that cannot pay cuts its wage to what it can pay, and with `cut` = `period` the wage returns to the usual one next period. `at` picks the tick of the pay run: `start` the first of the period, `end` (the default, also when `at` is null) the last.".to_string(),
            source: "EconLab design; no published source.".to_string(),
            concepts: vec![
                (Concept::DecisionMaking, "A firm that cannot pay its wage bill decides to cut the wage.".to_string()),
                (Concept::Heterogeneity, "Each worker has its own hours and employer, and each firm its own wage.".to_string()),
            ],
        },
        install: |setup| {
            setup.declare_events(&["work"]);
            // Only validates `at` until the period-end pay run exists.
            period_offset(setup)?;
            let worker = text(setup, "worker")?;
            let firm = text(setup, "firm")?;
            let labour = text(setup, "labour")?;
            let money = text(setup, "money")?;
            let world = setup.world();
            check::different("type", ("worker", &worker), ("firm", &firm))?;
            check::resource(world, &labour)?;
            check::entity_type(
                world,
                &worker,
                &[&money, "hours", "worked", "income"],
                &["worked", "income"],
            )?;
            check::entity_type(
                world,
                &firm,
                &[&money, "wage", "employees", "vacancies"],
                &["wage", "employees"],
            )?;
            check::reference(world, &worker, "employer")?;
            setup.add_process(daily("work", "planning", move |tick| {
                work(tick, &worker, &firm, &labour)
            }));
            Ok(())
        },
    }
}

/// Each employed worker's hours of labour go to its employer, if that is an active firm.
fn work(tick: &mut Tick<'_>, worker: &str, firm: &str, labour: &str) -> Result<(), Failure> {
    let mut tx = tick.begin("work", None, &[], &[])?;
    for id in active(&tx, worker) {
        let Value::Reference(employer) = tx.property(id, "employer")? else {
            continue;
        };
        let works_for_firm = tx.type_name(employer).is_ok_and(|name| name == firm)
            && matches!(tx.status(employer), Ok(Status::Active));
        let hours = integer(&tx, id, "hours")?;
        if works_for_firm && hours > 0 {
            tx.add(employer, labour, hours)?;
        }
    }
    commit(tx)
}
