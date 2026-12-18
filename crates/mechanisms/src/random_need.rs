//! Households whose need moves by a random amount each day, then work and eat as in `subsistence`.
//!
//! Each household's `need_today` is its `need` plus a whole number drawn from `-variation` to
//! `variation`, clipped at 0. Clipping means that when the variation exceeds the need, the mean
//! need today is above `need`. The shock is per household, not per person. The reserve is added to
//! `need_today`, so the day's shock goes into demand.

use econlab_model::{Category, Module};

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
        ],
        install: |setup| {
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
