//! The `job_search` variants: first-acceptable acceptance and on-the-job search (ticket 65).

use econlab_kernel::Value;
use econlab_mechanisms::catalogue;
use econlab_model::Model;

mod common;
use common::population::id;
use common::search::world;

/// Worker 0 (omega 60) meets firms 1, 2, 3 paying 50, 70, 90, one vacancy each, in a keyed random
/// order we do not reproduce. Proof by seeds: with `accept = "first"` and sample 3 the worker
/// never takes 50 (below omega), so across 40 seeds both 70 and 90 must occur (a fixed "best"
/// rule would never give 70). The default (best of m) takes 90 for every seed. A "random
/// acceptable firm" rule is excluded by the visit order being one shuffle truncated to the sample:
/// for the same seed, sample 1 visits exactly the first firm of the sample 3 order. So if sample 1
/// hired the worker, sample 3 must pick that same firm; if sample 1 met the 50, sample 3 must pick
/// some firm paying at least omega.
fn employer(accept: Option<&str>, sample: i64, seed: u64) -> Value {
    let mut manifest = world(60, &[(50, 1), (70, 1), (90, 1)], sample, true);
    manifest.seed = seed;
    if let Some(accept) = accept {
        manifest
            .modules
            .iter_mut()
            .find(|used| used.id == "job_search")
            .unwrap()
            .parameters
            .push(("accept".to_string(), Value::String(accept.to_string())));
    }
    let mut model = Model::start(manifest, &catalogue()).unwrap();
    model.step().unwrap();
    model.world().property(id(0), "employer").unwrap()
}

#[test]
fn first_acceptable_takes_the_first_firm_paying_at_least_omega_where_best_of_m_takes_the_highest() {
    let (mut seventy, mut ninety) = (0, 0);
    for seed in 0..40 {
        assert_eq!(
            employer(None, 3, seed),
            Value::Reference(id(3)),
            "seed {seed}: best of m takes 90"
        );
        let first_visit = employer(Some("first"), 1, seed);
        let chosen = employer(Some("first"), 3, seed);
        if first_visit == Value::Null {
            assert_ne!(
                chosen,
                Value::Null,
                "seed {seed}: sample 3 finds an acceptable firm"
            );
        } else {
            assert_eq!(
                chosen, first_visit,
                "seed {seed}: the first firm of the order"
            );
        }
        match chosen {
            Value::Reference(firm) if firm == id(2) => seventy += 1,
            Value::Reference(firm) if firm == id(3) => ninety += 1,
            other => panic!("seed {seed}: first acceptable took {other:?}"),
        }
    }
    assert!(
        seventy > 0 && ninety > 0,
        "70 taken {seventy} times, 90 taken {ninety} times"
    );
}

/// Whether worker 0 (omega 60) has a job after one month, in a world of `firms` with sample
/// `sample` and these extra `job_search` parameters; or the install error.
fn hired(
    firms: &[(i64, i64)],
    sample: i64,
    extra: &[(&str, Value)],
    seed: u64,
) -> Result<bool, econlab_model::ManifestError> {
    let mut manifest = world(60, firms, sample, true);
    manifest.seed = seed;
    manifest
        .modules
        .iter_mut()
        .find(|used| used.id == "job_search")
        .unwrap()
        .parameters
        .extend(
            extra
                .iter()
                .map(|(name, value)| (name.to_string(), value.clone())),
        );
    let mut model = Model::start(manifest, &catalogue())?;
    model.step().unwrap();
    Ok(model.world().property(id(0), "employer").unwrap() != Value::Null)
}

fn text(value: &str) -> Value {
    Value::String(value.to_string())
}

#[test]
fn a_first_acceptable_visit_to_a_firm_with_no_vacancy_is_wasted_but_best_of_m_always_finds_it() {
    // Sample 1, firms (100, no vacancy) and (100, one vacancy): first acceptable is hired only
    // when it happens to visit the open firm; best of 1 draws among firms with vacancies.
    let firms = [(100, 0), (100, 1)];
    let (mut jobless, mut employed) = (0, 0);
    for seed in 0..40 {
        assert_eq!(hired(&firms, 1, &[], seed).unwrap(), true, "seed {seed}");
        match hired(&firms, 1, &[("accept", text("first"))], seed).unwrap() {
            true => employed += 1,
            false => jobless += 1,
        }
    }
    assert!(
        jobless > 0 && employed > 0,
        "jobless {jobless}, hired {employed}"
    );
}

#[test]
fn replacement_draws_the_visits_with_replacement_and_needs_accept_first() {
    // Sample 2, firms paying 50 and 90: two distinct visits always meet the 90; two draws with
    // replacement miss it when both are the 50, one seed in four.
    let firms = [(50, 1), (90, 1)];
    let first = ("accept", text("first"));
    let (mut jobless, mut employed) = (0, 0);
    for seed in 0..40 {
        assert_eq!(
            hired(&firms, 2, &[first.clone()], seed).unwrap(),
            true,
            "seed {seed}: without replacement"
        );
        let with = [first.clone(), ("replacement", Value::Boolean(true))];
        match hired(&firms, 2, &with, seed).unwrap() {
            true => employed += 1,
            false => jobless += 1,
        }
    }
    assert!(
        jobless > 0 && employed > 0,
        "with replacement: jobless {jobless}, hired {employed}"
    );
    let alone = hired(&firms, 2, &[("replacement", Value::Boolean(true))], 0);
    assert!(
        alone.is_err(),
        "replacement without accept = first: {alone:?}"
    );
}

