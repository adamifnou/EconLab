//! The module `issued_money`: money created and destroyed only by an institution.

use econlab_kernel::{Event, Status, StepError, Value, ValueType};
use econlab_mechanisms::catalogue;
use econlab_model::{Category, Interface, Model, Parameter};

mod common;
use common::{everyones_money, holders, number, policy, property_changes, world_of};

fn issues(events: &[Event]) -> Vec<&Event> {
    events.iter().filter(|e| e.info.kind == "issue").collect()
}

#[test]
fn issued_money_is_catalogued_and_counts_the_starting_money_as_issued() {
    let all = catalogue();
    let module = all
        .iter()
        .find(|m| m.id == "issued_money")
        .expect("in the catalogue");
    assert_eq!(module.version, 1);
    assert_eq!(
        module.categories,
        [Category::Finance, Category::Institutions]
    );
    assert_eq!(
        module.provides,
        [Interface {
            name: "money".to_string(),
            version: 1
        }]
    );
    assert!(module.requires.is_empty());
    assert_eq!(module.conflicts, ["fixed_money"]);
    let whole_from = |min: Option<i64>| ValueType::Integer { min, max: None };
    let expected: Vec<(&str, ValueType)> = vec![
        ("property", ValueType::String),
        ("issuer", ValueType::String),
        ("holder", ValueType::String),
        ("amount", whole_from(Some(-i64::MAX))),
        ("every", ValueType::String),
        ("at", ValueType::String),
        ("scale_ppm", whole_from(Some(0))),
        ("once", whole_from(Some(1))),
    ];
    let found: Vec<(&str, ValueType)> = module
        .parameters
        .iter()
        .map(|p| (p.name.as_str(), p.value_type.clone()))
        .collect();
    assert_eq!(found, expected);
    // Only `at`, `scale_ppm` and `once` have defaults, all null (the end of the period; 0;
    // every period).
    assert!(module.parameters.iter().all(|p: &Parameter| {
        p.default.is_none() == !matches!(p.name.as_str(), "at" | "scale_ppm" | "once")
    }));
    let defaults: Vec<(&str, &Option<Value>)> = module.parameters[5..]
        .iter()
        .map(|p| (p.name.as_str(), &p.default))
        .collect();
    assert_eq!(
        defaults,
        [
            ("at", &Some(Value::Null)),
            ("scale_ppm", &Some(Value::Null)),
            ("once", &Some(Value::Null)),
        ]
    );

    // Households starting with 4 and 6: the bank has issued 10 and destroyed nothing.
    let manifest = world_of(
        vec![holders("household", 1, 4), holders("household", 1, 6)],
        policy("household", 1, "day"),
    );
    let mut model = Model::start(manifest, &all).unwrap();
    let bank = model.world().entity_ids().next().unwrap();
    assert_eq!(number(model.world(), bank, "issued"), 10);
    assert_eq!(number(model.world(), bank, "destroyed"), 0);
    let events = model.take_events();
    let found = issues(&events);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].info.tick, 0);
    assert_eq!(found[0].info.source, Some(bank));
    assert_eq!(model.world().status(bank), Ok(Status::Active));

    // No starting money, no event.
    let manifest = world_of(
        vec![holders("household", 2, 0)],
        policy("household", 1, "day"),
    );
    let mut model = Model::start(manifest, &all).unwrap();
    let bank = model.world().entity_ids().next().unwrap();
    assert_eq!(number(model.world(), bank, "issued"), 0);
    assert!(issues(&model.take_events()).is_empty());
}

#[test]
fn scaling_by_500_000_ppm_gives_each_holder_half_rounded_down_and_records_the_sum() {
    let mut parameters = policy("household", 0, "day");
    parameters.push(("scale_ppm".to_string(), Value::Integer(500_000)));
    let manifest = world_of(
        vec![
            holders("household", 1, 100),
            holders("household", 1, 7),
            holders("household", 1, 0),
        ],
        parameters,
    );
    let mut model = Model::start(manifest, &catalogue()).unwrap();
    let ids: Vec<_> = model.world().entity_ids().collect();
    let bank = ids[0];
    assert_eq!(number(model.world(), bank, "issued"), 107);
    model.take_events();
    assert_eq!(model.step(), Ok(1));
    assert_eq!(households_money(&model), [150, 10, 0]);
    assert_eq!(number(model.world(), bank, "issued"), 160);
    assert_eq!(number(model.world(), bank, "destroyed"), 0);
    let events = model.take_events();
    let found = issues(&events);
    assert_eq!(found.len(), 1, "{events:?}");
    assert_eq!(found[0].info.tick, 1);
    assert_eq!(found[0].info.source, Some(bank));
}

