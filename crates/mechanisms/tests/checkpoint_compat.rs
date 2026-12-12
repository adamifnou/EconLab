//! A checkpoint saved by the code before ticket 17 loads and runs on identically: the events of
//! every later day and the checkpoint at the end match what that code produced.
//!
//! The fixtures were made on the code of ticket 16: a village with `population`, `business`,
//! `adjusting_prices` and `issued_money`, seed 3, saved on day 90 and run on to day 180.
//! `village.events` has a line per day: the number of events, a hash of them, and their kinds.

use econlab_mechanisms::catalogue;
use econlab_model::Model;

#[test]
fn an_old_checkpoint_loads_and_runs_on_with_the_same_events_and_the_same_final_checkpoint() {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures");
    let read = |name: &str| std::fs::read_to_string(format!("{dir}/{name}")).unwrap();
    let mut model = Model::load(&read("village.checkpoint"), &catalogue()).unwrap();
    assert_eq!(model.tick(), 90);
    assert!(model.take_events().is_empty());

    let expected = read("village.events");
    for (day, line) in (91..=180).zip(expected.lines()) {
        assert_eq!(model.step(), Ok(day));
        let events = model.take_events();
        let hash = format!("{events:?}")
            .bytes()
            .fold(0xcbf2_9ce4_8422_2325u64, |h, b| {
                (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
            });
        let kinds: Vec<_> = events.iter().map(|e| e.info.kind.as_str()).collect();
        let today = format!("{} {hash:016x} {}", events.len(), kinds.join(","));
        assert_eq!(today, line, "events of day {day}");
    }
    assert_eq!(expected.lines().count(), 90);
    assert_eq!(model.save().unwrap(), read("village.final"));
}
