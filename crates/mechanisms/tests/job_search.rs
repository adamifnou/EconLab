//! The module `job_search`: unemployed workers sample vacancies and take the best acceptable wage.

use econlab_kernel::Value;
use econlab_mechanisms::catalogue;
use econlab_model::{Manifest, Model};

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

/// Three firms with no vacancy and 35 jobless workers (ids 0 to 34, firms 35 to 37) with `staff`
/// 10, so that only the staffing at the start of the run can give anyone a job.
fn staffed(seed: u64) -> Manifest {
    let mut manifest = world(100, &[(150, 0); 3], 1, true);
    manifest.initial[0].count = 35;
    manifest.seed = seed;
    manifest
        .modules
        .iter_mut()
        .find(|used| used.id == "job_search")
        .unwrap()
        .parameters
        .push(("staff".to_string(), Value::Integer(10)));
    manifest
}

/// Each firm's workers (by id number), and the jobless ones.
fn staff_of(model: &Model) -> (Vec<Vec<u64>>, Vec<u64>) {
    let world = model.world();
    let mut firms = vec![vec![]; 3];
    let mut jobless = vec![];
    for worker in 0..35 {
        match world.property(id(worker), "employer").unwrap() {
            Value::Reference(firm) => {
                let firm = (0..3).find(|f| id(35 + f) == firm).unwrap();
                firms[firm as usize].push(worker);
            }
            _ => jobless.push(worker),
        }
    }
    (firms, jobless)
}

#[test]
fn staff_gives_each_firm_that_many_random_jobless_workers_on_the_first_tick_only() {
    let mut firsts = vec![];
    for seed in 0..8 {
        let mut model = Model::start(staffed(seed), &catalogue()).unwrap();
        model.step().unwrap();
        let (firms, jobless) = staff_of(&model);
        assert_eq!(
            firms.iter().map(Vec::len).collect::<Vec<_>>(),
            [10, 10, 10],
            "seed {seed}"
        );
        assert_eq!(jobless.len(), 5, "seed {seed}");
        let first = staff_of(&model);
        for _ in 0..30 {
            model.step().unwrap();
        }
        assert_eq!(
            staff_of(&model),
            first,
            "seed {seed}: later ticks change nothing"
        );
        let mut again = Model::start(staffed(seed), &catalogue()).unwrap();
        again.step().unwrap();
        assert_eq!(
            staff_of(&again),
            first,
            "seed {seed}: same seed, same staffing"
        );
        firsts.push(firms[0].clone());
    }
    assert!(
        firsts.iter().any(|f| *f != firsts[0]),
        "the same workers for every seed"
    );
}

#[test]
fn staff_runs_before_inventory_pricing_sets_each_firms_target_so_the_first_target_is_the_staff() {
    // Three firms with stock inside the band (so nothing hires or fires), their target 0 and no
    // workers; inventory_pricing is listed before job_search, as it must be.
    let firm = || common::pricing::Firm {
        inventory: 50,
        price: 100,
    };
    let firms = [firm(), firm(), firm()];
    let mut manifest = common::pricing::world(&firms);
    let kind = manifest
        .entity_types
        .iter_mut()
        .find(|t| t.name == "worker")
        .unwrap();
    let mut property = kind.properties[0].clone();
    property.name = "reservation_wage".to_string();
    kind.properties.push(property);
    let kind = manifest
        .entity_types
        .iter_mut()
        .find(|t| t.name == "firm")
        .unwrap();
    let mut property = kind.properties[0].clone();
    property.name = "target".to_string();
    kind.properties.push(property);
    for group in &mut manifest.initial {
        group
            .values
            .push(("target".to_string(), Value::Integer(0).into()));
    }
    manifest.initial.push(econlab_model::EntityGroup {
        entity_type: "worker".to_string(),
        count: 35,
        values: vec![("reservation_wage".to_string(), Value::Integer(100).into())],
        stocks: vec![],
    });
    let pricing = manifest
        .modules
        .iter_mut()
        .find(|used| used.id == "inventory_pricing")
        .unwrap();
    pricing
        .parameters
        .push(("target".to_string(), Value::String("target".to_string())));
    let mut search = uses("job_search");
    search.parameters = [
        ("worker", "worker"),
        ("firm", "firm"),
        ("every", "month"),
        ("at", "start"),
    ]
    .map(|(name, value)| (name.to_string(), Value::String(value.to_string())))
    .to_vec();
    search
        .parameters
        .push(("sample".to_string(), Value::Integer(1)));
    search
        .parameters
        .push(("staff".to_string(), Value::Integer(10)));
    manifest.modules.push(search);
    let mut model = Model::start(manifest, &catalogue()).unwrap();
    model.step().unwrap();
    let targets: Vec<i64> = (0..3)
        .map(|firm| number(model.world(), id(firm), "target"))
        .collect();
    assert_eq!(targets, [10, 10, 10]);
}