#[test]
fn once_on_tick_22_changes_money_on_that_tick_only_and_records_one_issue_event() {
    let once = ("once".to_string(), Value::Integer(22));
    let mut scaled = policy("household", 0, "day");
    scaled.extend([
        ("scale_ppm".to_string(), Value::Integer(500_000)),
        once.clone(),
    ]);
    let mut shared = policy("household", 4, "day");
    shared.push(once);
    // (parameters, holders, money before, money after) for the scaled and the equal-share run.
    let runs = [
        (
            scaled,
            vec![holders("household", 1, 100), holders("household", 1, 7)],
            [100, 7],
            [150, 10],
        ),
        (shared, vec![holders("household", 2, 0)], [0, 0], [2, 2]),
    ];
    for (parameters, groups, before, after) in runs {
        let mut model = Model::start(world_of(groups, parameters), &catalogue()).unwrap();
        model.take_events();
        let mut events = vec![];
        for day in 1..=30_u64 {
            assert_eq!(model.step(), Ok(day));
            let wanted = if day >= 22 { after } else { before };
            assert_eq!(households_money(&model), wanted, "day {day}");
            events.extend(model.take_events());
        }
        let issued: Vec<u64> = issues(&events).iter().map(|e| e.info.tick).collect();
        assert_eq!(issued, [22]);
    }
}

/// Households then firms, all holding money, under the given policy parameters.
fn households_and_firms(
    households: i64,
    firms: i64,
    mut parameters: Vec<(String, Value)>,
) -> Model {
    for (name, value) in parameters.iter_mut() {
        if name == "holder" {
            *value = Value::String("household,firm".to_string());
        }
    }
    let mut manifest = world_of(
        vec![
            holders("household", 2, households),
            holders("firm", 2, firms),
        ],
        parameters,
    );
    manifest.entity_types.push(common::holder_type("firm"));
    let mut model = Model::start(manifest, &catalogue()).unwrap();
    model.take_events();
    model
}

#[test]
fn holders_of_two_types_are_both_scaled_and_both_get_equal_shares() {
    let mut scaled = policy("household", 0, "day");
    scaled.push(("scale_ppm".to_string(), Value::Integer(500_000)));
    let mut model = households_and_firms(100, 7, scaled);
    assert_eq!(model.step(), Ok(1));
    assert_eq!(everyones_money(model.world()), [150, 150, 10, 10]);
    let bank = model.world().entity_ids().next().unwrap();
    assert_eq!(number(model.world(), bank, "issued"), 214 + 106);

    let mut model = households_and_firms(0, 0, policy("household", 4, "day"));
    assert_eq!(model.step(), Ok(1));
    assert_eq!(everyones_money(model.world()), [1, 1, 1, 1]);
}

/// Households and firms with varied balances, scaled by 37% a day.
fn scaled_daily(seed: u64) -> Model {
    let mut parameters = policy("household,firm", 0, "day");
    parameters.push(("scale_ppm".to_string(), Value::Integer(370_000)));
    let mut manifest = world_of(
        vec![
            holders("household", 1, 1001),
            holders("firm", 1, 3),
            holders("household", 1, 0),
            holders("firm", 1, 999_999),
        ],
        parameters,
    );
    manifest.entity_types.push(common::holder_type("firm"));
    manifest.seed = seed;
    let mut model = Model::start(manifest, &catalogue()).unwrap();
    model.take_events();
    model
}

#[test]
fn scaling_every_day_keeps_supply_equal_to_issued_and_is_the_same_for_the_same_seed() {
    let mut runs = [scaled_daily(5), scaled_daily(5)];
    let mut all_events = [vec![], vec![]];
    for day in 1..=6_u64 {
        for (model, kept) in runs.iter_mut().zip(all_events.iter_mut()) {
            let bank = model.world().entity_ids().next().unwrap();
            let held_before: i64 = everyones_money(model.world()).iter().sum();
            let issued_before = number(model.world(), bank, "issued");
            assert_eq!(model.step(), Ok(day));
            let held: i64 = everyones_money(model.world()).iter().sum();
            let issued = number(model.world(), bank, "issued");
            assert_eq!(held - held_before, issued - issued_before, "day {day}");
            assert!(issued > issued_before, "day {day}");
            assert_eq!(held, issued, "day {day}");
            let events = model.take_events();
            assert_eq!(issues(&events).len(), 1, "day {day}");
            let created: i64 = property_changes(&events[0])
                .iter()
                .filter(|c| c.1 == "money")
                .map(|c| match (&c.2, &c.3) {
                    (Value::Integer(a), Value::Integer(b)) => b - a,
                    other => panic!("{other:?}"),
                })
                .sum();
            assert_eq!(created, issued - issued_before, "day {day}");
            kept.extend(events);
        }
        assert_eq!(
            common::observe(&runs[0]),
            common::observe(&runs[1]),
            "day {day}"
        );
    }
    assert_eq!(all_events[0], all_events[1]);
}

