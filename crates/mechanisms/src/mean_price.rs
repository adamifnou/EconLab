//! Every agent knows the mean of all the sellers' prices.

use econlab_kernel::Process;
use econlab_model::{Category, Concept, Description, Module};

use crate::{
    OVERFLOW, active, check, commit, integer, optional_text, optional_text_parameter,
    period_offset, set_whole, text, text_parameter,
};

pub(crate) fn module() -> Module {
    Module {
        id: "mean_price".to_string(),
        version: 1,
        categories: vec![Category::Information],
        provides: vec![],
        requires: vec![],
        conflicts: vec![],
        parameters: vec![
            text_parameter("agent"),
            text_parameter("seller"),
            text_parameter("price"),
            text_parameter("mean"),
            optional_text_parameter("every"),
            optional_text_parameter("at"),
        ],
        description: Description {
            inputs: "The names of the agent and seller types, the seller property `price`, the agent property `mean`, and optionally the period `every` (default a day) with `at` (`start` or `end`, default `end`).".to_string(),
            outputs: "Each active agent's `mean`, set once each period.".to_string(),
            constraints: "The price must be a whole number from 0 and the mean a mutable whole number from 0 with no maximum. The mean is a whole number of the price's unit.".to_string(),
            information: "Full information: every agent sees the price of every active seller.".to_string(),
            randomness: "Uses no random streams.".to_string(),
            failure: "Refuses to install if a type or property is missing or invalid, or `every` or `at` is not valid. Stops the run with an error if an amount overflows.".to_string(),
            rule: "Each period, over all active sellers, the mean is the sum of their prices divided by their number, rounded to the nearest whole unit with ties going to the even number. Every active agent takes it. With no active sellers each agent keeps its value.".to_string(),
            source: "Full-information price benchmark, a design choice of EconLab: the rounding is round-half-to-even.".to_string(),
            concepts: vec![
                (Concept::Interaction, "Every agent's information comes from all the sellers.".to_string()),
                (Concept::Prediction, "The mean price is what an agent can expect to pay.".to_string()),
            ],
        },
        install: |setup| {
            setup.declare_events(&["mean_price"]);
            let offset = period_offset(setup)?;
            let every = optional_text(setup, "every").unwrap_or_else(|| "day".to_string());
            let (agent, seller) = (text(setup, "agent")?, text(setup, "seller")?);
            let (price, mean) = (text(setup, "price")?, text(setup, "mean")?);
            let world = setup.world();
            check::entity_type(world, &agent, &[&mean], &[&mean])?;
            check::entity_type(world, &seller, &[&price], &[])?;
            setup
                .ticks(&every)
                .filter(|ticks| *ticks > 0)
                .ok_or_else(|| format!("{every} is not a unit or period of the calendar"))?;
            setup.add_process(Process {
                name: "mean_price".to_string(),
                phase: "information".to_string(),
                every,
                offset,
                run: Box::new(move |tick| {
                    let mut tx = tick.begin("mean_price", None, &[], &[])?;
                    let sellers = active(&tx, &seller);
                    if let Ok(count) = i64::try_from(sellers.len())
                        && count > 0
                    {
                        let mut sum = 0_i64;
                        for id in sellers {
                            sum = sum.checked_add(integer(&tx, id, &price)?).ok_or(OVERFLOW)?;
                        }
                        let (low, rest) = (sum.div_euclid(count), sum.rem_euclid(count));
                        let up = 2 * rest > count || (2 * rest == count && low % 2 == 1);
                        let rounded = low + i64::from(up);
                        for id in active(&tx, &agent) {
                            set_whole(&mut tx, id, &mean, rounded)?;
                        }
                    }
                    commit(tx)
                }),
            });
            Ok(())
        },
    }
}
