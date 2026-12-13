//! Sharing the good out when there is not enough.

use std::cell::RefCell;

use econlab_kernel::{Process, Status, TransactionInfo, Value};
use econlab_mechanisms::catalogue;
use econlab_model::{Model, Setup};

mod common;
use common::{
    Installed, bakery, finish, household, module, set_parameter, transfers, uses, village_of,
    village_with,
};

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

/// The catalogue with the recorder in place of administrative_allocation.
fn recording_catalogue() -> Vec<econlab_model::Module> {
    let mut recording = catalogue();
    let allocation = recording
        .iter_mut()
        .find(|module| module.id == "administrative_allocation")
        .unwrap();
    allocation.install = install_recorder;
    recording
}

/// For each `u` from 0 to 9, a seed whose day 1 draws it, found with the recording stand-in.
fn seeds_by_u() -> Vec<u64> {
    let recording = recording_catalogue();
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
    let allocations = events
        .iter()
        .filter(|event| event.info.tick == 1 && event.info.kind == "allocate")
        .count();
    assert!(allocations <= 1, "{allocations} allocate events");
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
fn the_leftover_loaf_of_the_second_round_goes_by_the_draw() {
    // Needs 1 and 5, reserve 5: meals of 1 and 5, then 1 loaf for claims of 5 and 5, so T is 10.
    let seeds = seeds_by_u();
    for (u, seed) in seeds.into_iter().enumerate() {
        let expected = if u < 5 { [1, 6] } else { [2, 5] };
        assert_eq!(shares_with_reserve(&[1, 5], 7, 5, seed), expected, "u {u}");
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

/// How many loaves each household may get, as (lowest, highest), by Scope 2's two rounds with
/// exact i128 arithmetic: claims are `need + reserve` and the urgent part is `need`.
fn allowed(needs: &[i64], reserve: i64, available: i64) -> Vec<(i128, i128)> {
    let round = |numerator: i128, total: i128| {
        let low = numerator / total;
        (low, if numerator % total == 0 { low } else { low + 1 })
    };
    let urgent: i128 = needs.iter().map(|need| *need as i128).sum();
    let wanted = urgent + reserve as i128 * needs.len() as i128;
    let available = available as i128;
    needs
        .iter()
        .map(|need| {
            let need = *need as i128;
            if available >= wanted {
                (need + reserve as i128, need + reserve as i128)
            } else if available >= urgent {
                let (low, high) = round((available - urgent) * reserve as i128, wanted - urgent);
                (need + low, need + high)
            } else {
                round(available * need, urgent)
            }
        })
        .collect()
}

/// Checks one day's shares against `allowed`, the whole good being handed out.
fn check_shares(needs: &[i64], reserve: i64, bread: i64, got: &[i64], context: &str) {
    let urgent: i128 = needs.iter().map(|need| *need as i128).sum();
    let wanted = urgent + reserve as i128 * needs.len() as i128;
    assert_eq!(
        got.iter().map(|share| *share as i128).sum::<i128>(),
        (bread as i128).min(wanted),
        "{context}: {got:?}"
    );
    let bounds = allowed(needs, reserve, bread);
    for ((share, (low, high)), need) in got.iter().zip(bounds).zip(needs) {
        let share = *share as i128;
        assert!(low <= share && share <= high, "{context}: {got:?}");
        assert!(
            share <= *need as i128 + reserve as i128,
            "{context}: {got:?}"
        );
        if (bread as i128) < urgent {
            assert!(share <= *need as i128, "{context}: {got:?}");
        }
    }
}

#[test]
fn in_any_shortage_all_the_good_is_handed_out_each_share_rounded_from_its_exact_one() {
    let max = i64::MAX;
    let half = max / 2;
    let mut cases: Vec<(Vec<i64>, i64, i64)> = vec![
        (vec![half, half], 0, max - 2),
        (vec![half, half], 0, half),
        (vec![half, half], 0, 1),
        (vec![half, half], 0, 0),
        (vec![max - 1, 1], 0, max - 2),
        (vec![max - 1, 1], 0, max - 1),
        (vec![max - 1, 1], 0, half),
        (vec![1, 1], half - 1, max - 3),
        (vec![1, 1], half - 1, max - 1),
    ];
    let sets: [&[i64]; 7] = [
        &[5, 3, 2],
        &[3, 3, 3, 1],
        &[1, 5],
        &[5],
        &[0, 0, 0],
        &[0, 3, 0],
        &[0, 4],
    ];
    for needs in sets {
        for reserve in [0, 1, 4, 10] {
            let wanted: i64 = needs.iter().sum::<i64>() + reserve * needs.len() as i64;
            for bread in 0..=wanted + 1 {
                cases.push((needs.to_vec(), reserve, bread));
            }
        }
    }
    for (needs, reserve, bread) in cases {
        for seed in 0..6 {
            let got = shares_with_reserve(&needs, bread, reserve, seed);
            let context = format!("needs {needs:?}, reserve {reserve}, bread {bread}, seed {seed}");
            check_shares(&needs, reserve, bread, &got, &context);
        }
    }
}

#[test]
fn over_a_year_the_smallest_claim_eats_on_exactly_the_days_the_draw_is_low() {
    let mut manifest = village_with(&[3, 3, 3, 1], 0);
    // The first household's 3 hours make the 3 loaves of each day.
    manifest.initial[0].values[1].1 = Value::Integer(3).into();
    set_parameter(
        &mut manifest,
        "recipe",
        "labour_per_batch",
        Value::Integer(1),
    );
    set_parameter(&mut manifest, "recipe", "good_per_batch", Value::Integer(1));
    set_parameter(&mut manifest, "subsistence", "reserve", Value::Integer(10));

    let recording = recording_catalogue();
    DRAWS.with(|seen| seen.borrow_mut().clear());
    let mut model = Model::start(manifest.clone(), &recording).unwrap();
    for _ in 0..365 {
        model.step().unwrap();
    }
    let draws = DRAWS.with(|seen| seen.borrow().clone());
    assert_eq!(draws.len(), 365);

    let mut model = Model::start(manifest, &catalogue()).unwrap();
    let ids: Vec<_> = model.world().entity_ids().collect();
    for _ in 0..365 {
        model.step().unwrap();
    }
    let events = model.take_events();
    let mut total = 0;
    for (index, draw) in draws.iter().enumerate() {
        let day = index as u64 + 1;
        let handed = transfers(&events, day, "allocate");
        let day_total: i64 = handed.iter().map(|(_, _, _, amount)| amount).sum();
        let last: i64 = handed
            .iter()
            .filter(|(_, to, _, _)| *to == ids[3])
            .map(|(_, _, _, amount)| amount)
            .sum();
        assert_eq!(day_total, 3, "day {day}");
        assert_eq!(last, i64::from(*draw <= 2), "day {day}, u {draw}");
        total += last;
    }
    assert!((75..=145).contains(&total), "{total}");
}

// Deactivates the third entity (a household) and the fifth (the second bakery).
fn install_deactivate(setup: &mut Setup<'_>) -> Installed {
    let ids: Vec<_> = setup.world().entity_ids().collect();
    let mut tx = setup.world().begin(TransactionInfo {
        kind: "setup".to_string(),
        tick: 0,
        source: None,
        related: vec![],
        causes: vec![],
    })?;
    tx.set_status(ids[2], Status::Inactive)?;
    tx.set_status(ids[4], Status::Inactive)?;
    finish(tx)
}

#[test]
fn inactive_households_and_producers_take_no_part_in_either_round_of_a_shortage() {
    // Active households need 1 and 5 with a reserve of 10. The inactive household still
    // carries claims (wanted 14, urgent 4), and the inactive bakery holds 100 loaves.
    for bread in [10, 5] {
        for seed in 0..20 {
            let mut idle = household(4, 0, 0);
            idle.values[2].1 = Value::Integer(14).into();
            idle.values
                .push(("urgent".to_string(), Value::Integer(4).into()));
            let mut manifest = village_of(vec![
                household(1, 0, 0),
                household(5, 0, 0),
                idle,
                bakery(bread),
                bakery(100),
            ]);
            manifest.seed = seed;
            set_parameter(&mut manifest, "subsistence", "reserve", Value::Integer(10));
            manifest.modules.push(uses("deactivate"));
            let mut modules = catalogue();
            modules.push(module(
                "deactivate",
                vec![],
                vec![],
                vec![],
                install_deactivate,
            ));
            let mut model = Model::start(manifest, &modules).unwrap();
            let ids: Vec<_> = model.world().entity_ids().collect();
            model.step().unwrap();
            let events = model.take_events();
            let handed = transfers(&events, 1, "allocate");
            assert!(
                handed
                    .iter()
                    .all(|(from, to, _, _)| *from == ids[3] && ids[..2].contains(to)),
                "bread {bread}, seed {seed}: {handed:?}"
            );
            let got: Vec<i64> = ids[..2]
                .iter()
                .map(|id| {
                    handed
                        .iter()
                        .filter(|(_, to, _, _)| to == id)
                        .map(|(_, _, _, amount)| amount)
                        .sum()
                })
                .collect();
            check_shares(
                &[1, 5],
                10,
                bread,
                &got,
                &format!("bread {bread}, seed {seed}"),
            );
            assert_eq!(model.world().stock(ids[2], "bread"), Ok(0));
            assert_eq!(model.world().stock(ids[4], "bread"), Ok(100));
        }
    }
}