#[test]
fn scaling_that_creates_nothing_records_no_event_and_leaves_issued_unchanged() {
    for (scale, money) in [(500_000, 0), (1, 999_999)] {
        let mut parameters = policy("household", 0, "day");
        parameters.push(("scale_ppm".to_string(), Value::Integer(scale)));
        let manifest = world_of(vec![holders("household", 2, money)], parameters);
        let mut model = Model::start(manifest, &catalogue()).unwrap();
        let bank = model.world().entity_ids().next().unwrap();
        model.take_events();
        assert_eq!(model.step(), Ok(1), "scale {scale}");
        assert_eq!(households_money(&model), [money, money], "scale {scale}");
        assert_eq!(
            number(model.world(), bank, "issued"),
            2 * money,
            "scale {scale}"
        );
        assert!(model.take_events().is_empty(), "scale {scale}");
    }
}

#[test]
fn leftover_units_go_by_the_draw_over_the_listed_types_not_over_ids() {
    // Households have ids 1 and 2, the firm 3; listed "firm,household" the order is 3, 1, 2.
    // Issuing 7 among three: draw 0 gives the extra unit to the last listed (id 2), draw 1 to
    // the middle (id 1), draw 2 to the first (id 3). By id order, draws 0 and 2 would swap.
    let expected = [[2, 3, 2], [3, 2, 2], [2, 2, 3]];
    let mut seen = [false; 3];
    for seed in 0..200_u64 {
        let u = draw_on_day_1(seed, "issue", 2) as usize;
        if seen[u] {
            continue;
        }
        seen[u] = true;
        let mut manifest = world_of(
            vec![holders("household", 2, 0), holders("firm", 1, 0)],
            policy("firm,household", 7, "day"),
        );
        manifest.entity_types.push(common::holder_type("firm"));
        manifest.seed = seed;
        let mut model = Model::start(manifest, &catalogue()).unwrap();
        assert_eq!(model.step(), Ok(1), "u {u}");
        assert_eq!(everyones_money(model.world()), expected[u], "u {u}");
    }
    assert_eq!(seen, [true; 3]);
}

/// Two households with 0, issuing 4 once on `once`, a week of 7 ticks, at the start of it.
fn weekly_at_start(once: i64) -> Result<Model, econlab_model::ManifestError> {
    let mut parameters = policy("household", 4, "week");
    parameters.push(("at".to_string(), Value::String("start".to_string())));
    parameters.push(("once".to_string(), Value::Integer(once)));
    let mut manifest = world_of(vec![holders("household", 2, 0)], parameters);
    manifest.calendar.periods = vec![econlab_kernel::Period {
        name: "week".to_string(),
        ticks: 7,
    }];
    Model::start(manifest, &catalogue())
}

#[test]
fn once_follows_at_start_so_22_is_a_weekly_tick_and_21_is_not() {
    let mut model = weekly_at_start(22).unwrap();
    model.take_events();
    let mut events = vec![];
    for day in 1..=30_u64 {
        assert_eq!(model.step(), Ok(day));
        let wanted = if day >= 22 { [2, 2] } else { [0, 0] };
        assert_eq!(households_money(&model), wanted, "day {day}");
        events.extend(model.take_events());
    }
    let ticks: Vec<u64> = issues(&events).iter().map(|e| e.info.tick).collect();
    assert_eq!(ticks, [22]);
    match weekly_at_start(21) {
        Err(econlab_model::ManifestError::Install { module, reason }) => {
            assert_eq!(module, "issued_money");
            assert!(reason.contains("once"), "{reason}");
        }
        other => panic!("expected an install refusal, got {:?}", other.err()),
    }
}

