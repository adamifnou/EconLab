//! Hires labour and sells the good at prices the manifest posts.

use econlab_model::{Category, Module};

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
        install: |setup| {
            let (wage, price) = (whole(setup, "wage")?, whole(setup, "price")?);
            install(setup, Price::Posted(wage), Price::Posted(price))
        },
    }
}
