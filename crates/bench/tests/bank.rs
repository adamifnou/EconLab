//! The flagship village with credit (ticket 124): a `lender` owned by the state, capitalised at
//! the start, lending to bakeries for 360 days with 44's check on every tick.

use econlab_bench::{choose, growth_village_with_bank};
use econlab_kernel::{Change, EntityId, Event, Status, Value, World};
use econlab_mechanisms::accounting::flows;
use econlab_mechanisms::catalogue;
use econlab_model::Model;

const CAPITAL: i64 = 25_000;

fn whole(world: &World, id: EntityId, name: &str) -> i64 {
    match world.property(id, name) {
        Ok(Value::Integer(n)) => n,
        other => panic!("{name} of {id:?}: {other:?}"),
    }
}

fn of_type(world: &World, name: &str) -> Vec<EntityId> {
    let all = world.entity_ids();
    all.filter(|id| world.type_name(*id).is_ok_and(|kind| kind == name))
        .collect()
}

/// The lender's equity: its loans less the money it has issued net of what it has destroyed.
fn equity(world: &World, lender: EntityId) -> i64 {
    let loans: i64 = of_type(world, "loan")
        .into_iter()
        .filter(|id| matches!(world.status(*id), Ok(Status::Active | Status::Created)))
        .map(|id| whole(world, id, "principal"))
        .sum();
    loans - (whole(world, lender, "issued") - whole(world, lender, "destroyed"))
}

/// What the events say the lender's equity changed by: interest paid, arrears paid at a closure,
/// less dividends and principal written off. Money paid by a borrower falls by what it pays.
fn explained(events: &[Event]) -> i64 {
    let mut sum = 0;
    for event in events {
        for change in &event.changes {
            let Change::Property {
                name,
                before: Value::Integer(before),
                after: Value::Integer(after),
                ..
            } = change
            else {
                continue;
            };
            sum += match (event.info.kind.as_str(), name.as_str()) {
                ("interest", "money") | ("resolve", "arrears") => before - after,
                ("dividend", "money") => before - after,
                ("write_off", "principal") => after - before,
                _ => 0,
            };
        }
    }
    sum
}

/// Whether the process `first` runs before `second` in the tick.
fn runs_before(processes: &[(String, String)], first: &str, second: &str) -> bool {
    let at = |name: &str| processes.iter().position(|(_, n)| n == name).unwrap();
    at(first) < at(second)
}

#[test]
fn the_bank_lends_before_the_labour_market_and_is_serviced_before_business() {
    let model = Model::start(growth_village_with_bank(100), &catalogue()).unwrap();
    let processes = model.processes();
    assert!(
        runs_before(&processes, "bank/lend", "adjusting_prices/labour"),
        "{processes:?}"
    );
    assert!(
        runs_before(&processes, "bank/service", "business/run"),
        "{processes:?}"
    );
}

#[test]
fn the_village_with_a_bank_is_capitalised_by_the_state_and_lends_for_a_year_within_its_books() {
    let mut model = Model::start(growth_village_with_bank(1_000), &catalogue())
        .unwrap_or_else(|error| panic!("must start: {error}"));
    let lender = of_type(model.world(), "lender")[0];
    let state = of_type(model.world(), "state")[0];
    assert_eq!(
        model.world().property(lender, "owner"),
        Ok(Value::Reference(state))
    );
    assert_eq!(whole(model.world(), state, "money"), 0);
    assert_eq!(whole(model.world(), lender, "destroyed"), CAPITAL);
    assert_eq!(equity(model.world(), lender), CAPITAL);
    model.take_events();

    let (mut lent, mut saved, mut told) = (0, 0, 0);
    for day in 1..=360 {
        let tick = model
            .step()
            .unwrap_or_else(|error| panic!("day {day}: {error}"));
        assert_eq!(tick, day);
        let events = model.take_events();
        lent += events.iter().filter(|e| e.info.kind == "lend").count();
        let tick_flows = flows(&model, &events).unwrap();
        for row in &tick_flows.rows {
            assert_eq!(row.total, 0, "day {day}: {} does not net to 0", row.name);
        }
        told += explained(&events);
        saved += (tick_flows.saving.iter())
            .find(|(id, _)| *id == lender)
            .map_or(0, |(_, amount)| *amount);
        if day % 30 == 0 {
            assert_eq!(
                equity(model.world(), lender),
                CAPITAL + saved,
                "day {day}: the lender's equity is its capital plus what it has saved"
            );
            assert_eq!(
                equity(model.world(), lender) - CAPITAL,
                told,
                "day {day}: the events explain the change in the lender's equity"
            );
        }
    }
    assert!(lent > 0, "no loan was granted in a year");
}

#[test]
fn the_bank_flag_picks_the_variant_and_a_distinct_output_file() {
    let args = |flags: &[&str]| -> Vec<String> { flags.iter().map(|s| s.to_string()).collect() };

    let (plan, path) = choose(&args(&["--scale", "--bank"]));
    assert_eq!(plan.tiers(), [("Scale target", 300_000, 360)]);
    assert!(plan.bank());
    assert_eq!(path, "target/benchmarks/scale-bank.md");

    let (plan, path) = choose(&args(&["--quick", "--bank"]));
    assert_eq!(plan.tiers(), [("Development", 100, 30)]);
    assert!(plan.bank());
    assert_eq!(path, "target/benchmarks/quick-bank.md");

    let (plan, path) = choose(&args(&["--bank"]));
    assert!(plan.bank());
    assert_eq!(path, "docs/benchmarks/phase-2-bank.md");

    // Without the flag nothing changes.
    for (flags, expected) in [
        (&["--scale"][..], "target/benchmarks/scale.md"),
        (&["--quick"][..], "target/benchmarks/quick.md"),
        (
            &["--scale", "--accounting"][..],
            "target/benchmarks/scale-accounting.md",
        ),
        (&[][..], "docs/benchmarks/phase-2.md"),
    ] {
        let (plan, path) = choose(&args(flags));
        assert!(!plan.bank());
        assert_eq!(path, expected);
    }
}
