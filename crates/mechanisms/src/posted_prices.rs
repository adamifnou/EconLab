//! Hires labour and sells the good at prices the manifest posts.

use econlab_model::{Category, Module};

use crate::{
    check, daily, interface,
    market::{Market, Price, market},
    text, text_parameter, whole, whole_parameter,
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
        ],
        install: |setup| {
            let household = text(setup, "household")?;
            let producer = text(setup, "producer")?;
            let labour = text(setup, "labour")?;
            let good = text(setup, "good")?;
            let money = text(setup, "money")?;
            let (wage, price) = (whole(setup, "wage")?, whole(setup, "price")?);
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
                price: Price::Posted(wage),
                wanted: None,
                kind: "hire",
            };
            let sell = Market {
                buyers: household,
                sellers: producer,
                resource: good,
                money,
                price: Price::Posted(price),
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