/// Firm 0 (wage 60, stock 24 against demand 100, so below the band, no vacancy) and jobless worker
/// 1 (reservation wage 50), with the modules in Decision 2's order: `vacancy_wage`, then
/// `inventory_pricing`, `job_search`, `employment`, `reservation_wage`.
fn a_month() -> Manifest {
    let mut manifest = common::employment::employment_manifest(
        60,
        10_000,
        &[common::employment::Worker {
            hours: 8,
            employer: None,
        }],
    );
    for (kind, names) in [
        ("firm", vec!["price", "demand", "full_periods"]),
        ("worker", vec!["reservation_wage"]),
    ] {
        let entity = manifest
            .entity_types
            .iter_mut()
            .find(|t| t.name == kind)
            .unwrap();
        for name in names {
            let mut property = entity.properties[0].clone();
            property.name = name.to_string();
            entity.properties.push(property);
        }
    }
    manifest.initial[0].values.extend(
        [("price", 115), ("demand", 100)]
            .map(|(name, value)| (name.to_string(), Value::Integer(value).into())),
    );
    manifest.initial[0].stocks = vec![("bread".to_string(), 24)];
    manifest.initial[1]
        .values
        .push(("reservation_wage".to_string(), Value::Integer(50).into()));
    let text = |name: &str, value: &str| (name.to_string(), Value::String(value.to_string()));
    let whole = |name: &str, value: i64| (name.to_string(), Value::Integer(value));
    let mut vacancy_wage = uses("vacancy_wage");
    vacancy_wage.parameters = vec![
        text("firm", "firm"),
        text("every", "month"),
        text("at", "start"),
        whole("delta_ppm", 0),
        whole("gamma", 100),
    ];
    let mut pricing = common::pricing::world(&[common::pricing::Firm {
        inventory: 24,
        price: 115,
    }])
    .modules
    .into_iter()
    .find(|used| used.id == "inventory_pricing")
    .unwrap();
    pricing.parameters.retain(|(name, _)| name != "output");
    pricing.parameters.push(whole("output", 63_000));
    let mut search = uses("job_search");
    search.parameters = vec![
        text("worker", "worker"),
        text("firm", "firm"),
        text("every", "month"),
        text("at", "start"),
        whole("sample", 1),
    ];
    let mut reservation = uses("reservation_wage");
    reservation.parameters = vec![
        text("worker", "worker"),
        text("every", "month"),
        whole("cut_pct", 10),
    ];
    let employment = manifest.modules.remove(1);
    manifest
        .modules
        .extend([vacancy_wage, pricing, search, employment, reservation]);
    manifest
}