#[test]
fn scaling_that_would_push_issued_past_the_limit_is_a_step_error_that_changes_nothing() {
    let half = 1_i64 << 61;
    let mut parameters = policy("household", 0, "day");
    parameters.push(("scale_ppm".to_string(), Value::Integer(1_000_000)));
    let manifest = world_of(vec![holders("household", 2, half)], parameters);
    let mut model = Model::start(manifest, &catalogue()).unwrap();
    let ids: Vec<_> = model.world().entity_ids().collect();
    assert_eq!(number(model.world(), ids[0], "issued"), 1 << 62);
    model.take_events();
    assert_stopped_at(model.step(), 1);
    assert_eq!(model.tick(), 0);
    assert_eq!(households_money(&model), [half, half]);
    assert_eq!(number(model.world(), ids[0], "issued"), 1 << 62);
    assert!(model.take_events().is_empty());
}

thread_local! {
    static DRAWN: std::cell::Cell<i64> = const { std::cell::Cell::new(-1) };
    /// The stream and the highest value the probe draws on day 1.
    static ASKED: std::cell::RefCell<(String, i64)> =
        const { std::cell::RefCell::new((String::new(), 0)) };
}

/// Stands in for `issued_money` (same id, same process name, so the same random stream) and
/// records what `tick.random(stream).between(0, max)` gives on day 1.
fn probe() -> econlab_model::Module {
    let mut stand_in = common::module(
        "issued_money",
        vec![Category::Finance, Category::Institutions],
        vec![],
        vec![],
        |setup| {
            setup.add_process(common::daily("policy", "policy", |tick| {
                if tick.number() == 1 {
                    let (stream, max) = ASKED.with(|asked| asked.borrow().clone());
                    let u = tick.random(&stream).between(0, max)?;
                    DRAWN.with(|drawn| drawn.set(u));
                }
                Ok(())
            }));
            Ok(())
        },
    );
    stand_in.parameters = catalogue()
        .into_iter()
        .find(|m| m.id == "issued_money")
        .map(|m| m.parameters)
        .unwrap_or_default();
    stand_in
}

/// The draw of day 1 for this seed on `stream`, from 0 to `max`, as the public random gives it.
fn draw_on_day_1(seed: u64, stream: &str, max: i64) -> i64 {
    ASKED.with(|asked| *asked.borrow_mut() = (stream.to_string(), max));
    let mut manifest = world_of(
        vec![holders("household", 3, 0)],
        policy("household", 7, "day"),
    );
    manifest.seed = seed;
    let mut model = Model::start(manifest, &[probe()]).unwrap();
    model.step().unwrap();
    DRAWN.with(|drawn| drawn.get())
}

#[test]
fn issuing_7_to_three_holders_shares_it_by_the_draw_and_records_one_issue_event() {
    let expected = [[2, 2, 3], [2, 3, 2], [3, 2, 2]];
    let mut seen = [false; 3];
    for seed in 0..200_u64 {
        let u = draw_on_day_1(seed, "issue", 2) as usize;
        if seen[u] {
            continue;
        }
        seen[u] = true;
        let mut manifest = world_of(
            vec![holders("household", 3, 0)],
            policy("household", 7, "day"),
        );
        manifest.seed = seed;
        let mut model = Model::start(manifest, &catalogue()).unwrap();
        model.take_events();
        assert_eq!(model.step(), Ok(1), "u {u}");
        let ids: Vec<_> = model.world().entity_ids().collect();
        let bank = ids[0];
        let money: Vec<i64> = ids[1..]
            .iter()
            .map(|id| number(model.world(), *id, "money"))
            .collect();
        assert_eq!(money, expected[u], "u {u}");
        assert_eq!(number(model.world(), bank, "issued"), 7, "u {u}");
        assert_eq!(number(model.world(), bank, "destroyed"), 0, "u {u}");
        let events = model.take_events();
        assert_eq!(events.len(), 1, "u {u}: {events:?}");
        let event = &events[0];
        assert_eq!(event.info.kind, "issue", "u {u}");
        assert_eq!(event.info.source, Some(bank), "u {u}");
        assert_eq!(event.info.tick, 1, "u {u}");
        let mut wanted: Vec<_> = (1..=3)
            .map(|i| {
                (
                    ids[i],
                    "money".to_string(),
                    Value::Integer(0),
                    Value::Integer(expected[u][i - 1]),
                )
            })
            .collect();
        wanted.push((
            bank,
            "issued".to_string(),
            Value::Integer(0),
            Value::Integer(7),
        ));
        wanted.sort_by_key(|c| (c.0, c.1.clone()));
        assert_eq!(property_changes(event), wanted, "u {u}");
    }
    assert_eq!(seen, [true; 3], "every u should occur within 200 seeds");
}

