//! Households work, decide how much they want, and eat.

use econlab_kernel::{Tick, Value};
use econlab_model::{Category, Module};

use crate::{
    Failure, OVERFLOW, active, check, commit, daily, integer, interface, text, text_parameter,
    whole, whole_parameter,
};

pub(crate) fn module() -> Module {
    Module {
        id: "subsistence".to_string(),
        version: 1,
        categories: vec![Category::Behavior],
        provides: vec![interface("household_demand")],
        requires: vec![],
        conflicts: vec![],
        parameters: vec![
            text_parameter("household"),
            text_parameter("labour"),
            text_parameter("good"),
            whole_parameter("reserve", 0, Some(0)),
        ],
        install: |setup| {
            let household = text(setup, "household")?;
            let labour = text(setup, "labour")?;
            let good = text(setup, "good")?;
            let reserve = whole(setup, "reserve")?;
            let world = setup.world();
            check::entity_type(
                world,
                &household,
                &["need", "hours", "wanted", "unmet"],
                &["wanted", "unmet"],
            )?;
            check::resource(world, &labour)?;
            check::resource(world, &good)?;
            check::different("resource", ("labour", &labour), ("good", &good))?;
            let (h, g) = (household.clone(), good.clone());
            setup.add_process(daily("work", "planning", move |tick| {
                work(tick, &household, &labour, &good, reserve)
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
    reserve: i64,
) -> Result<(), Failure> {
    let mut plan = vec![];
    for id in active(tick, household) {
        let need = integer(tick, id, "need")?;
        let held = tick.stock(id, good)?;
        let wanted = need
            .checked_add(reserve)
            .and_then(|n| n.checked_sub(held))
            .ok_or(OVERFLOW)?
            .max(0);
        let changed = wanted != integer(tick, id, "wanted")?;
        plan.push((id, integer(tick, id, "hours")?, wanted, changed));
    }
    let mut tx = tick.begin("work", None, &[], &[])?;
    for (id, hours, wanted, changed) in plan {
        if hours > 0 {
            tx.add(id, labour, hours)?;
        }
        if changed {
            tx.set_property(id, "wanted", Value::Integer(wanted))?;
        }
    }
    commit(tx)
}

fn eat(tick: &mut Tick<'_>, household: &str, good: &str) -> Result<(), Failure> {
    let mut plan = vec![];
    for id in active(tick, household) {
        let need = integer(tick, id, "need")?;
        let eaten = need.min(tick.stock(id, good)?);
        let unmet = need - eaten;
        let changed = unmet != integer(tick, id, "unmet")?;
        plan.push((id, eaten, unmet, changed));
    }
    let mut tx = tick.begin("consume", None, &[], &[])?;
    for (id, eaten, unmet, changed) in plan {
        if eaten > 0 {
            tx.remove(id, good, eaten)?;
        }
        if changed {
            tx.set_property(id, "unmet", Value::Integer(unmet))?;
        }
    }
    commit(tx)
}
