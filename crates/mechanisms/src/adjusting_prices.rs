//! Hires labour and sells the good at prices each seller sets for itself.

use econlab_kernel::ValueType;
use econlab_model::{Category, Module, Parameter};

use crate::{
    interface,
    market::{Price, install},
    optional_text_parameter, setting, text, text_parameter,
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
            Parameter {
                per_agent: true,
                ..percentage("wage_change")
            },
            Parameter {
                per_agent: true,
                ..percentage("price_change")
            },
            optional_text_parameter("hiring"),
        ],
        install: |setup| {
            let (household, producer) = (text(setup, "household")?, text(setup, "producer")?);
            let wage_change = setting(setup, "wage_change", &household, 0, Some(100))?;
            let price_change = setting(setup, "price_change", &producer, 0, Some(100))?;
            install(
                setup,
                Price::Own("wage", wage_change),
                Price::Own("price", price_change),
            )
        },
    }
}