/// Holders of 5, 3 and 0, and a bank that has issued their 8, withdrawing `amount` on day 1.
fn withdrawing(amount: i64, seed: u64) -> Model {
    let mut manifest = world_of(
        vec![
            holders("household", 1, 5),
            holders("household", 1, 3),
            holders("household", 1, 0),
        ],
        policy("household", -amount, "day"),
    );
    manifest.seed = seed;
    let mut model = Model::start(manifest, &catalogue()).unwrap();
    model.take_events();
    model
}

/// Steps one day and checks the withdrawal: what each holder lost, and the one event.
fn assert_withdrawn(mut model: Model, taken: [i64; 3], label: &str) {
    assert_eq!(model.step(), Ok(1), "{label}");
    let ids: Vec<_> = model.world().entity_ids().collect();
    let bank = ids[0];
    let left: Vec<i64> = ids[1..]
        .iter()
        .map(|id| number(model.world(), *id, "money"))
        .collect();
    let start = [5, 3, 0];
    assert_eq!(
        left,
        [
            start[0] - taken[0],
            start[1] - taken[1],
            start[2] - taken[2]
        ],
        "{label}"
    );
    let total: i64 = taken.iter().sum();
    assert_eq!(number(model.world(), bank, "issued"), 8, "{label}");
    assert_eq!(number(model.world(), bank, "destroyed"), total, "{label}");
    let events = model.take_events();
    assert_eq!(events.len(), 1, "{label}: {events:?}");
    assert_eq!(events[0].info.kind, "withdraw", "{label}");
    assert_eq!(events[0].info.source, Some(bank), "{label}");
    assert_eq!(events[0].info.tick, 1, "{label}");
    let mut wanted: Vec<_> = (0..3)
        .filter(|i| taken[*i] > 0)
        .map(|i| {
            (
                ids[i + 1],
                "money".to_string(),
                Value::Integer(start[i]),
                Value::Integer(start[i] - taken[i]),
            )
        })
        .collect();
    wanted.push((
        bank,
        "destroyed".to_string(),
        Value::Integer(0),
        Value::Integer(total),
    ));
    wanted.sort_by_key(|c| (c.0, c.1.clone()));
    assert_eq!(property_changes(&events[0]), wanted, "{label}");
}

#[test]
fn withdrawing_takes_in_proportion_by_the_draw_and_at_most_what_holders_have() {
    let mut seen = [false; 8];
    for seed in 0..1000_u64 {
        let u = draw_on_day_1(seed, "withdraw", 7) as usize;
        if seen[u] {
            continue;
        }
        seen[u] = true;
        let taken = if u < 4 { [2, 2, 0] } else { [3, 1, 0] };
        assert_withdrawn(withdrawing(4, seed), taken, &format!("withdraw 4, u {u}"));
    }
    assert_eq!(seen, [true; 8], "every u should occur within 1000 seeds");

    // Wanting more than they hold, or exactly all of it, takes all and draws nothing.
    assert_withdrawn(withdrawing(10, 1), [5, 3, 0], "withdraw 10");
    assert_withdrawn(withdrawing(8, 1), [5, 3, 0], "withdraw 8");

    // Holders with nothing: no event, no change.
    let mut manifest = world_of(
        vec![holders("household", 2, 0)],
        policy("household", -4, "day"),
    );
    manifest.seed = 1;
    let mut model = Model::start(manifest, &catalogue()).unwrap();
    model.take_events();
    assert_eq!(model.step(), Ok(1));
    assert!(model.take_events().is_empty());
    let bank = model.world().entity_ids().next().unwrap();
    assert_eq!(number(model.world(), bank, "destroyed"), 0);
}

thread_local! {
    static SWITCH_TO: std::cell::Cell<Status> = const { std::cell::Cell::new(Status::Inactive) };
}

/// Listed after `issued_money`: creates a second active bank after install, and on day 1,
/// before the policy phase, switches the first bank to the status chosen.
fn second_bank() -> econlab_model::Module {
    common::module("second_bank", vec![], vec![], vec![], |setup| {
        let world = setup.world();
        let mut tx = world.begin(econlab_kernel::TransactionInfo {
            kind: "probe".to_string(),
            tick: 0,
            source: None,
            related: vec![],
            causes: vec![],
        })?;
        let id = tx.create_entity("bank", &[])?;
        tx.set_status(id, Status::Active)?;
        tx.commit()?;
        setup.add_process(common::daily("switch", "demographics", |tick| {
            if tick.number() == 1 {
                let first = tick.entity_ids().next().unwrap();
                let mut tx = tick.begin("probe", None, &[], &[])?;
                tx.set_status(first, SWITCH_TO.get())?;
                tx.commit()?;
            }
            Ok(())
        }));
        Ok(())
    })
}

