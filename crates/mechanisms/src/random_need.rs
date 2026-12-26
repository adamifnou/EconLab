//! Households whose need moves by a random amount each day, then work and eat as in `subsistence`.
//!
//! Each household's `need_today` is its `need` plus a whole number drawn from `-variation` to
//! `variation`, clipped at 0. Clipping means that when the variation exceeds the need, the mean
//! need today is above `need`. The shock is per household, not per person. The reserve is added to
//! `need_today`, so the day's shock goes into demand.

use econlab_model::{Category, Concept, Description, Module};

use crate::{
    OVERFLOW, active, commit, daily, integer, interface, per_agent, set_whole, setting,
    subsistence, text, text_parameter, whole_parameter,
};

pub(crate) fn module() -> Module {
    Module {
        id: "random_need".to_string(),
        version: 1,
        categories: vec![Category::Behavior],
        provides: vec![interface("household_demand", 2)],
        requires: vec![],
        conflicts: vec!["subsistence".to_string()],
        parameters: vec![
            text_parameter("household"),
            text_parameter("labour"),
            text_parameter("good"),
            per_agent(whole_parameter("reserve", 0, Some(0))),
            per_agent(whole_parameter("variation", 0, None)),
        ]
        .into_iter()
        .chain(subsistence::plan_parameters())
        .collect(),
        description: Description {
            inputs: "As subsistence, plus each household's variation, and the optional `plan`, `fixed_plan`, `plan_scale` and `plan_period`, which work as in subsistence. When the plan comes from `planned_spending`, `plan_scale` is 65536 times its `plan_unit`.".to_string(),
            outputs: "The household's need for today, then labour, wanted, urgent and unmet as in subsistence.".to_string(),
            constraints: "Today's need is never below 0. Clipping at 0 raises the mean when the variation exceeds the need. With a plan `reserve` must be 0.".to_string(),
            information: "Each household sees only its own need and its own random draw; the shocks are independent between households.".to_string(),
            randomness: "Uses one stream, `need`, with one draw for each household, so results do not depend on visiting order. With a plan it also uses the stream `plan`, as in subsistence.".to_string(),
            failure: "As subsistence: refuses to install on a missing type, resource or property, or if labour and good are the same resource, including the plan refusals: `plan` with a `reserve` other than 0 or without `plan_period` or `fixed_plan`, a `fixed_plan` that is `plan` or a property the module sets (`wanted`, `urgent`, `unmet` or `need_today`), `plan_period`, `fixed_plan` or `plan_scale` without `plan`, or a `plan_period` that is not a unit or period of the calendar. Stops the run with an error on an overflow or an invalid draw range.".to_string(),
            rule: "Each day a household's need is its normal need plus a random whole number from minus to plus its variation, clipped at 0; it then works and eats as in subsistence, so demand moves with the shock. With a plan it wants its share of the plan as in subsistence, whatever the shock, and eats everything it holds.".to_string(),
            source: "EconLab design; no published source.".to_string(),
            concepts: vec![
                (Concept::DecisionMaking, "As in subsistence, a household decides how much of the good to want: today's need plus a reserve, less what it holds, or, with a plan, its share of the period's plan.".to_string()),
                (Concept::Stochasticity, "Each household's need is shocked by an independent random draw every day.".to_string()),
                (Concept::Heterogeneity, "Reserve and variation can be set per household.".to_string()),
            ],
        },
        repeatable: false,
        install: |setup| {
            setup.declare_events(&["draw need"]);
            let household = text(setup, "household")?;
            let variation = setting(setup, "variation", &household)?;
            setup.add_process(daily("draw", "planning", move |tick| {
                // Each draw is keyed by the household, so it does not depend on visiting order.
                let draws = tick.random("need");
                let mut tx = tick.begin("draw need", None, &[], &[])?;
                for id in active(&tx, &household) {
                    let spread = variation.of(&tx, id)?;
                    let draw = draws.for_entity(id).between(-spread, spread)?;
                    let need = integer(&tx, id, "need")?;
                    let today = need.checked_add(draw).ok_or(OVERFLOW)?.max(0);
                    set_whole(&mut tx, id, "need_today", today)?;
                }
                commit(tx)
            }));
            subsistence::install(setup, "need_today")
        },
    }
}
