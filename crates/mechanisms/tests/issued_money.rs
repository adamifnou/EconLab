//! The module `issued_money`: money created and destroyed only by an institution.

use econlab_kernel::{Change, Event, Status, Value, ValueType};
use econlab_mechanisms::catalogue;
use econlab_model::{Category, Interface, Model, Parameter};

mod common;
use common::{holders, number, policy, world_of};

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
    ];
    let found: Vec<(&str, ValueType)> = module
        .parameters
        .iter()
        .map(|p| (p.name.as_str(), p.value_type.clone()))
        .collect();
    assert_eq!(found, expected);
    assert!(
        module
            .parameters
            .iter()
            .all(|p: &Parameter| p.default.is_none())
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

/// The property changes of an event, sorted, as (entity, name, before, after).
fn property_changes(event: &Event) -> Vec<(econlab_kernel::EntityId, String, Value, Value)> {
    let mut changes: Vec<_> = event
        .changes
        .iter()
        .map(|change| match change {
            Change::Property {
                entity,
                name,
                before,
                after,
            } => (*entity, name.clone(), before.clone(), after.clone()),
            other => panic!("unexpected change {other:?}"),
        })
        .collect();
    changes.sort_by_key(|c| (c.0, c.1.clone()));
    changes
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
        let mut changes: Vec<(econlab_kernel::EntityId, String, Value, Value)> = event
            .changes
            .iter()
            .map(|change| match change {
                Change::Property {
                    entity,
                    name,
                    before,
                    after,
                } => (*entity, name.clone(), before.clone(), after.clone()),
                other => panic!("u {u}: unexpected change {other:?}"),
            })
            .collect();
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
        changes.sort_by_key(|c| (c.0, c.1.clone()));
        wanted.sort_by_key(|c| (c.0, c.1.clone()));
        assert_eq!(changes, wanted, "u {u}");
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
