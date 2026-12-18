//! Households work, decide how much they want, and eat.

use econlab_kernel::Tick;
use econlab_model::{Category, Module, Parameter};

use crate::{
    Failure, OVERFLOW, Setting, active, check, commit, daily, integer, interface, set_whole,
    setting, text, text_parameter, whole_parameter,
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
            Parameter {
                per_agent: true,
                ..whole_parameter("reserve", 0, Some(0))
            },
        ],
        install: |setup| {
            let household = text(setup, "household")?;
            let labour = text(setup, "labour")?;
            let good = text(setup, "good")?;
            let reserve = setting(setup, "reserve", &household, 0, None)?;
            let world = setup.world();
            check::entity_type(
                world,
                &household,
                &["need", "hours", "wanted", "urgent", "unmet"],
                &["wanted", "urgent", "unmet"],
            )?;
            check::resource(world, &labour)?;
            check::resource(world, &good)?;
            check::different("resource", ("labour", &labour), ("good", &good))?;
            let (h, g) = (household.clone(), good.clone());
            setup.add_process(daily("work", "planning", move |tick| {
                work(tick, &household, &labour, &good, &reserve)
            }));
            setup.add_process(daily("eat", "consumption", move |tick| eat(tick, &h, &g)));
            Ok(())
        },
    }
}

fn work(
    tick: &mut Tick<'_>,
    household: &str,
    labour: &str,
    good: &str,
    reserve: &Setting,
) -> Result<(), Failure> {
    let mut tx = tick.begin("work", None, &[], &[])?;
    for id in active(&tx, household) {
        let need = integer(&tx, id, "need")?;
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

fn eat(tick: &mut Tick<'_>, household: &str, good: &str) -> Result<(), Failure> {
    let mut tx = tick.begin("consume", None, &[], &[])?;
    for id in active(&tx, household) {
        let need = integer(&tx, id, "need")?;
        let eaten = need.min(tx.stock(id, good)?);
        if eaten > 0 {
            tx.remove(id, good, eaten)?;
        }
        set_whole(&mut tx, id, "unmet", need - eaten)?;
    }
    commit(tx)
}