#[test]
fn a_worker_hired_on_a_months_first_tick_into_a_vacancy_the_same_tick_opens_is_paid_in_full() {
    let mut model = Model::start(a_month(), &catalogue()).unwrap();
    model.step().unwrap();
    let world = model.world();
    assert_eq!(
        world.property(id(1), "employer"),
        Ok(Value::Reference(id(0)))
    );
    assert_eq!(
        number(world, id(0), "vacancies"),
        0,
        "opened and filled on tick 1"
    );
    for _ in 1..common::employment::MONTH {
        model.step().unwrap();
    }
    let world = model.world();
    assert_eq!(number(world, id(1), "income"), 60, "not 57");
    assert_eq!(number(world, id(1), "money"), 60);
    assert_eq!(world.property(id(1), "jobless"), Ok(Value::Boolean(false)));
    assert_eq!(
        number(world, id(1), "reservation_wage"),
        60,
        "raised to its income, not cut"
    );
}

/// Removes the property, and its starting value from the entities that hold one.
fn without_value(manifest: &mut Manifest, entity_type: &str, property: &str) {
    common::without_property(manifest, entity_type, property);
    for group in manifest
        .initial
        .iter_mut()
        .filter(|g| g.entity_type == entity_type)
    {
        group.values.retain(|(name, _)| name != property);
    }
}

