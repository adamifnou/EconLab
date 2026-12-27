//! `adaptive_expectations` with `add_phase`: the daily add of the observation runs in a later
//! phase, so a value another module writes during the tick is counted that tick.

use econlab_kernel::Value;
use econlab_mechanisms::catalogue;
use econlab_model::{Manifest, Model, Setup};

mod common;
use common::expectations::{monthly, whole_of};
use common::{Installed, daily, finish, module, set_parameter, uses};

// In `allocation`, after information and before `settlement`: the household observes the tick's
// own number (1, 2, 3, ...), as Lengnick's `requested` is written in the market.
fn install_observe_tick_number(setup: &mut Setup<'_>) -> Installed {
    setup.add_process(daily("observe", "allocation", |tick| {
        let id = tick.entity_ids().next().unwrap();
        let seen = tick.number() as i64;
        let mut tx = tick.begin("observe", None, &[], &[])?;
        tx.set_property(id, "observed", Value::Integer(seen))?;
        finish(tx)
    }));
    Ok(())
}

fn village(at: Option<&str>, add_phase: Option<&str>) -> (Manifest, Vec<econlab_model::Module>) {
    // Expectation starts at 0 and speed is 100, so each update sets expected = 100 x the sum.
    let mut manifest = monthly(2, 0, 100, at);
    manifest.modules.push(uses("observe"));
    if let Some(phase) = add_phase {
        set_parameter(
            &mut manifest,
            "adaptive_expectations",
            "add_phase",
            Value::String(phase.to_string()),
        );
    }
    let mut modules = catalogue();
    modules.push(module(
        "observe",
        vec![],
        vec![],
        vec![],
        install_observe_tick_number,
    ));
    (manifest, modules)
}

fn expected_at(manifest: Manifest, modules: &[econlab_model::Module], ticks: u64) -> Vec<i64> {
    let mut model = Model::start(manifest, modules).expect("starts");
    let id = model.world().entity_ids().next().unwrap();
    (1..=ticks)
        .map(|tick| {
            assert_eq!(model.step(), Ok(tick));
            whole_of(&model, id, "expected")
        })
        .collect()
}

#[test]
fn at_start_with_a_later_add_phase_a_months_update_counts_ticks_1_to_21_including_the_last_mid_tick_value()
 {
    let (manifest, modules) = village(Some("start"), Some("settlement"));
    let expected = expected_at(manifest, &modules, 43);
    // Tick 1 has no finished month. Tick 22's update (information) runs before tick 22's add
    // (settlement), after tick 21's add, which saw tick 21's value 21. Month 1 = 1 + 2 + ... + 21
    // = 231, so 23,100 hundredths. Leaving tick 21 out would give 210 x 100 = 21,000, and
    // counting tick 22 would give 253 x 100 = 25,300.
    assert!(expected[..21].iter().all(|e| *e == 0), "{expected:?}");
    assert_eq!(expected[21], 23_100, "tick 22");
    assert_eq!(expected[41], 23_100, "tick 42 still holds it");
    // Tick 43 updates from ticks 22 to 42: (22 + 42) x 21 / 2 = 672, so 67,200.
    assert_eq!(expected[42], 67_200, "tick 43");
}

#[test]
fn at_end_with_a_later_add_phase_the_update_follows_the_add_so_the_last_tick_counts() {
    // Rule: with `add_phase`, an update at the period's end runs in `add_phase` right after that
    // tick's add (otherwise it would run in information, before tick 21's value is added, and
    // the last day would fall into the next month, the very lag `add_phase` removes).
    let (manifest, modules) = village(None, Some("settlement"));
    let expected = expected_at(manifest, &modules, 42);
    // Tick 21 counts 1 + ... + 21 = 231: 23,100. Ticks 1 to 20 hold 0.
    assert!(expected[..20].iter().all(|e| *e == 0), "{expected:?}");
    assert_eq!(expected[20], 23_100, "tick 21");
    assert_eq!(expected[40], 23_100, "tick 41");
    // Tick 42 counts 22 + ... + 42 = 672: 67,200 (the sum was reset to 0 on tick 21).
    assert_eq!(expected[41], 67_200, "tick 42");
}

#[test]
fn an_add_phase_that_is_not_one_of_the_manifests_phases_is_refused_at_install() {
    let (manifest, modules) = village(Some("start"), Some("no_such_phase"));
    let refused = Model::start(manifest, &modules).err().expect("refused");
    assert!(refused.to_string().contains("no_such_phase"), "{refused}");
}

#[test]
fn an_unknown_add_phase_is_refused_even_without_a_sum() {
    // With no `sum` there is no add process, but the phase name is still checked, for either `at`.
    for at in [Some("start"), None] {
        let (mut manifest, modules) = village(at, Some("no_such_phase"));
        manifest
            .modules
            .iter_mut()
            .find(|m| m.id == "adaptive_expectations")
            .unwrap()
            .parameters
            .retain(|(name, _)| name != "sum");
        let refused = Model::start(manifest, &modules).err();
        let Some(refused) = refused else {
            panic!("at {at:?}: an unknown add_phase was accepted without a sum");
        };
        assert!(
            refused.to_string().contains("no_such_phase"),
            "at {at:?}: {refused}"
        );
    }
}
