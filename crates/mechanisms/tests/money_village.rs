//! The village with money: the bakery pays for work and households pay for bread.

use econlab_kernel::{Change, EntityId, StockFlow, Value};
use econlab_mechanisms::{catalogue, money_village};
use econlab_model::Model;

mod common;

fn money(model: &Model, id: econlab_kernel::EntityId) -> i64 {
    match model.world().property(id, "money") {
        Ok(Value::Integer(n)) => n,
        other => panic!("{other:?}"),
    }
}

#[test]
fn the_village_with_money_matches_scope_3_every_day_of_a_year() {
    let mut model = Model::start(money_village(), &catalogue()).unwrap();
    let ids: Vec<_> = model.world().entity_ids().collect();
    let (households, others): (Vec<EntityId>, Vec<EntityId>) = ids
        .iter()
        .partition(|id| model.world().property(**id, "need").is_ok());
    let bakery = others[0];

    for day in 1..=365_i64 {
        assert_eq!(model.step(), Ok(day as u64));
        let world = model.world();
        assert_eq!(money(&model, bakery), 60, "day {day}");
        for id in &households {
            assert_eq!(money(&model, *id), 0, "day {day}");
            assert_eq!(
                world.property(*id, "unmet"),
                Ok(Value::Integer(0)),
                "day {day}"
            );
        }
        let total: i64 = ids.iter().map(|id| money(&model, *id)).sum();
        assert_eq!(total, 60, "day {day}");
        let bread: i64 = ids
            .clone()
            .iter()
            .map(|id| world.stock(*id, "bread").unwrap())
            .sum();
        assert_eq!(bread, 0, "day {day}");
        assert_eq!(
            world.stock_flow("labour"),
            Ok(StockFlow {
                inflows: 80 * day,
                outflows: 80 * day
            }),
            "day {day}"
        );
        assert_eq!(
            world.stock_flow("bread"),
            Ok(StockFlow {
                inflows: 30 * day,
                outflows: 30 * day
            }),
            "day {day}"
        );

        let events = model.take_events();
        assert_eq!(
            common::kinds(&events, day as u64),
            ["work", "hire", "produce", "sell", "consume", "expire"],
            "day {day}"
        );
        for kind in ["hire", "sell"] {
            let changes: Vec<&Change> = events
                .iter()
                .filter(|e| e.info.kind == kind)
                .flat_map(|e| e.changes.iter())
                .collect();
            assert!(
                changes
                    .iter()
                    .any(|c| matches!(c, Change::Transferred { .. })),
                "day {day} {kind}: no transfer"
            );
            assert!(
                changes
                    .iter()
                    .any(|c| matches!(c, Change::Property { name, .. } if name == "money")),
                "day {day} {kind}: no money change"
            );
        }
    }
}
