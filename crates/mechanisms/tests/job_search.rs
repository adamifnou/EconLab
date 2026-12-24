//! The module `job_search`: unemployed workers sample vacancies and take the best acceptable wage.

use econlab_kernel::Value;
use econlab_mechanisms::catalogue;
use econlab_model::Model;

mod common;
use common::population::id;
use common::search::world;
use common::{number, uses};

/// Reservation wage 100. Firm 1 pays 90 (below it), firm 2 pays 150, firm 3 pays 200 but has no
/// vacancy, firm 4 pays 120 with two vacancies.
const FIRMS: [(i64, i64); 4] = [(90, 1), (150, 1), (200, 0), (120, 2)];

#[test]
fn an_unemployed_worker_takes_the_highest_wage_it_accepts_among_firms_with_vacancies() {
    for seed in 0..8 {
        let mut manifest = world(100, &FIRMS, 10, true);
        manifest.seed = seed;
        let mut model = Model::start(manifest, &catalogue()).unwrap();
        model.step().unwrap();
        let world = model.world();
        assert_eq!(
            world.property(id(0), "employer"),
            Ok(Value::Reference(id(2))),
            "seed {seed}"
        );
        let vacancies: Vec<i64> = (1..=4)
            .map(|firm| number(world, id(firm), "vacancies"))
            .collect();
        assert_eq!(vacancies, [1, 0, 0, 2], "seed {seed}");
    }
}

/// One round on tick 1 for these firms (wage, vacancies) and `workers` jobless workers at 100,
/// drawing `sample` firms: each worker's employer and each firm's vacancies afterwards.
fn round(workers: u32, firms: &[(i64, i64)], sample: i64, seed: u64) -> (Vec<Value>, Vec<i64>) {
    let mut manifest = world(100, firms, sample, true);
    manifest.initial[0].count = workers;
    manifest.seed = seed;
    let mut model = Model::start(manifest, &catalogue()).unwrap();
    model.step().unwrap();
    let world = model.world();
    let employers = (0..u64::from(workers))
        .map(|worker| world.property(id(worker), "employer").unwrap())
        .collect();
    let vacancies = (0..firms.len() as u64)
        .map(|firm| number(world, id(u64::from(workers) + firm), "vacancies"))
        .collect();
    (employers, vacancies)
}

#[test]
fn a_worker_with_no_acceptable_wage_stays_unemployed_and_no_vacancy_is_taken() {
    let (employers, vacancies) = round(1, &[(90, 2), (99, 1), (500, 0)], 10, 0);
    assert_eq!(employers, [Value::Null]);
    assert_eq!(vacancies, [2, 1, 0]);
}

#[test]
fn with_fewer_firms_having_vacancies_than_the_sample_it_picks_the_best_of_them() {
    // Firms 1 and 2 pay more but have no vacancy; only firms 3 and 4 are open, sample 3.
    for seed in 0..8 {
        let (employers, vacancies) = round(1, &[(150, 0), (200, 0), (120, 1), (130, 1)], 3, seed);
        assert_eq!(employers, [Value::Reference(id(4))], "seed {seed}");
        assert_eq!(vacancies, [0, 0, 1, 0], "seed {seed}");
    }
}

#[test]
fn a_firm_whose_last_vacancy_was_taken_is_not_drawn_by_a_later_worker() {
    // Two workers, two firms with one vacancy each, one firm drawn per worker: the second worker
    // must draw the firm that is still open, whichever the first one took.
    for seed in 0..30 {
        let (employers, vacancies) = round(2, &[(150, 1), (120, 1)], 1, seed);
        assert!(employers.iter().all(|e| *e != Value::Null), "seed {seed}");
        assert_eq!(vacancies, [0, 0], "seed {seed}");
    }
}

