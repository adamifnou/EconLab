//! Hires labour and sells the good at prices each seller sets for itself.

use econlab_kernel::{Value, ValueType};
use econlab_model::{Category, Concept, Description, Module, Parameter};

use crate::{
    interface,
    market::{Price, install},
    optional_text_parameter, per_agent, setting, text, text_parameter, whole_parameter,
};

/// A percentage from 0 to 100, with no default.
fn percentage(name: &str) -> Parameter {
    Parameter {
        name: name.to_string(),
        value_type: ValueType::Integer {
            min: Some(0),
            max: Some(100),
        },
        default: None,
        unit: None,
        per_agent: false,
    }
}

pub(crate) fn module() -> Module {
    Module {
        id: "adjusting_prices".to_string(),
        version: 1,
        categories: vec![Category::Allocation],
        provides: vec![interface("allocation", 1)],
        requires: vec![interface("household_demand", 2), interface("money", 1)],
        conflicts: vec![
            "administrative_allocation".to_string(),
            "posted_prices".to_string(),
        ],
        parameters: vec![
            text_parameter("household"),
            text_parameter("producer"),
            text_parameter("labour"),
            text_parameter("good"),
            text_parameter("money"),
            per_agent(percentage("wage_change")),
            per_agent(percentage("price_change")),
            optional_text_parameter("hiring"),
            optional_text_parameter("link"),
            Parameter {
                value_type: ValueType::Integer {
                    min: Some(0),
                    max: Some(1_000_000),
                },
                default: Some(Value::Null),
                ..whole_parameter("switch_ppm", 0, None)
            },
            per_agent(Parameter {
                default: Some(Value::Null),
                ..whole_parameter("known", 1, None)
            }),
        ],
        description: Description {
            inputs: "As posted_prices, plus each household's wage and each producer's price, and the percentage each moves by. Optional `link` names a link entity type with mutable optional Reference properties `buyer` and `seller`, and `known` (whole, at least 1, per agent) is how many sellers each household keeps links to; `switch_ppm` (0 to 1,000,000, 0 if absent) is how far below its known seller's price, in parts per million, an unknown seller's price must be for a household to switch.".to_string(),
            outputs: "Labour and the good traded for money, and each seller's own wage or price moved after the market. With `link`, link entities, created with status Active, and the `seller` of an existing link rewritten when a household replaces or switches a seller.".to_string(),
            constraints: "Money is conserved. A price never falls below 1. Each seller changes its price by a percentage from 0 to 100.".to_string(),
            information: "With `link`, each household also knows the sellers it has a link entity to. Each seller sees only whether it sold out, and each buyer sees the sellers' posted prices; there is no market-wide price.".to_string(),
            randomness: "Uses the stream `rationing` to decide by chance who is rationed on the long side of each price group, and, with `link`, the stream `search`, keyed by household, to pick the sellers a household links to.".to_string(),
            failure: "Refuses to install if a type or property is missing, a needed interface is not provided, the money parameter names a property the module sets, or `known` or `switch_ppm` is given without `link`, or the link type lacks a mutable optional Reference `buyer` or `seller`. Stops the run with an error if an amount overflows.".to_string(),
            rule: "With `link`, before trade each household with fewer than `known` links to active sellers gets new links to distinct sellers it does not know until it has `known` or knows every active seller (links to closed sellers are reused, their `seller` rewritten, before new links are created); then each household draws one unknown active seller and one known seller and moves that link to the new seller if new price x 1,000,000 < old price x (1,000,000 - `switch_ppm`); households are then served one at a time in a random order, new each day, each buying from its linked sellers, cheapest first (ties by identifier), instead of the price groups below. Each seller sets its own price. Sellers with something to offer are grouped by price and trade from the cheapest group up; within a group the longer side is rationed by chance. After the market, a seller that sold out raises its price by its percentage and one that did not lowers it (never below 1); sellers with nothing to offer keep their price.".to_string(),
            source: "EconLab design; no published source.".to_string(),
            concepts: vec![
                (Concept::DecisionMaking, "Each seller sets its own wage or price and raises it after selling out, lowers it otherwise.".to_string()),
                (Concept::Interaction, "Buyers and sellers trade, cheapest price first.".to_string()),
                (Concept::Heterogeneity, "Price-change percentages can be set per agent.".to_string()),
                (Concept::Stochasticity, "The long side of a market is rationed by chance.".to_string()),
            ],
        },
        install: |setup| {
            let (household, producer) = (text(setup, "household")?, text(setup, "producer")?);
            let wage_change = setting(setup, "wage_change", &household)?;
            let price_change = setting(setup, "price_change", &producer)?;
            install(
                setup,
                Price::Own("wage", wage_change),
                Price::Own("price", price_change),
            )
        },
    }
}
