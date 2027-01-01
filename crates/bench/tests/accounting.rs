//! The benchmark with the `accounting` module loaded (ticket 44): the village runs with its
//! checks on, and `--accounting` picks that variant with its own output file.

use econlab_bench::{choose, growth_village_with_accounting};
use econlab_mechanisms::accounting::balance_sheet;
use econlab_mechanisms::catalogue;
use econlab_model::Model;

#[test]
fn growth_village_with_accounting_runs_60_days_and_its_money_nets_to_zero() {
    let mut model = Model::start(growth_village_with_accounting(200), &catalogue())
        .unwrap_or_else(|error| panic!("must start: {error}"));
    for day in 1..=60 {
        let tick = model
            .step()
            .unwrap_or_else(|error| panic!("day {day}: {error}"));
        assert_eq!(tick, day);
        model.take_events();
    }
    let sheet = balance_sheet(&model).unwrap();
    let money = sheet.rows.iter().find(|row| row.name == "money").unwrap();
    assert!(!money.exempt);
    assert_eq!(money.total, 0);
    assert_eq!(sheet.economy(), 0);
}

#[test]
fn the_accounting_flag_picks_the_variant_and_a_distinct_output_file() {
    let args = |flags: &[&str]| -> Vec<String> { flags.iter().map(|s| s.to_string()).collect() };

    let (plan, path) = choose(&args(&["--scale", "--accounting"]));
    assert_eq!(plan.tiers(), [("Scale target", 300_000, 360)]);
    assert!(plan.accounting());
    assert_eq!(path, "target/benchmarks/scale-accounting.md");

    let (plan, path) = choose(&args(&["--quick", "--accounting"]));
    assert_eq!(plan.tiers(), [("Development", 100, 30)]);
    assert!(plan.accounting());
    assert_eq!(path, "target/benchmarks/quick-accounting.md");

    // Without the flag nothing changes.
    for (flags, expected) in [
        (&["--scale"][..], "target/benchmarks/scale.md"),
        (&["--quick"][..], "target/benchmarks/quick.md"),
        (&[][..], "docs/benchmarks/phase-2.md"),
    ] {
        let (plan, path) = choose(&args(flags));
        assert!(!plan.accounting());
        assert_eq!(path, expected);
    }
}
