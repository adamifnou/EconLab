//! What households want and eat: unmet need and the reserve.

use econlab_kernel::{Property, Value, ValueType};
use econlab_mechanisms::catalogue;
use econlab_model::Model;

mod common;
use common::{bakery, gift, household, set_parameter, transfers, uses, village_of, village_with};

#[test]
fn unmet_is_the_need_not_eaten_in_a_shortage_and_returns_to_zero_once_there_is_enough() {
    let mut manifest = village_with(&[4, 2, 2], 4);
    manifest.modules.push(uses("gift"));
    let mut modules = catalogue();
    modules.push(gift());
    let mut model = Model::start(manifest, &modules).unwrap();
    let ids: Vec<_> = model.world().entity_ids().collect();
    let unmet = |model: &Model| -> Vec<Value> {
        ids[..3]
            .iter()
            .map(|id| model.world().property(*id, "unmet").unwrap())
            .collect()
    };
    // Day 1: 4 loaves for claims of 4, 2 and 2 are shared exactly 2, 1 and 1, so each is short by half.
    model.step().unwrap();
    assert_eq!(unmet(&model), [2, 1, 1].map(Value::Integer));
    // Day 2: 10 loaves arrive for households wanting 4, 2 and 2.
    model.step().unwrap();
    assert_eq!(unmet(&model), [0, 0, 0].map(Value::Integer));
}

#[test]
fn a_reserve_is_built_then_kept_and_a_household_holding_enough_asks_for_nothing() {
    let mut manifest = village_of(vec![
        household(3, 0, 0),
        household(3, 0, 20),
        household(3, 0, 8),
        bakery(100),
    ]);
    set_parameter(&mut manifest, "subsistence", "reserve", Value::Integer(5));
    let mut model = Model::start(manifest, &catalogue()).unwrap();
    let ids: Vec<_> = model.world().entity_ids().collect();
    let (h0, h1, h2, baker) = (ids[0], ids[1], ids[2], ids[3]);
    let bread = "bread".to_string();
    for day in 1..=5_i64 {
        model.step().unwrap();
        let world = model.world();
        assert_eq!(world.stock(h0, "bread"), Ok(5), "day {day}");
        assert_eq!(world.stock(h1, "bread"), Ok(20 - 3 * day), "day {day}");
        assert_eq!(world.stock(h2, "bread"), Ok(5), "day {day}");
        assert_eq!(world.property(h1, "wanted"), Ok(Value::Integer(0)));
    }
    let events = model.take_events();
    // Day 1: the first household builds its reserve; the other two already hold 8 or more.
    assert_eq!(
        transfers(&events, 1, "allocate"),
        [(baker, h0, bread.clone(), 8)]
    );
    // From day 2 on, households that held 5 want only what they ate.
    for day in 2..=5 {
        assert_eq!(
            transfers(&events, day, "allocate"),
            [(baker, h0, bread.clone(), 3), (baker, h2, bread.clone(), 3)]
        );
    }
}

#[test]
fn urgent_is_the_part_of_todays_need_not_held_and_wanted_still_includes_the_reserve() {
    // Every village household starts with nothing urgent.
    let model = Model::start(econlab_mechanisms::village(), &catalogue()).unwrap();
    let households: Vec<_> = model.world().entity_ids().take(10).collect();
    for id in &households {
        assert_eq!(model.world().property(*id, "urgent"), Ok(Value::Integer(0)));
    }

    // Need 3 and a reserve of 10, holding none, part, all and more than all of today's need.
    let held = [0, 1, 3, 5];
    let mut groups: Vec<_> = held.iter().map(|bread| household(3, 0, *bread)).collect();
    groups.push(bakery(100));
    let mut manifest = village_of(groups);
    set_parameter(&mut manifest, "subsistence", "reserve", Value::Integer(10));
    let mut model = Model::start(manifest, &catalogue()).unwrap();
    let ids: Vec<_> = model.world().entity_ids().collect();
    model.step().unwrap();
    let read = |name: &str| -> Vec<Value> {
        ids[..4]
            .iter()
            .map(|id| model.world().property(*id, name).unwrap())
            .collect()
    };
    assert_eq!(read("urgent"), [3, 2, 0, 0].map(Value::Integer));
    assert_eq!(read("wanted"), [13, 12, 10, 8].map(Value::Integer));
}

#[test]
fn a_per_agent_reserve_is_read_from_each_households_own_property() {
    // Same need 3, nothing held; own buffers 0 and 4.
    let groups: Vec<_> = [0, 4]
        .iter()
        .map(|buffer| {
            let mut group = household(3, 0, 0);
            group
                .values
                .push(("buffer".to_string(), Value::Integer(*buffer).into()));
            group
        })
        .chain([bakery(100)])
        .collect();
    let mut manifest = village_of(groups);
    manifest
        .entity_types
        .iter_mut()
        .find(|entity| entity.name == "household")
        .unwrap()
        .properties
        .push(Property {
            name: "buffer".to_string(),
            value_type: ValueType::Integer {
                min: Some(0),
                max: Some(10),
            },
            optional: false,
            default: Value::Integer(0).into(),
            unit: None,
            mutable: true,
        });
    set_parameter(
        &mut manifest,
        "subsistence",
        "reserve",
        Value::String("buffer".to_string()),
    );

    let mut model = Model::start(manifest, &catalogue()).unwrap();
    let ids: Vec<_> = model.world().entity_ids().collect();
    model.step().unwrap();

    let wanted = |id| model.world().property(id, "wanted").unwrap();
    assert_eq!(wanted(ids[0]), Value::Integer(3));
    assert_eq!(wanted(ids[1]), Value::Integer(7));
}
