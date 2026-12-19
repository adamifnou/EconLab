//! Hires labour and sells the good at prices each seller sets for itself.

use econlab_kernel::ValueType;
use econlab_model::{Category, Concept, Description, Module, Parameter};

use crate::{
    interface,
    market::{Price, install},
    optional_text_parameter, per_agent, setting, text, text_parameter,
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
        ],
        description: Description {
            inputs: "As posted_prices, plus each household's wage and each producer's price, and the percentage each moves by.".to_string(),
            outputs: "Labour and the good traded for money, and each seller's own wage or price moved after the market.".to_string(),
            constraints: "Money is conserved. A price never falls below 1. Each seller changes its price by a percentage from 0 to 100.".to_string(),
            information: "Each seller sees only whether it sold out, and each buyer sees the sellers' posted prices; there is no market-wide price.".to_string(),
            randomness: "Uses one stream, `rationing`, to decide by chance who is rationed on the long side of each price group.".to_string(),
            failure: "Refuses to install if a type or property is missing, a needed interface is not provided, or the money parameter names a property the module sets. Stops the run with an error if an amount overflows.".to_string(),
            rule: "Each seller sets its own price. Markets clear from the cheapest price up, with chance rationing at a tie. After the market a seller that sold out raises its price by its percentage and one that did not lowers it, so prices drift toward what clears.".to_string(),
            source: "Price adjustment by excess demand is the tatonnement idea (Walras 1874; Arrow & Hurwicz 1958); the rule here is EconLab's own and follows no single published model.".to_string(),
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