#[test]
fn only_the_bank_found_at_install_runs_the_policy() {
    for status in [Status::Inactive, Status::Ended] {
        for amount in [7, -4] {
            let label = format!("first bank {status:?}, amount {amount}");
            SWITCH_TO.set(status);
            let mut manifest = world_of(
                vec![holders("household", 2, 5)],
                policy("household", amount, "day"),
            );
            manifest.modules.push(common::uses("second_bank"));
            let mut modules = catalogue();
            modules.push(second_bank());
            let mut model = Model::start(manifest, &modules).unwrap();
            model.take_events();
            assert_eq!(model.step(), Ok(1), "{label}");
            let ids: Vec<_> = model.world().entity_ids().collect();
            assert_eq!(ids.len(), 4, "{label}");
            let (first, second) = (ids[0], ids[3]);
            assert_eq!(model.world().status(first), Ok(status), "{label}");
            for id in &ids[1..3] {
                assert_eq!(number(model.world(), *id, "money"), 5, "{label}");
            }
            assert_eq!(number(model.world(), first, "issued"), 10, "{label}");
            for (id, name) in [
                (first, "destroyed"),
                (second, "issued"),
                (second, "destroyed"),
            ] {
                assert_eq!(number(model.world(), id, name), 0, "{label}: {name}");
            }
            let events = model.take_events();
            assert!(
                events.iter().all(|event| event.info.kind == "probe"),
                "{label}: {events:?}"
            );
        }
    }
}

fn kinds_of_policy(events: &[Event]) -> Vec<(u64, String)> {
    events
        .iter()
        .filter(|event| event.info.kind != "probe")
        .map(|event| (event.info.tick, event.info.kind.clone()))
        .collect()
}

#[test]
fn every_a_7_day_period_changes_money_on_days_7_and_14_only() {
    let mut manifest = world_of(
        vec![holders("household", 2, 0)],
        policy("household", 4, "week"),
    );
    manifest.calendar.periods = vec![econlab_kernel::Period {
        name: "week".to_string(),
        ticks: 7,
    }];
    let mut model = Model::start(manifest, &catalogue()).unwrap();
    model.take_events();
    let mut events = vec![];
    for day in 1..=15_u64 {
        assert_eq!(model.step(), Ok(day));
        let total: i64 = everyones_money(model.world()).iter().sum();
        assert_eq!(
            total,
            [0, 4, 8][usize::from(day >= 7) + usize::from(day >= 14)],
            "day {day}"
        );
        events.extend(model.take_events());
    }
    assert_eq!(
        kinds_of_policy(&events),
        [(7, "issue".to_string()), (14, "issue".to_string())]
    );
}

thread_local! {
    static SWITCH_OFF: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
}

/// Listed after `issued_money`: on day 1, before the policy phase, switches off the entities
/// whose position (the bank is 0) is a set bit of `SWITCH_OFF`.
fn switcher() -> econlab_model::Module {
    common::module("switcher", vec![], vec![], vec![], |setup| {
        setup.add_process(common::daily("off", "demographics", |tick| {
            if tick.number() == 1 && SWITCH_OFF.get() != 0 {
                let ids: Vec<_> = tick.entity_ids().collect();
                let mut tx = tick.begin("probe", None, &[], &[])?;
                for (position, id) in ids.iter().enumerate() {
                    if SWITCH_OFF.get() & (1 << position) != 0 {
                        tx.set_status(*id, Status::Inactive)?;
                    }
                }
                tx.commit()?;
            }
            Ok(())
        }));
        Ok(())
    })
}

/// Three households holding `money` each, `switched_off` positions inactive from day 1, and one
/// day run. Returns the model, the money held after it and the policy's events.
fn one_day(money: i64, amount: i64, switched_off: u32) -> (Model, Vec<(u64, String)>) {
    SWITCH_OFF.set(switched_off);
    let mut manifest = world_of(
        vec![holders("household", 3, money)],
        policy("household", amount, "day"),
    );
    manifest.modules.push(common::uses("switcher"));
    let mut modules = catalogue();
    modules.push(switcher());
    let mut model = Model::start(manifest, &modules).unwrap();
    model.take_events();
    assert_eq!(model.step(), Ok(1));
    let events = model.take_events();
    let kinds = kinds_of_policy(&events);
    (model, kinds)
}

fn households_money(model: &Model) -> Vec<i64> {
    let ids: Vec<_> = model.world().entity_ids().collect();
    ids[1..]
        .iter()
        .map(|id| number(model.world(), *id, "money"))
        .collect()
}