#[test]
fn job_search_is_refused_for_a_missing_type_or_property_a_wrong_at_or_a_bad_sample_or_staff() {
    let change = |apply: fn(&mut Manifest)| {
        let mut manifest = world(100, &FIRMS, 3, true);
        apply(&mut manifest);
        manifest
    };
    let parameter = |name: &str, value: Value| {
        let mut manifest = world(100, &FIRMS, 3, true);
        let used = manifest
            .modules
            .iter_mut()
            .find(|used| used.id == "job_search")
            .unwrap();
        used.parameters.retain(|(known, _)| known != name);
        used.parameters.push((name.to_string(), value));
        manifest
    };
    let nowhere = || Value::String("nowhere".to_string());
    let cases: Vec<(&str, Manifest, &str)> = vec![
        ("valid", world(100, &FIRMS, 3, true), ""),
        (
            "valid with staff",
            parameter("staff", Value::Integer(0)),
            "",
        ),
        (
            "worker type unknown",
            parameter("worker", nowhere()),
            "nowhere",
        ),
        ("firm type unknown", parameter("firm", nowhere()), "nowhere"),
        (
            "employer missing",
            change(|m| common::without_property(m, "worker", "employer")),
            "employer",
        ),
        (
            "employer not mutable",
            change(|m| common::change_property(m, "worker", "employer", |p| p.mutable = false)),
            "employer",
        ),
        (
            "reservation_wage missing",
            change(|m| without_value(m, "worker", "reservation_wage")),
            "reservation_wage",
        ),
        (
            "wage missing",
            change(|m| without_value(m, "firm", "wage")),
            "wage",
        ),
        (
            "vacancies missing",
            change(|m| without_value(m, "firm", "vacancies")),
            "vacancies",
        ),
        (
            "vacancies not mutable",
            change(|m| common::change_property(m, "firm", "vacancies", |p| p.mutable = false)),
            "vacancies",
        ),
        (
            "at end",
            parameter("at", Value::String("end".to_string())),
            "start",
        ),
        (
            "at missing",
            change(|m| {
                m.modules
                    .iter_mut()
                    .find(|used| used.id == "job_search")
                    .unwrap()
                    .parameters
                    .retain(|(name, _)| name != "at")
            }),
            "start",
        ),
        ("sample 0", parameter("sample", Value::Integer(0)), "sample"),
        ("staff -1", parameter("staff", Value::Integer(-1)), "staff"),
    ];
    let mut wrong = vec![];
    for (case, manifest, word) in cases {
        match (Model::start(manifest, &catalogue()).err(), word) {
            (None, "") => {}
            (Some(econlab_model::ManifestError::Install { module, reason }), word)
                if !word.is_empty() && module == "job_search" && reason.contains(word) => {}
            (
                Some(econlab_model::ManifestError::InvalidParameter {
                    module, parameter, ..
                }),
                word,
            ) if module == "job_search" && parameter == word => {}
            (other, _) => wrong.push(format!("{case}: {other:?}")),
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Four workers, a firm whose vacancies a test module resets each month, and `staff` 1 at the start.
fn checkpointed(seed: u64) -> (Manifest, Vec<econlab_model::Module>) {
    let mut manifest = world(100, &[(150, 0)], 1, true);
    manifest.initial[0].count = 4;
    manifest.modules.push(uses("reset"));
    manifest
        .modules
        .iter_mut()
        .find(|used| used.id == "job_search")
        .unwrap()
        .parameters
        .push(("staff".to_string(), Value::Integer(1)));
    manifest.seed = seed;
    let mut modules = catalogue();
    modules.push(monthly_reset());
    (manifest, modules)
}

#[test]
fn a_job_search_run_saved_and_loaded_matches_an_uninterrupted_run() {
    let both: Vec<(Manifest, Vec<econlab_model::Module>)> = (0..3)
        .map(checkpointed)
        .chain([(staffed(5), catalogue())])
        .collect();
    for (at, (manifest, modules)) in both.into_iter().enumerate() {
        for cut in [0, 10, 25] {
            let mut whole = Model::start(manifest.clone(), &modules).unwrap();
            let mut states = vec![];
            whole.take_events();
            for _ in 1..=70 {
                whole.step().unwrap();
                states.push((
                    common::observe(&whole),
                    format!("{:?}", whole.take_events()),
                ));
            }
            let mut model = Model::start(manifest.clone(), &modules).unwrap();
            for _ in 0..cut {
                model.step().unwrap();
            }
            let mut loaded = Model::load(&model.save().unwrap(), &modules).unwrap();
            for tick in cut + 1..=70 {
                loaded.step().unwrap();
                let seen = (
                    common::observe(&loaded),
                    format!("{:?}", loaded.take_events()),
                );
                assert!(
                    seen == states[tick - 1],
                    "world {at}, cut {cut}, tick {tick}"
                );
            }
        }
    }
}

#[test]
fn sample_given_as_a_worker_property_gives_each_worker_its_own_m() {
    // Two vacancies at the one firm paying 150; three firms pay 50, below both workers' 100. A
    // worker looking at all four always finds the 150; one looking at a single firm does so in
    // one draw in four.
    let (mut sampled, mut missed) = (0, 0);
    for seed in 0..40 {
        let mut manifest = world(100, &[(150, 2), (50, 1), (50, 1), (50, 1)], 1, true);
        let used = manifest
            .modules
            .iter_mut()
            .find(|used| used.id == "job_search")
            .unwrap();
        used.parameters.retain(|(name, _)| name != "sample");
        used.parameters
            .push(("sample".to_string(), Value::String("m".to_string())));
        let worker = manifest
            .entity_types
            .iter_mut()
            .find(|entity| entity.name == "worker")
            .unwrap();
        let mut property = worker.properties[0].clone();
        property.name = "m".to_string();
        property.value_type = econlab_kernel::ValueType::Integer {
            min: Some(1),
            max: None,
        };
        property.default = Value::Integer(1).into();
        worker.properties.push(property);
        let mut second = manifest.initial[0].clone();
        manifest.initial[0]
            .values
            .push(("m".to_string(), Value::Integer(4).into()));
        second
            .values
            .push(("m".to_string(), Value::Integer(1).into()));
        manifest.initial.push(second);
        manifest.seed = seed;
        let mut model = Model::start(manifest, &catalogue()).unwrap();
        model.step().unwrap();
        let world = model.world();
        assert_eq!(
            world.property(id(0), "employer"),
            Ok(Value::Reference(id(1))),
            "seed {seed}: m = 4 always finds it"
        );
        match world.property(id(5), "employer").unwrap() {
            Value::Reference(firm) => {
                assert_eq!(firm, id(1), "seed {seed}");
                sampled += 1;
            }
            _ => missed += 1,
        }
    }
    assert!(
        sampled > 0 && missed > 0,
        "m = 1 hired {sampled} times, missed {missed}"
    );
}
