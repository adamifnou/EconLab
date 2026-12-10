//! Sharing the good out when there is not enough.

use std::cell::RefCell;

use econlab_kernel::Process;
use econlab_mechanisms::catalogue;
use econlab_model::{Model, Setup};

mod common;
use common::village_with;

thread_local! {
    /// The `rounding` draw `u` of each day run, in order.
    static DRAWS: RefCell<Vec<i64>> = const { RefCell::new(vec![]) };
}

/// Stands in for administrative_allocation: shares nothing, only records the day's `u`.
fn install_recorder(setup: &mut Setup<'_>) -> Result<(), Box<dyn std::error::Error>> {
    setup.add_process(Process {
        name: "goods".to_string(),
        phase: "allocation".to_string(),
        every: "day".to_string(),
        offset: 0,
        run: Box::new(|tick| {
            let u = tick.random("rounding").between(0, 9)?;
            DRAWS.with(|seen| seen.borrow_mut().push(u));
            Ok(())
        }),
    });
    Ok(())
}

/// For each `u` from 0 to 9, a seed whose day 1 draws it, found with the recording stand-in.
fn seeds_by_u() -> Vec<u64> {
    let mut recording = catalogue();
    let allocation = recording
        .iter_mut()
        .find(|module| module.id == "administrative_allocation")
        .unwrap();
    allocation.install = install_recorder;
    let mut found: Vec<Option<u64>> = vec![None; 10];
    for seed in 0..2000 {
        DRAWS.with(|seen| seen.borrow_mut().clear());
        let manifest = econlab_model::Manifest {
            seed,
            ..village_with(&[1], 0)
        };
        Model::start(manifest, &recording).unwrap().step().unwrap();
        let u = DRAWS.with(|seen| seen.borrow()[0]);
        found[u as usize].get_or_insert(seed);
    }
    found
        .into_iter()
        .map(|seed| seed.expect("every u from 0 to 9 is drawn by some seed"))
        .collect()
}

#[test]
fn every_rounding_draw_gives_the_shares_of_the_ticket_tables() {
    let seeds = seeds_by_u();
    let seven: [[i64; 3]; 10] = [
        [3, 2, 2],
        [3, 2, 2],
        [3, 2, 2],
        [3, 2, 2],
        [3, 3, 1],
        [4, 2, 1],
        [4, 2, 1],
        [4, 2, 1],
        [4, 2, 1],
        [4, 2, 1],
    ];
    let three: [[i64; 4]; 10] = [
        [0, 1, 1, 1],
        [1, 0, 1, 1],
        [1, 1, 0, 1],
        [1, 1, 1, 0],
        [1, 1, 1, 0],
        [1, 1, 1, 0],
        [1, 1, 1, 0],
        [1, 1, 1, 0],
        [1, 1, 1, 0],
        [1, 1, 1, 0],
    ];
    for u in 0..10 {
        assert_eq!(shares(&[5, 3, 2], 7, seeds[u]), seven[u], "7 loaves, u {u}");
        assert_eq!(
            shares(&[3, 3, 3, 1], 3, seeds[u]),
            three[u],
            "3 loaves, u {u}"
        );
    }
}

/// What each household (one per entry of `needs`) is handed by the bakery on day 1.
fn shares(needs: &[i64], bread: i64, seed: u64) -> Vec<i64> {
    shares_with_reserve(needs, bread, 0, seed)
}

/// The same, when each household also wants a reserve of this many loaves.
fn shares_with_reserve(needs: &[i64], bread: i64, reserve: i64, seed: u64) -> Vec<i64> {
    let mut manifest = econlab_model::Manifest {
        seed,
        ..village_with(needs, bread)
    };
    common::set_parameter(
        &mut manifest,
        "subsistence",
        "reserve",
        econlab_kernel::Value::Integer(reserve),
    );
    let mut model = Model::start(manifest, &catalogue()).unwrap();
    let ids: Vec<_> = model.world().entity_ids().collect();
    model.step().unwrap();
    let events = model.take_events();
    let handed = common::transfers(&events, 1, "allocate");
    ids[..needs.len()]
        .iter()
        .map(|household| {
            handed
                .iter()
                .filter(|(_, to, _, _)| to == household)
                .map(|(_, _, _, amount)| amount)
                .sum()
        })
        .collect()
}

#[test]
fn meals_are_shared_before_savings_in_each_case_of_the_two_rounds() {
    let shared = |bread, seed| shares_with_reserve(&[1, 5], bread, 10, seed);
    // Wanted 11 and 15, urgent 1 and 5: no draw changes these.
    assert_eq!(shared(6, 1), [1, 5]);
    assert_eq!(shared(10, 1), [3, 7]);
    assert_eq!(shared(26, 1), [11, 15]);
    // Each case below has two outcomes, depending on the day's draw.
    let cases: [(i64, [i64; 2], [i64; 2]); 3] = [
        (5, [0, 5], [1, 4]),
        (7, [2, 5], [1, 6]),
        (25, [10, 15], [11, 14]),
    ];
    for (bread, first, second) in cases {
        let (mut saw_first, mut saw_second) = (false, false);
        for seed in 0..40 {
            let got = shared(bread, seed);
            assert!(
                got == first || got == second,
                "{bread} loaves, seed {seed}: {got:?}"
            );
            saw_first |= got == first;
            saw_second |= got == second;
        }
        assert!(
            saw_first && saw_second,
            "{bread} loaves: both outcomes should occur"
        );
    }
}

#[test]
fn shares_are_exact_when_wanted_times_available_exceeds_i64() {
    let huge = 4_000_000_000_000_000_000;
    assert_eq!(
        shares(&[huge, huge], huge, 1),
        [2_000_000_000_000_000_000; 2]
    );
}
