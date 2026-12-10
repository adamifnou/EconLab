use super::{Resource, ResourceEntry, ResourceNature};
use crate::error::StockMismatch;
use crate::schema::EntityType;
use crate::transaction::TransactionInfo;
use crate::world::World;

fn entry<'a>(world: &'a mut World, name: &str) -> &'a mut ResourceEntry {
    let index = world.resource_index[name];
    &mut world.resources[index]
}

#[test]
fn check_stocks_reports_the_first_resource_whose_stock_disagrees_with_its_flows() {
    let mut world = World::new();
    assert_eq!(world.check_stocks(), Ok(()));

    world
        .register_type(EntityType {
            name: "Zorp".to_string(),
            version: 1,
            properties: vec![],
        })
        .unwrap();
    // Registration order differs from alphabetical order.
    for name in ["zeta", "alpha", "mid"] {
        world
            .register_resource(Resource {
                name: name.to_string(),
                unit: "gram".to_string(),
                nature: ResourceNature::Durable,
                storable: true,
                transformable: true,
                transferable: true,
                location_dependent: false,
            })
            .unwrap();
    }
    let info = TransactionInfo {
        kind: "mix".to_string(),
        tick: 1,
        source: None,
        related: vec![],
        causes: vec![],
    };
    let mut tx = world.begin(info).unwrap();
    let a = tx.create_entity("Zorp", &[]).unwrap();
    let b = tx.create_entity("Zorp", &[]).unwrap();
    tx.add(a, "zeta", 10).unwrap();
    tx.add(a, "alpha", 6).unwrap();
    tx.remove(a, "zeta", 3).unwrap();
    tx.transfer(a, b, "alpha", 2).unwrap();
    tx.transform(a, &[("alpha", 1)], &[("mid", 4)]).unwrap();
    tx.commit().unwrap();
    assert_eq!(world.check_stocks(), Ok(()));

    // One corrupted stock: zeta holds 1234 where flows say 7.
    entry(&mut world, "zeta").set(a, 1234);
    let mismatch = world.check_stocks().unwrap_err();
    assert_eq!(
        mismatch,
        StockMismatch {
            resource: "zeta".to_string(),
            expected: 7,
            actual: 1234
        }
    );
    let _: &dyn std::error::Error = &mismatch;
    let message = mismatch.to_string();
    assert!(["zeta", "7", "1234"].iter().all(|s| message.contains(s)));

    // Two corrupted resources: the first in registration order, not alphabetical order.
    entry(&mut world, "alpha").set(b, 9);
    assert_eq!(world.check_stocks().unwrap_err().resource, "zeta");
    entry(&mut world, "zeta").set(a, 7);
    assert_eq!(
        world.check_stocks(),
        Err(StockMismatch {
            resource: "alpha".to_string(),
            expected: 5,
            actual: 12
        })
    );
    entry(&mut world, "alpha").set(b, 2);
    assert_eq!(world.check_stocks(), Ok(()));

    // Two holders of i64::MAX: the actual total is the i128 sum, with no overflow.
    entry(&mut world, "mid").set(a, i64::MAX);
    entry(&mut world, "mid").set(b, i64::MAX);
    assert_eq!(
        world.check_stocks(),
        Err(StockMismatch {
            resource: "mid".to_string(),
            expected: 4,
            actual: 2 * i64::MAX as i128
        })
    );
    entry(&mut world, "mid").set(a, 4);
    entry(&mut world, "mid").set(b, 0);
    assert_eq!(world.check_stocks(), Ok(()));

    // A corrupted flow total is reported too.
    entry(&mut world, "alpha").flow.inflows = 100;
    assert_eq!(
        world.check_stocks(),
        Err(StockMismatch {
            resource: "alpha".to_string(),
            expected: 99,
            actual: 5
        })
    );
    entry(&mut world, "alpha").flow.inflows = 6;
    assert_eq!(world.check_stocks(), Ok(()));
}

#[test]
fn closing_a_tick_fails_on_a_stock_mismatch_and_stops_the_simulation() {
    use crate::error::{ScheduleError, StepError};
    use crate::schema::EntityId;
    use crate::simulation::{Calendar, Process, Schedule, Simulation};

    let build = || -> (World, Schedule, EntityId) {
        let mut world = World::new();
        world
            .register_type(EntityType {
                name: "Zorp".to_string(),
                version: 1,
                properties: vec![],
            })
            .unwrap();
        world
            .register_resource(Resource {
                name: "gloop".to_string(),
                unit: "gram".to_string(),
                nature: ResourceNature::Durable,
                storable: true,
                transformable: true,
                transferable: true,
                location_dependent: false,
            })
            .unwrap();
        let info = TransactionInfo {
            kind: "setup".to_string(),
            tick: 0,
            source: None,
            related: vec![],
            causes: vec![],
        };
        let mut tx = world.begin(info).unwrap();
        let a = tx.create_entity("Zorp", &[]).unwrap();
        tx.add(a, "gloop", 5).unwrap();
        tx.commit().unwrap();
        let make = Process {
            name: "make".to_string(),
            phase: "alpha".to_string(),
            every: "day".to_string(),
            offset: 0,
            run: Box::new(move |tick| {
                let mut tx = tick.begin("make", None, &[], &[])?;
                tx.add(a, "gloop", 1)?;
                tx.commit()?;
                Ok(())
            }),
        };
        let schedule = Schedule {
            calendar: Calendar {
                unit: "day".to_string(),
                periods: vec![],
            },
            phases: vec!["alpha".to_string()],
            processes: vec![make],
        };
        (world, schedule, a)
    };
    let says = |e: &dyn std::error::Error, needles: &[&str]| {
        let message = e.to_string();
        assert!(needles.iter().all(|n| message.contains(n)), "{message}");
    };

    // (a) A world already corrupted at start.
    let (mut world, schedule, a) = build();
    entry(&mut world, "gloop").set(a, 99);
    let mismatch = StockMismatch {
        resource: "gloop".to_string(),
        expected: 5,
        actual: 99,
    };
    let error = Simulation::start(world, schedule).err().unwrap();
    assert_eq!(error, ScheduleError::Stocks(mismatch));
    says(&error, &["gloop", "5", "99"]);

    // (b) Corrupted between ticks: tick 2 runs, then closing it fails.
    let (world, schedule, a) = build();
    let mut sim = Simulation::start(world, schedule).unwrap();
    assert_eq!(sim.step(), Ok(1));
    entry(&mut sim.world, "gloop").set(a, 50);
    let expected = StepError::Stocks {
        tick: 2,
        mismatch: StockMismatch {
            resource: "gloop".to_string(),
            expected: 7,
            actual: 51,
        },
    };
    let error = sim.step().unwrap_err();
    assert_eq!(error, expected);
    says(&error, &["gloop", "7", "51", "2"]);
    assert_eq!(sim.tick(), 1);
    let events = sim.take_events();
    assert_eq!(events.len(), 3);
    assert_eq!(events[2].info.kind, "make");
    assert_eq!(events[2].info.tick, 2);

    // Stopped: even with the amount put right, the same error comes back and nothing runs.
    entry(&mut sim.world, "gloop").set(a, 7);
    assert_eq!(sim.step().unwrap_err(), expected);
    assert_eq!(sim.step().unwrap_err(), expected);
    assert_eq!(sim.tick(), 1);
    assert!(sim.take_events().is_empty());
    assert_eq!(sim.world().stock(a, "gloop"), Ok(7));
}