/// Worker 3, created after the firms and employed at firm 1 (the old firm: paying `earns`, no vacancy) with reservation wage
/// `omega`, and firm 2 (the new firm: paying `offer`, one vacancy), searching on the job with
/// chance `ppm`. Returns whether it moved to firm 2 and firm 2's vacancies afterwards. A visit to
/// the old firm never moves it (no vacancy), so a move is the only thing the draw can change.
fn on_the_job(omega: i64, earns: i64, offer: i64, ppm: i64, seed: u64) -> (bool, i64) {
    // Worker 0 is jobless and wants more than any firm pays, so it never takes the vacancy.
    let mut manifest = world(1_000_000, &[(earns, 0), (offer, 1)], 1, true);
    let mut employed = manifest.initial[0].clone();
    employed.values = vec![
        ("reservation_wage".to_string(), Value::Integer(omega).into()),
        ("employer".to_string(), Value::Reference(id(1)).into()),
    ];
    manifest.initial.push(employed);
    manifest.seed = seed;
    manifest
        .modules
        .iter_mut()
        .find(|used| used.id == "job_search")
        .unwrap()
        .parameters
        .push(("on_the_job_ppm".to_string(), Value::Integer(ppm)));
    let mut model = Model::start(manifest, &catalogue()).unwrap();
    model.step().unwrap();
    let world = model.world();
    let moved = world.property(id(3), "employer").unwrap() == Value::Reference(id(2));
    (moved, common::number(world, id(2), "vacancies"))
}

/// Seeds out of 40 on which the move happened; every move must take the vacancy.
fn moves(omega: i64, earns: i64, offer: i64, ppm: i64) -> usize {
    (0..40)
        .filter(|seed| {
            let (moved, vacancies) = on_the_job(omega, earns, offer, ppm, *seed);
            assert_eq!(vacancies, i64::from(!moved), "seed {seed}");
            moved
        })
        .count()
}

#[test]
fn a_satisfied_worker_moves_only_for_a_higher_wage_and_an_unsatisfied_one_for_at_least_omega() {
    assert_eq!(moves(50, 60, 60, 1_000_000), 0, "satisfied refuses 60");
    assert!(moves(50, 60, 61, 1_000_000) > 0, "satisfied accepts 61");
    assert_eq!(moves(80, 70, 75, 0), 0, "unsatisfied refuses 75");
    assert!(
        moves(80, 70, 80, 0) > 0,
        "unsatisfied accepts 80, with no draw"
    );
}

/// A test module that, on the first tick of each month, puts worker 3 back at firm 1 and gives
/// firm 2 its one vacancy, so that each month's move (if any) can be counted.
fn monthly_restore() -> econlab_model::Module {
    common::module("restore", vec![], vec![], vec![], |setup| {
        setup.add_process(common::daily("restore", "demographics", |tick| {
            if (tick.number() - 1) % 21 != 0 {
                return Ok(());
            }
            let mut tx = tick.begin("restore", None, &[], &[])?;
            tx.set_property(id(3), "employer", Value::Reference(id(1)))?;
            tx.set_property(id(2), "vacancies", Value::Integer(1))?;
            common::finish(tx)?;
            Ok(())
        }));
        Ok(())
    })
}

/// In how many of `months` months the employed worker 3 (reservation wage `omega`, earning
/// `earns` at firm 1, which has no vacancy) moved to firm 2 (paying `offer`, one vacancy restored
/// each month), with on-the-job chance `ppm`. Firm 2 always pays enough, so every search that
/// visits it moves; a search visits firm 1 or firm 2 with equal chance, so a move happens in
/// half of the searches.
fn months_moved(omega: i64, earns: i64, offer: i64, ppm: i64, months: usize) -> usize {
    let mut manifest = world(1_000_000, &[(earns, 0), (offer, 1)], 1, true);
    let mut employed = manifest.initial[0].clone();
    employed.values = vec![
        ("reservation_wage".to_string(), Value::Integer(omega).into()),
        ("employer".to_string(), Value::Reference(id(1)).into()),
    ];
    manifest.initial.push(employed);
    manifest.modules.push(common::uses("restore"));
    manifest.seed = 11;
    let job_search = manifest
        .modules
        .iter_mut()
        .find(|used| used.id == "job_search")
        .unwrap();
    job_search
        .parameters
        .push(("on_the_job_ppm".to_string(), Value::Integer(ppm)));
    let mut modules = catalogue();
    modules.push(monthly_restore());
    let mut model = Model::start(manifest, &modules).unwrap();
    let mut moved = 0;
    for _ in 0..months {
        model.step().unwrap();
        let employer = model.world().property(id(3), "employer").unwrap();
        moved += usize::from(employer == Value::Reference(id(2)));
        for _ in 1..21 {
            model.step().unwrap();
        }
    }
    moved
}

#[test]
fn a_satisfied_worker_searches_in_a_share_pi_of_periods_and_an_unsatisfied_one_in_every_period() {
    // Satisfied (earns 60, omega 50, offer 61), pi = 100,000: a move needs a search (0.1) that
    // draws firm 2 (0.5), so 2,000 months give Binomial(2000, 0.05): mean 100, standard deviation
    // 9.75. The 99.9% interval is 3.29 of them: 68 to 132.
    let satisfied = months_moved(50, 60, 61, 100_000, 2_000);
    assert!(
        (68..=132).contains(&satisfied),
        "satisfied moved in {satisfied} of 2000 months"
    );
    // Unsatisfied (earns 70, omega 80, offer 80), pi = 0: it searches every month, so a move is
    // just the draw of firm 2: Binomial(1000, 0.5), mean 500, standard deviation 15.8, and the
    // 99.9% interval is 448 to 552.
    let unsatisfied = months_moved(80, 70, 80, 0, 1_000);
    assert!(
        (448..=552).contains(&unsatisfied),
        "unsatisfied moved in {unsatisfied} of 1000 months"
    );
}
