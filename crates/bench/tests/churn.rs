//! At 1,000 people businesses keep opening and closing through a scenario year.
//!
//! Over 360 days of `growth_village(1_000)`, tracking `living("bakery")` each day:
//! - opened: a bakery alive on some day that was not alive at the start;
//! - closed: a bakery alive on some day that is no longer alive on a later day;
//! - some bakery is open on every day.
//!
//! Each of these must hold at least once.

use econlab_bench::growth_village;
use econlab_mechanisms::catalogue;
use econlab_model::Model;
use std::collections::BTreeSet;

#[test]
fn bakeries_open_and_close_within_a_year_at_1000_people() {
    let mut model = Model::start(growth_village(1_000), &catalogue()).unwrap();
    let start: BTreeSet<_> = model.world().living("bakery").collect();
    let mut ever = start.clone();
    let (mut opened, mut closed, mut empty_days) = (0, 0, 0);
    let mut previous = start.clone();

    for day in 1..=360 {
        model
            .step()
            .unwrap_or_else(|error| panic!("day {day}: {error}"));
        model.take_events();
        let today: BTreeSet<_> = model.world().living("bakery").collect();
        if today.is_empty() {
            empty_days += 1;
        }
        opened += today.iter().filter(|id| ever.insert(**id)).count();
        closed += previous.difference(&today).count();
        previous = today;
    }

    assert!(opened >= 1, "no bakery opened in a year (closed {closed})");
    assert!(closed >= 1, "no bakery closed in a year (opened {opened})");
    assert_eq!(empty_days, 0, "{empty_days} days with no open bakery");
}
