//! A policy that runs every period can run on the period's first or last tick (`at`).

use econlab_kernel::Value;
use econlab_mechanisms::catalogue;
use econlab_model::{Manifest, Model};

mod common;
use common::{holders, policy, set_parameter, world_of};

/// The ticks from 1 to `last` on which the model records an event of `kind`.
fn ticks_with(manifest: Manifest, kind: &str, last: u64) -> Vec<u64> {
    let mut model = Model::start(manifest, &catalogue()).unwrap();
    model.take_events();
    let mut ticks = vec![];
    for tick in 1..=last {
        assert_eq!(model.step(), Ok(tick));
        ticks.extend(
            model
                .take_events()
                .iter()
                .filter(|e| e.info.kind == kind)
                .map(|e| e.info.tick),
        );
    }
    ticks
}

/// `issued_money` every `month` of 21 ticks, with `at` set to the given text, or left out.
fn issuing_monthly(at: Option<&str>) -> Manifest {
    let mut manifest = world_of(
        vec![holders("household", 2, 0)],
        policy("household", 4, "month"),
    );
    manifest.calendar.periods = vec![econlab_kernel::Period {
        name: "month".to_string(),
        ticks: 21,
    }];
    if let Some(at) = at {
        set_parameter(
            &mut manifest,
            "issued_money",
            "at",
            Value::String(at.to_string()),
        );
    }
    manifest
}

#[test]
fn a_policy_every_month_runs_on_the_first_or_last_tick_of_it_as_at_says() {
    for (at, expected) in [
        (Some("start"), [1, 22, 43]),
        (Some("end"), [21, 42, 63]),
        (None, [21, 42, 63]),
    ] {
        assert_eq!(
            ticks_with(issuing_monthly(at), "issue", 63),
            expected,
            "at {at:?}"
        );
    }
}
