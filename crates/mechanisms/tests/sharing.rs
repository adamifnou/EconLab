//! Sharing the good out when there is not enough.

use std::cell::RefCell;

use econlab_kernel::{Change, Process};
use econlab_mechanisms::catalogue;
use econlab_model::{Model, Setup};

mod common;
use common::{one_loaf_a_day, village_with};

#[test]
fn seven_loaves_for_households_wanting_five_three_and_two_are_shared_four_two_and_one() {
    let mut model = Model::start(village_with(&[5, 3, 2], 7), &catalogue()).unwrap();
    let ids: Vec<_> = model.world().entity_ids().collect();
    let bakery = ids[3];
    model.step().unwrap();

    let events = model.take_events();
    let allocations: Vec<_> = events
        .iter()
        .filter(|event| event.info.kind == "allocate")
        .collect();
    assert_eq!(allocations.len(), 1);
    let received: Vec<i64> = ids[..3]
        .iter()
        .map(|household| {
            allocations[0]
                .changes
                .iter()
                .filter_map(|change| match change {
                    Change::Transferred {
                        from,
                        to,
                        resource,
                        amount,
                    } if to == household && *from == bakery && resource == "bread" => Some(*amount),
                    _ => None,
                })
                .sum()
        })
        .collect();
    assert_eq!(received, [4, 2, 1]);
}

thread_local! {
    /// Each day's `ties` draws of the households, in identifier order.
    static DRAWS: RefCell<Vec<Vec<u64>>> = const { RefCell::new(vec![]) };
}

/// Stands in for administrative_allocation: shares nothing, only records the tie draws.
fn install_recorder(setup: &mut Setup<'_>) -> Result<(), Box<dyn std::error::Error>> {
    setup.add_process(Process {
        name: "goods".to_string(),
        phase: "allocation".to_string(),
        every: "day".to_string(),
        offset: 0,
        run: Box::new(|tick| {
            let random = tick.random("ties");
            let draws = tick
                .entity_ids()
                .filter(|id| tick.property(*id, "need").is_ok())
                .map(|id| random.for_entity(id).next_u64())
                .collect();
            DRAWS.with(|seen| seen.borrow_mut().push(draws));
            Ok(())
        }),
    });
    Ok(())
}

#[test]
fn tied_households_share_the_leftover_loaf_by_the_highest_ties_draw_so_winners_vary() {
    const DAYS: usize = 20;
    // The expected winners come from a model whose allocation only records the draws.
    let mut recording = catalogue();
    let allocation = recording
        .iter_mut()
        .find(|module| module.id == "administrative_allocation")
        .unwrap();
    allocation.install = install_recorder;
    DRAWS.with(|seen| seen.borrow_mut().clear());
    let mut model = Model::start(one_loaf_a_day(), &recording).unwrap();
    for _ in 0..DAYS {
        model.step().unwrap();
    }
    let expected: Vec<usize> = DRAWS.with(|seen| {
        seen.borrow()
            .iter()
            .map(|draws| (0..draws.len()).max_by_key(|i| draws[*i]).unwrap())
            .collect()
    });
    assert_eq!(expected.len(), DAYS);
    assert!(expected.iter().any(|winner| *winner != expected[0]));

    let mut model = Model::start(one_loaf_a_day(), &catalogue()).unwrap();
    let ids: Vec<_> = model.world().entity_ids().collect();
    for _ in 0..DAYS {
        model.step().unwrap();
    }
    let winners: Vec<usize> = model
        .take_events()
        .iter()
        .filter(|event| event.info.kind == "allocate")
        .map(|event| {
            let [Change::Transferred { to, amount: 1, .. }] = event.changes.as_slice() else {
                panic!("expected one loaf to one household: {:?}", event.changes);
            };
            ids.iter().position(|id| id == to).unwrap()
        })
        .collect();
    assert_eq!(winners, expected);
}

/// What each household (one per entry of `needs`) is handed by the bakery on day 1.
fn shares(needs: &[i64], bread: i64, seed: u64) -> Vec<i64> {
    let manifest = econlab_model::Manifest {
        seed,
        ..village_with(needs, bread)
    };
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
fn six_loaves_for_households_wanting_five_three_and_two_are_shared_three_two_and_one() {
    // Exact shares 3, 1.8 and 1.2: the one leftover goes to the largest remainder.
    assert_eq!(shares(&[5, 3, 2], 6, 1), [3, 2, 1]);
}

#[test]
fn several_leftovers_go_to_the_largest_remainders_whatever_the_seed() {
    // 5 loaves for 2, 3, 4 and 5: exact shares 5/7, 15/14, 10/7 and 25/14 (remainders 10, 1, 6
    // and 11 fourteenths), so the two leftovers go to the first and last households, which
    // are neither the first two nor the two wanting most.
    let needs = [2, 3, 4, 5];
    for seed in 0..30 {
        let got = shares(&needs, 5, seed);
        assert_eq!(got, [1, 1, 1, 2], "seed {seed}");
        assert_eq!(got.iter().sum::<i64>(), 5);
        assert!(
            got.iter()
                .zip(needs)
                .all(|(share, wanted)| *share <= wanted)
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
