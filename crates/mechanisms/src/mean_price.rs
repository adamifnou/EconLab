//! Every agent knows the mean of all the sellers' prices.

use std::collections::BTreeSet;

use econlab_kernel::{EntityId, Process, Value, World};
use econlab_model::{Category, Concept, Description, Module};

use crate::{
    Failure, OVERFLOW, active, check, commit, integer, optional_text, optional_text_parameter,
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
            text_parameter("every"),
            optional_text_parameter("at"),
            optional_text_parameter("link"),
            optional_text_parameter("phase"),
        ],
        description: Description {
            inputs: "The names of the agent and seller types, the seller property `price`, the agent property `mean`, the period `every`, and optionally `at` (`start` or `end`, default `end`), `phase` (`information` or `planning`, default `information`) and `link`, a link type with Reference properties `buyer` and `seller`.".to_string(),
            outputs: "Each active agent's `mean`, set once each period.".to_string(),
            constraints: "The price must be a whole number from 0 and the mean a mutable whole number from 0 with no maximum. The mean is a whole number of the price's unit.".to_string(),
            information: "Without `link`, full information: every agent sees the price of every active seller. With `link`, an agent sees only the active sellers that a living link with it as `buyer` names as `seller`.".to_string(),
            randomness: "Uses no random streams.".to_string(),
            failure: "Refuses to install if a type or property (including the `link` type's `buyer` and `seller`) is missing or invalid, `every` is omitted or not a unit or period of the calendar, `at` is not valid, or `phase` is not `information` or `planning`. Stops the run with an error if an amount overflows.".to_string(),
            rule: "Each period, over all active sellers (with `link`, over each agent's known active sellers), the mean is the sum of their prices divided by their number, rounded to the nearest whole unit with ties going to the even number. Every active agent takes its mean. With no such sellers an agent keeps its value. With `phase` = `planning` it runs in the planning phase in manifest order, so listed after this month's pricing and search it uses their prices and sellers.".to_string(),
            source: "Lengnick, M. (2013), \"Agent-based macroeconomics: A baseline model\", Journal of Economic Behavior & Organization 86, p.108, eq 11 (the mean over the household's known sellers, with `link`); the full-information mode and the whole-number round-half-to-even rounding, in both modes, are EconLab design. Running it in planning after pricing and search follows Lengnick's protocol order (§2.2, A10, Fig 3 p.108).".to_string(),
            concepts: vec![
                (Concept::Interaction, "Every agent's information comes from the sellers: all of them, or with `link` the ones it knows.".to_string()),
                (Concept::Prediction, "The mean price is what an agent can expect to pay.".to_string()),
            ],
        },
        repeatable: false,
        install: |setup| {
            setup.declare_events(&["mean_price"]);
            let offset = period_offset(setup)?;
            let every = text(setup, "every")?;
            let (agent, seller) = (text(setup, "agent")?, text(setup, "seller")?);
            let (price, mean) = (text(setup, "price")?, text(setup, "mean")?);
            let link = optional_text(setup, "link");
            let phase = match optional_text(setup, "phase").as_deref() {
                None | Some("information") => "information",
                Some("planning") => "planning",
                Some(other) => {
                    return Err(format!("phase must be information or planning, not {other:?}").into());
                }
            };
            let world = setup.world();
            if let Some(link) = &link {
                check::reference(world, link, "buyer")?;
                check::reference(world, link, "seller")?;
            }
            check::entity_type(world, &agent, &[&mean], &[&mean])?;
            check::entity_type(world, &seller, &[&price], &[])?;
            setup
                .ticks(&every)
                .filter(|ticks| *ticks > 0)
                .ok_or_else(|| format!("{every} is not a unit or period of the calendar"))?;
            setup.add_process(Process {
                name: "mean_price".to_string(),
                phase: phase.to_string(),
                every,
                offset,
                run: Box::new(move |tick| {
                    let mut tx = tick.begin("mean_price", None, &[], &[])?;
                    let sellers = active(&tx, &seller);
                    // Each living link as (buyer, seller); empty without `link`.
                    let mut links = BTreeSet::new();
                    for id in link.iter().flat_map(|link| tx.living(link)) {
                        if let (Ok(Value::Reference(buyer)), Ok(Value::Reference(to))) =
                            (tx.property(id, "buyer"), tx.property(id, "seller"))
                        {
                            links.insert((buyer, to));
                        }
                    }
                    for id in active(&tx, &agent) {
                        let known: Vec<EntityId> = sellers
                            .iter()
                            .copied()
                            .filter(|to| link.is_none() || links.contains(&(id, *to)))
                            .collect();
                        if let Some(rounded) = rounded_mean(&tx, &known, &price)? {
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

/// The mean price of `sellers`, to the nearest whole unit with ties to the even number; `None` if there are none.
fn rounded_mean(world: &World, sellers: &[EntityId], price: &str) -> Result<Option<i64>, Failure> {
    let Ok(count) = i64::try_from(sellers.len()) else {
        return Ok(None);
    };
    if count == 0 {
        return Ok(None);
    }
    let mut sum = 0_i64;
    for id in sellers {
        sum = sum
            .checked_add(integer(world, *id, price)?)
            .ok_or(OVERFLOW)?;
    }
    let (low, rest) = (sum.div_euclid(count), sum.rem_euclid(count));
    let up = 2 * rest > count || (2 * rest == count && low.rem_euclid(2) == 1);
    Ok(Some(low + i64::from(up)))
}