#[test]
fn inactive_holders_are_passed_over_and_nothing_happens_without_active_holders_or_an_amount() {
    // Household 3 (position 3) is inactive: issuing 4 gives 2 each to the others.
    let (model, kinds) = one_day(0, 4, 1 << 3);
    assert_eq!(households_money(&model), [2, 2, 0]);
    assert_eq!(kinds, [(1, "issue".to_string())]);

    // Withdrawing 4 from holders of 5 takes 2 each from the active two, none from the inactive.
    let (model, kinds) = one_day(5, -4, 1 << 3);
    assert_eq!(households_money(&model), [3, 3, 5]);
    assert_eq!(kinds, [(1, "withdraw".to_string())]);
    let bank = model.world().entity_ids().next().unwrap();
    assert_eq!(number(model.world(), bank, "issued"), 15);
    assert_eq!(number(model.world(), bank, "destroyed"), 4);

    // No active holder, either way: no event, no change.
    for amount in [7, -4] {
        let (model, kinds) = one_day(5, amount, 0b1110);
        assert_eq!(households_money(&model), [5, 5, 5], "amount {amount}");
        assert!(kinds.is_empty(), "amount {amount}: {kinds:?}");
        let bank = model.world().entity_ids().next().unwrap();
        assert_eq!(number(model.world(), bank, "issued"), 15);
        assert_eq!(number(model.world(), bank, "destroyed"), 0);
    }

    // An amount of 0.
    let (model, kinds) = one_day(5, 0, 0);
    assert_eq!(households_money(&model), [5, 5, 5]);
    assert!(kinds.is_empty(), "{kinds:?}");
}

#[test]
fn the_institution_can_receive_its_own_new_money_and_it_counts_in_the_total() {
    let mut manifest = world_of(vec![holders("household", 2, 5)], policy("bank", 7, "day"));
    manifest.entity_types[0]
        .properties
        .push(common::holder_type("x").properties.remove(0));
    manifest.initial[0]
        .values
        .push(("money".to_string(), Value::Integer(3).into()));
    let mut model = Model::start(manifest, &catalogue()).unwrap();
    let ids: Vec<_> = model.world().entity_ids().collect();
    let bank = ids[0];
    assert_eq!(number(model.world(), bank, "issued"), 13);
    model.take_events();
    assert_eq!(model.step(), Ok(1));
    assert_eq!(number(model.world(), bank, "money"), 10);
    assert_eq!(number(model.world(), bank, "issued"), 20);
    let total: i64 = everyones_money(model.world()).iter().sum();
    assert_eq!(total, 20);
    let events = model.take_events();
    assert_eq!(events.len(), 1);
    assert_eq!(
        property_changes(&events[0]),
        [
            (
                bank,
                "issued".to_string(),
                Value::Integer(13),
                Value::Integer(20)
            ),
            (
                bank,
                "money".to_string(),
                Value::Integer(3),
                Value::Integer(10)
            ),
        ]
    );
}

#[test]
fn the_starting_money_is_one_event_at_tick_0_whose_change_is_the_total_issued() {
    let manifest = world_of(
        vec![holders("household", 1, 4), holders("household", 1, 6)],
        policy("household", 1, "day"),
    );
    let mut model = Model::start(manifest, &catalogue()).unwrap();
    let bank = model.world().entity_ids().next().unwrap();
    let events = model.take_events();
    let found = issues(&events);
    assert_eq!(found.len(), 1);
    assert_eq!(
        property_changes(found[0]),
        [(
            bank,
            "issued".to_string(),
            Value::Integer(0),
            Value::Integer(10)
        )]
    );
}

fn one_holder(money: i64, amount: i64) -> Model {
    let manifest = world_of(
        vec![holders("household", 1, money)],
        policy("household", amount, "day"),
    );
    Model::start(manifest, &catalogue()).unwrap()
}

fn assert_stopped_at(result: Result<u64, StepError>, tick: u64) {
    match result {
        Err(StepError::Process {
            tick: at, process, ..
        }) => {
            assert_eq!((at, process.as_str()), (tick, "issued_money/policy"));
        }
        other => panic!("expected the policy to stop the simulation, got {other:?}"),
    }
}

