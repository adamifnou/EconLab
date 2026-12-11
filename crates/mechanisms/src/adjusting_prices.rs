//! Hires labour and sells the good at prices each seller sets for itself.

use econlab_kernel::ValueType;
use econlab_model::{Category, Module, Parameter};

use crate::{
    check, daily, interface,
    market::{Market, Price, market},
    text, text_parameter, whole,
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
            percentage("wage_change"),
            percentage("price_change"),
        ],
        install: |setup| {
            let household = text(setup, "household")?;
            let producer = text(setup, "producer")?;
            let labour = text(setup, "labour")?;
            let good = text(setup, "good")?;
            let money = text(setup, "money")?;
            let (wage_change, price_change) =
                (whole(setup, "wage_change")?, whole(setup, "price_change")?);
            if money == "wanted" {
                return Err("parameter money names the property wanted".into());
            }
            let world = setup.world();
            check::entity_type(world, &household, &["wanted", &money], &[&money])?;
            check::entity_type(world, &producer, &[&money], &[&money])?;
            check::transferable(world, &labour)?;
            check::transferable(world, &good)?;
            check::different("type", ("household", &household), ("producer", &producer))?;
            check::different("resource", ("labour", &labour), ("good", &good))?;
            let hire = Market {
                buyers: producer.clone(),
                sellers: household.clone(),
                resource: labour,
                money: money.clone(),
                price: Price::Own("wage", wage_change),
                wanted: None,
                kind: "hire",
            };
            let sell = Market {
                buyers: household,
                sellers: producer,
                resource: good,
                money,
                price: Price::Own("price", price_change),
                wanted: Some("wanted"),
                kind: "sell",
            };
            setup.add_process(daily("labour", "planning", move |tick| market(tick, &hire)));
            setup.add_process(daily("goods", "allocation", move |tick| {
                market(tick, &sell)
            }));
            Ok(())
        },
    }
}
