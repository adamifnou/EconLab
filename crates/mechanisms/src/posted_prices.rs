//! Hires labour and sells the good at prices the manifest posts.

use econlab_model::{Category, Concept, Description, Module};

use crate::{
    interface,
    market::{Price, install},
    optional_text_parameter, text_parameter, whole, whole_parameter,
};

pub(crate) fn module() -> Module {
    Module {
        id: "posted_prices".to_string(),
        version: 1,
        categories: vec![Category::Allocation],
        provides: vec![interface("allocation", 1)],
        requires: vec![interface("household_demand", 2), interface("money", 1)],
        conflicts: vec!["administrative_allocation".to_string()],
        parameters: vec![
            text_parameter("household"),
            text_parameter("producer"),
            text_parameter("labour"),
            text_parameter("good"),
            text_parameter("money"),
            whole_parameter("wage", 1, None),
            whole_parameter("price", 1, None),
            optional_text_parameter("hiring"),
        ],
        description: Description {
            inputs: "Household money, labour and wanted amounts; producer money and stock of the good; the posted wage and price; an optional hiring property.".to_string(),
            outputs: "Labour bought by producers and the good bought by households, with money moving the other way.".to_string(),
            constraints: "Money is conserved. A buyer cannot spend more than it holds, nor buy more than it wants. Every trade is at the posted price.".to_string(),
            information: "Every trader sees the one posted wage and price; each knows only its own money and wants.".to_string(),
            randomness: "Uses one stream, `rationing`, to decide by chance who is rationed on the long side of each market.".to_string(),
            failure: "Refuses to install if a type or property is missing, a needed interface is not provided, or the money parameter names a property the module sets. Stops the run with an error if an amount overflows.".to_string(),
            rule: "Each day labour and the good trade at prices posted in the manifest. Buyers demand what they can afford, up to what they want; if demand and supply differ, the larger side is rationed by chance and the shorter side trades in full.".to_string(),
            source: "EconLab design; no published source.".to_string(),
            concepts: vec![
                (Concept::Interaction, "Buyers and sellers trade at the posted prices.".to_string()),
                (Concept::Stochasticity, "The long side of a market is rationed by chance.".to_string()),
            ],
        },
        repeatable: false,
        install: |setup| {
            let (wage, price) = (whole(setup, "wage")?, whole(setup, "price")?);
            install(setup, Some(Price::Posted(wage)), Price::Posted(price))
        },
    }
}