#[test]
fn amounts_near_the_i64_limit_work_and_passing_it_is_a_step_error() {
    // Issuing i64::MAX once works; the next day would pass the limit.
    let mut model = one_holder(0, i64::MAX);
    let ids: Vec<_> = model.world().entity_ids().collect();
    assert_eq!(model.step(), Ok(1));
    assert_eq!(number(model.world(), ids[1], "money"), i64::MAX);
    assert_eq!(number(model.world(), ids[0], "issued"), i64::MAX);
    model.take_events();
    assert_stopped_at(model.step(), 2);
    assert_eq!(model.tick(), 1);
    assert_eq!(number(model.world(), ids[1], "money"), i64::MAX);
    assert_eq!(number(model.world(), ids[0], "issued"), i64::MAX);
    assert!(model.take_events().is_empty());

    // Starting with i64::MAX, one more is too much.
    let mut model = one_holder(i64::MAX, 1);
    assert_stopped_at(model.step(), 1);

    // Withdrawing i64::MAX works, takes all, and leaves nothing to take.
    let mut model = one_holder(i64::MAX, -i64::MAX);
    let ids: Vec<_> = model.world().entity_ids().collect();
    model.take_events();
    assert_eq!(model.step(), Ok(1));
    assert_eq!(number(model.world(), ids[1], "money"), 0);
    assert_eq!(number(model.world(), ids[0], "destroyed"), i64::MAX);
    assert_eq!(number(model.world(), ids[0], "issued"), i64::MAX);
    assert_eq!(model.take_events().len(), 1);
    assert_eq!(model.step(), Ok(2));
    assert!(model.take_events().is_empty());
}

#[test]
fn scaling_a_holder_past_the_i64_limit_is_a_step_error_that_changes_nothing() {
    let mut parameters = policy("household", 0, "day");
    parameters.push(("scale_ppm".to_string(), Value::Integer(1_000_000)));
    let manifest = world_of(
        vec![
            holders("household", 1, 10),
            holders("household", 1, i64::MAX / 2 + 1),
        ],
        parameters,
    );
    let mut model = Model::start(manifest, &catalogue()).unwrap();
    let ids: Vec<_> = model.world().entity_ids().collect();
    model.take_events();
    assert_stopped_at(model.step(), 1);
    assert_eq!(model.tick(), 0);
    assert_eq!(households_money(&model), [10, i64::MAX / 2 + 1]);
    assert_eq!(number(model.world(), ids[0], "issued"), i64::MAX / 2 + 11);
    assert!(model.take_events().is_empty());

    // Doubling i64::MAX / 2 (which is 2^62 - 1) just fits.
    let mut parameters = policy("household", 0, "day");
    parameters.push(("scale_ppm".to_string(), Value::Integer(1_000_000)));
    let manifest = world_of(vec![holders("household", 1, i64::MAX / 2)], parameters);
    let mut model = Model::start(manifest, &catalogue()).unwrap();
    assert_eq!(model.step(), Ok(1));
    assert_eq!(households_money(&model), [i64::MAX - 1]);
}

#[test]
fn a_rounded_issue_or_withdrawal_works_with_very_large_amounts() {
    // Issuing i64::MAX to two holders: the shares are 2^62 - 1 and 2^62, either way round.
    let (low, high) = (i64::MAX / 2, i64::MAX / 2 + 1);
    let mut seen = [false; 2];
    for seed in 0..40_u64 {
        let mut manifest = world_of(
            vec![holders("household", 2, 0)],
            policy("household", i64::MAX, "day"),
        );
        manifest.seed = seed;
        let mut model = Model::start(manifest, &catalogue()).unwrap();
        assert_eq!(model.step(), Ok(1));
        let money = households_money(&model);
        assert!(money == [low, high] || money == [high, low], "{money:?}");
        seen[usize::from(money[0] == high)] = true;
    }
    assert_eq!(seen, [true; 2]);

    // Withdrawing 3 from holders of 2^62 and 2^62 - 1 (together i64::MAX) takes 1 and 2.
    let (big, small) = (i64::MAX / 2 + 1, i64::MAX / 2);
    let mut seen = [false; 2];
    for seed in 0..40_u64 {
        let mut manifest = world_of(
            vec![holders("household", 1, big), holders("household", 1, small)],
            policy("household", -3, "day"),
        );
        manifest.seed = seed;
        let mut model = Model::start(manifest, &catalogue()).unwrap();
        assert_eq!(model.step(), Ok(1));
        let taken = [
            big - households_money(&model)[0],
            small - households_money(&model)[1],
        ];
        assert!(taken == [1, 2] || taken == [2, 1], "{taken:?}");
        seen[usize::from(taken[0] == 2)] = true;
        let bank = model.world().entity_ids().next().unwrap();
        assert_eq!(number(model.world(), bank, "destroyed"), 3);
    }
    assert_eq!(seen, [true; 2]);
}
