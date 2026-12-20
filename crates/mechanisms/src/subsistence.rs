//! Households work, decide how much they want, and eat.

use econlab_kernel::Tick;
use econlab_model::{Category, Concept, Description, Module, Setup};

use crate::{
    Failure, OVERFLOW, Setting, active, check, commit, daily, integer, interface, per_agent,
    set_whole, setting, text, text_parameter, whole_parameter,
};

pub(crate) fn module() -> Module {
    Module {
        id: "subsistence".to_string(),
        version: 2,
        categories: vec![Category::Behavior],
        provides: vec![interface("household_demand", 2)],
        requires: vec![],
        conflicts: vec![],
        parameters: vec![
            text_parameter("household"),
            text_parameter("labour"),
            text_parameter("good"),
            per_agent(whole_parameter("reserve", 0, Some(0))),
        ],
        description: Description {
            inputs: "Each household's need, hours and reserve properties, its stock of the good, and the names of the household type, labour resource and good.".to_string(),
            outputs: "Labour added to each household each day, and the household's wanted, urgent and unmet properties; the good it eats is removed.".to_string(),
            constraints: "A household eats no more than it holds, and nothing is created or destroyed except labour made and the good eaten. Labour and the good must be different resources.".to_string(),
            information: "Only the household's own properties and stock; it sees no prices and no other agent.".to_string(),
            randomness: "It uses no random streams.".to_string(),
            failure: "Refuses to install if a type or resource is missing, lacks a needed property, or labour and good are the same resource. Stops the run with an error if an amount overflows.".to_string(),
            rule: "Each day a household supplies its hours of labour, wants the need it lacks in stock plus a reserve (urgent is the need alone), and later eats as much of the good as it holds up to its need, recording what stays unmet.".to_string(),
            source: "EconLab design; no published source.".to_string(),
            concepts: vec![
                (Concept::DecisionMaking, "A household decides how much of the good to want: its need plus a reserve, less what it holds.".to_string()),
                (Concept::Heterogeneity, "The reserve can be set per household.".to_string()),
            ],
        },
        install: |setup| {
            setup.declare_events(&["work", "consume"]);
            install(setup, "need")
        },
    }
}

/// Installs working and eating on the whole-number property `need`, which holds the need each
/// household is to meet today: its own `need`, or one another module sets earlier in the day.
pub(crate) fn install(setup: &mut Setup<'_>, today: &'static str) -> Result<(), Failure> {
    let household = text(setup, "household")?;
    let labour = text(setup, "labour")?;
    let good = text(setup, "good")?;
    let reserve = setting(setup, "reserve", &household)?;
    let world = setup.world();
    let mut used = vec!["need", "hours", "wanted", "urgent", "unmet"];
    let mut set = vec!["wanted", "urgent", "unmet"];
    if today != "need" {
        // Another module sets it, so it is used and written as well.
        used.push(today);
        set.push(today);
    }
    check::entity_type(world, &household, &used, &set)?;
    check::resource(world, &labour)?;
    check::resource(world, &good)?;
    check::different("resource", ("labour", &labour), ("good", &good))?;
    let (h, g) = (household.clone(), good.clone());
    setup.add_process(daily("work", "planning", move |tick| {
        work(tick, &household, &labour, &good, &reserve, today)
    }));
    setup.add_process(daily("eat", "consumption", move |tick| {
        eat(tick, &h, &g, today)
    }));
    Ok(())
}

fn work(
    tick: &mut Tick<'_>,
    household: &str,
    labour: &str,
    good: &str,
    reserve: &Setting,
    today: &str,
) -> Result<(), Failure> {
    let mut tx = tick.begin("work", None, &[], &[])?;
    for id in active(&tx, household) {
        let need = integer(&tx, id, today)?;
        let held = tx.stock(id, good)?;
        let wanted = need
            .checked_add(reserve.of(&tx, id)?)
            .and_then(|n| n.checked_sub(held))
            .ok_or(OVERFLOW)?
            .max(0);
        let urgent = need.checked_sub(held).ok_or(OVERFLOW)?.max(0);
        let hours = integer(&tx, id, "hours")?;
        if hours > 0 {
            tx.add(id, labour, hours)?;
        }
        set_whole(&mut tx, id, "wanted", wanted)?;
        set_whole(&mut tx, id, "urgent", urgent)?;
    }
    commit(tx)
}

fn eat(tick: &mut Tick<'_>, household: &str, good: &str, today: &str) -> Result<(), Failure> {
    let mut tx = tick.begin("consume", None, &[], &[])?;
    for id in active(&tx, household) {
        let need = integer(&tx, id, today)?;
        let eaten = need.min(tx.stock(id, good)?);
        if eaten > 0 {
            tx.remove(id, good, eaten)?;
        }
        set_whole(&mut tx, id, "unmet", need - eaten)?;
    }
    commit(tx)
}