#[test]
fn an_employed_worker_does_not_search() {
    // Worker 0 wants 1,000 and finds nothing; worker 3, created after the firms, is employed at
    // firm 1 (wage 90, below its reservation wage of 100) and must not move to firm 2 (150).
    let mut manifest = world(1_000, &[(90, 0), (150, 1)], 10, true);
    let mut employed = manifest.initial[0].clone();
    employed.values = vec![
        ("reservation_wage".to_string(), Value::Integer(100).into()),
        ("employer".to_string(), Value::Reference(id(1)).into()),
    ];
    manifest.initial.push(employed);
    let mut model = Model::start(manifest, &catalogue()).unwrap();
    model.step().unwrap();
    let world = model.world();
    assert_eq!(
        world.property(id(3), "employer"),
        Ok(Value::Reference(id(1)))
    );
    assert_eq!(world.property(id(0), "employer"), Ok(Value::Null));
    assert_eq!(number(world, id(2), "vacancies"), 1);
}

/// A test module that, on the first tick of each month, makes every worker jobless and leaves
/// the firm (id 4) `month % 4` vacancies.
fn monthly_reset() -> econlab_model::Module {
    common::module("reset", vec![], vec![], vec![], |setup| {
        setup.add_process(common::daily("reset", "demographics", |tick| {
            let number = tick.number();
            if (number - 1) % 21 != 0 {
                return Ok(());
            }
            let mut tx = tick.begin("reset", None, &[], &[])?;
            for worker in 0..4 {
                tx.set_property(id(worker), "employer", Value::Null)?;
            }
            let open = i64::try_from((number - 1) / 21 % 4)?;
            tx.set_property(id(4), "vacancies", Value::Integer(open))?;
            common::finish(tx)?;
            Ok(())
        }));
        Ok(())
    })
}

/// For each of `months` months, which of the four workers (ids 0 to 3) got a job.
fn hired(seed: u64, months: usize) -> Vec<[bool; 4]> {
    let mut manifest = world(100, &[(150, 0)], 1, true);
    manifest.initial[0].count = 4;
    manifest.modules.push(uses("reset"));
    manifest.seed = seed;
    let mut modules = catalogue();
    modules.push(monthly_reset());
    let mut model = Model::start(manifest, &modules).unwrap();
    (0..months)
        .map(|_| {
            model.step().unwrap();
            let mut got = [false; 4];
            for (worker, got) in got.iter_mut().enumerate() {
                let employer = model.world().property(id(worker as u64), "employer");
                *got = employer == Ok(Value::Reference(id(4)));
            }
            for _ in 1..21 {
                model.step().unwrap();
            }
            got
        })
        .collect()
}

#[test]
fn every_workers_mean_position_in_a_new_keyed_random_order_each_period_is_2_5() {
    // Month m the firm has m % 4 vacancies, so a worker is unhired exactly when its position in
    // the order is above m % 4. Its position is estimated as 4 if unhired and 0 if hired; as
    // m % 4 is 0, 1, 2, 3 equally often the expected value is 1 + 3/4 + 1/2 + 1/4 = 2.5.
    const MONTHS: usize = 400;
    let months = hired(7, MONTHS);
    assert_eq!(months, hired(7, MONTHS), "same seed, same orders");
    for (month, got) in months.iter().enumerate() {
        assert_eq!(
            got.iter().filter(|g| **g).count(),
            month % 4,
            "month {month}"
        );
    }
    // Each month contributes 4 with probability (4 - s) / 4: variance 16 p (1 - p), that is
    // 0, 3, 4, 3 for s = 0..3, 2.5 on average. The mean of 400 months has variance 2.5 / 400, a
    // standard deviation of about 0.079; the interval is six of them, 2.5 plus or minus 0.48.
    for worker in 0..4 {
        let total: i64 = months
            .iter()
            .map(|got| if got[worker] { 0 } else { 4 })
            .sum();
        let mean = total as f64 / MONTHS as f64;
        assert!(
            (2.02..=2.98).contains(&mean),
            "worker {worker}: mean position {mean}"
        );
    }
}
