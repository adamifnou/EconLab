mod common;
use common::population::{home, person, spec};
use econlab_kernel::Value;

#[test]
fn installing_places_homeless_people_in_turn_and_sets_each_households_need_and_hours() {
    // Y = 360. Ages at tick 0: born -7200 is 19 (row 0), born -7201 is exactly 20 (row 20).
    let mut world = spec();
    world.homes = vec![home(0, 0); 3];
    world.people = vec![
        person(0, None),        // age 0: needs 2, works 0
        person(-9000, None),    // 24: needs 3, works 8
        person(-25200, None),   // 69: needs 2, works 0
        person(-7201, Some(0)), // 20: needs 3, works 8; already housed, skipped in the turn
        person(-7200, None),    // 19: needs 2, works 0
        person(-7201, None),    // 20: needs 3, works 8
    ];
    let model = world.start().unwrap();
    let state = model.world();

    // The turn runs over households 0, 1, 2, 0, 1, skipping person 3.
    let lives_in = [0, 1, 2, 0, 0, 1];
    for (number, household) in lives_in.into_iter().enumerate() {
        assert_eq!(
            state.property(world.person_id(number), "home"),
            Ok(Value::Reference(world.household_id(household))),
            "person {number}"
        );
    }
    for (number, (need, hours)) in [(7, 8), (6, 16), (2, 0)].into_iter().enumerate() {
        let id = world.household_id(number);
        assert_eq!(
            state.property(id, "need"),
            Ok(Value::Integer(need)),
            "household {number}"
        );
        assert_eq!(
            state.property(id, "hours"),
            Ok(Value::Integer(hours)),
            "household {number}"
        );
    }

    let settles: Vec<_> = state
        .events()
        .iter()
        .filter(|e| e.info.kind == "settle")
        .collect();
    assert_eq!(settles.len(), 1);
    assert_eq!((settles[0].info.tick, settles[0].info.source), (0, None));
    assert_eq!(state.events().len(), 2); // setup, then settle
}
