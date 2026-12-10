use econlab_kernel::{
    Change, EntityType, RegistrationError, Resource, ResourceError, ResourceNature, Status,
    StockFlow, Transaction, TransactionError, TransactionInfo, World,
};

fn resource(name: &str, unit: &str, nature: ResourceNature, flags: [bool; 4]) -> Resource {
    Resource {
        name: name.to_string(),
        unit: unit.to_string(),
        nature,
        storable: flags[0],
        transformable: flags[1],
        transferable: flags[2],
        location_dependent: flags[3],
    }
}

#[test]
fn registered_resources_read_back_and_bad_registrations_change_nothing() {
    let mut world = World::new();
    let gloop = resource(
        "gloop",
        "gram",
        ResourceNature::Consumable,
        [true, true, true, false],
    );
    let wibble = resource(
        "wibble",
        "hour",
        ResourceNature::Renewable,
        [false, false, false, true],
    );
    let plink = resource(
        "plink",
        "piece",
        ResourceNature::Durable,
        [true, false, true, true],
    );
    for r in [&gloop, &wibble, &plink] {
        assert_eq!(world.register_resource(r.clone()), Ok(()));
    }
    assert_eq!(world.resource("gloop"), Some(&gloop));
    assert_eq!(world.resource("wibble"), Some(&wibble));
    assert_eq!(world.resource("plink"), Some(&plink));
    assert_eq!(world.resource("nope"), None);

    let nameless = resource("", "gram", ResourceNature::Durable, [true; 4]);
    assert_eq!(
        world.register_resource(nameless),
        Err(RegistrationError::EmptyResourceName)
    );
    assert_eq!(world.resource(""), None);

    let unitless = resource("blorp", "", ResourceNature::Durable, [true; 4]);
    assert_eq!(
        world.register_resource(unitless),
        Err(RegistrationError::EmptyUnit("blorp".to_string()))
    );
    assert_eq!(world.resource("blorp"), None);

    let twin = resource("gloop", "litre", ResourceNature::Durable, [false; 4]);
    assert_eq!(
        world.register_resource(twin),
        Err(RegistrationError::DuplicateResourceName(
            "gloop".to_string()
        ))
    );
    assert_eq!(world.resource("gloop"), Some(&gloop));

    // A resource may share a name with an entity type.
    world
        .register_type(EntityType {
            name: "Zorp".to_string(),
            version: 1,
            properties: vec![],
        })
        .unwrap();
    let zorp = resource("Zorp", "gram", ResourceNature::Consumable, [true; 4]);
    assert_eq!(world.register_resource(zorp.clone()), Ok(()));
    assert_eq!(world.resource("Zorp"), Some(&zorp));
}

fn info(kind: &str, tick: u64) -> TransactionInfo {
    TransactionInfo {
        kind: kind.to_string(),
        tick,
        source: None,
        related: vec![],
        causes: vec![],
    }
}

fn zorp_type() -> EntityType {
    EntityType {
        name: "Zorp".to_string(),
        version: 1,
        properties: vec![],
    }
}

#[test]
fn add_and_remove_change_stocks_and_are_recorded_in_order() {
    let mut world = World::new();
    world.register_type(zorp_type()).unwrap();
    let gloop = resource("gloop", "gram", ResourceNature::Consumable, [true; 4]);
    world.register_resource(gloop).unwrap();

    let mut tx = world.begin(info("spawn", 1)).unwrap();
    let a = tx.create_entity("Zorp", &[]).unwrap();
    let b = tx.create_entity("Zorp", &[]).unwrap();
    assert_eq!(tx.stock(a, "gloop"), Ok(0));
    tx.commit().unwrap();

    // A resource registered after the entities exist starts at zero for them too.
    let wibble = resource("wibble", "hour", ResourceNature::Renewable, [false; 4]);
    world.register_resource(wibble).unwrap();
    assert_eq!(world.stock(a, "wibble"), Ok(0));
    assert_eq!(
        world.stock_flow("wibble"),
        Ok(StockFlow {
            inflows: 0,
            outflows: 0
        })
    );

    let mut tx = world.begin(info("work", 1)).unwrap();
    let c = tx.create_entity("Zorp", &[]).unwrap();
    tx.add(a, "gloop", 10).unwrap();
    tx.add(b, "gloop", 4).unwrap();
    assert_eq!(tx.stock(a, "gloop"), Ok(10));
    tx.remove(a, "gloop", 3).unwrap();
    assert_eq!(tx.stock(a, "gloop"), Ok(7));
    tx.add(c, "wibble", 5).unwrap();
    tx.remove(a, "gloop", 7).unwrap();
    assert_eq!(tx.stock(a, "gloop"), Ok(0));
    assert_eq!(tx.stock(b, "gloop"), Ok(4));
    assert_eq!(
        tx.stock_flow("gloop"),
        Ok(StockFlow {
            inflows: 14,
            outflows: 10
        })
    );
    tx.commit().unwrap();

    let added = |entity, resource: &str, amount| Change::Added {
        entity,
        resource: resource.to_string(),
        amount,
    };
    let removed = |entity, resource: &str, amount| Change::Removed {
        entity,
        resource: resource.to_string(),
        amount,
    };
    assert_eq!(
        world.events().last().unwrap().changes,
        vec![
            Change::Created { entity: c },
            added(a, "gloop", 10),
            added(b, "gloop", 4),
            removed(a, "gloop", 3),
            added(c, "wibble", 5),
            removed(a, "gloop", 7),
        ]
    );
    assert_eq!(world.stock(a, "gloop"), Ok(0));
    assert_eq!(world.stock(b, "gloop"), Ok(4));
    assert_eq!(world.stock(c, "wibble"), Ok(5));
    assert_eq!(
        world.stock_flow("gloop"),
        Ok(StockFlow {
            inflows: 14,
            outflows: 10
        })
    );
    assert_eq!(
        world.stock_flow("wibble"),
        Ok(StockFlow {
            inflows: 5,
            outflows: 0
        })
    );

    // Stock of an ended entity can still be read.
    let mut tx = world.begin(info("wind up", 1)).unwrap();
    tx.remove(b, "gloop", 4).unwrap();
    tx.set_status(b, Status::Ended).unwrap();
    tx.commit().unwrap();
    assert_eq!(world.stock(b, "gloop"), Ok(0));

    assert_eq!(
        world.stock(a, "nope"),
        Err(ResourceError::UnknownResource("nope".to_string()))
    );
    assert_eq!(
        world.stock_flow("nope"),
        Err(ResourceError::UnknownResource("nope".to_string()))
    );
    let mut other = World::new();
    other.register_type(zorp_type()).unwrap();
    let mut tx = other.begin(info("spawn", 1)).unwrap();
    let ids: Vec<_> = (0..5)
        .map(|_| tx.create_entity("Zorp", &[]).unwrap())
        .collect();
    tx.commit().unwrap();
    assert_eq!(
        world.stock(ids[4], "gloop"),
        Err(ResourceError::UnknownEntity(ids[4]))
    );
}

#[test]
fn refused_add_and_remove_change_nothing_and_block_the_commit() {
    let mut world = World::new();
    world.register_type(zorp_type()).unwrap();
    for name in ["gloop", "bulk"] {
        let r = resource(name, "gram", ResourceNature::Consumable, [true; 4]);
        world.register_resource(r).unwrap();
    }
    let mut tx = world.begin(info("spawn", 1)).unwrap();
    let [a, z, ended, archived] = [(); 4].map(|_| tx.create_entity("Zorp", &[]).unwrap());
    tx.add(a, "gloop", 5).unwrap();
    tx.set_status(ended, Status::Ended).unwrap();
    tx.set_status(archived, Status::Ended).unwrap();
    tx.set_status(archived, Status::Archived).unwrap();
    tx.commit().unwrap();
    let mut other = World::new();
    other.register_type(zorp_type()).unwrap();
    let mut tx = other.begin(info("spawn", 1)).unwrap();
    let ids: Vec<_> = (0..9)
        .map(|_| tx.create_entity("Zorp", &[]).unwrap())
        .collect();
    tx.commit().unwrap();
    let unknown = ids[8];

    let apply = |tx: &mut Transaction, add: bool, e, r: &str, n| match add {
        true => tx.add(e, r, n),
        false => tx.remove(e, r, n),
    };
    let flow = StockFlow {
        inflows: 5,
        outflows: 0,
    };
    let mut cases = vec![
        (
            a,
            "nope",
            1,
            ResourceError::UnknownResource("nope".to_string()),
        ),
        (unknown, "gloop", 1, ResourceError::UnknownEntity(unknown)),
        (ended, "gloop", 1, ResourceError::EntityClosed(ended)),
        (archived, "gloop", 1, ResourceError::EntityClosed(archived)),
    ];
    for n in [0, -1, i64::MIN] {
        cases.push((a, "gloop", n, ResourceError::AmountNotPositive(n)));
    }
    for add in [true, false] {
        for (e, r, n, err) in &cases {
            let mut tx = world.begin(info("bad", 1)).unwrap();
            assert_eq!(
                apply(&mut tx, add, *e, r, *n),
                Err(err.clone()),
                "{add} {r} {n}"
            );
            assert_eq!(tx.stock(a, "gloop"), Ok(5));
            assert_eq!(tx.stock_flow("gloop"), Ok(flow.clone()));
            assert_eq!(
                tx.commit(),
                Err(TransactionError::ResourceRefused(err.clone()))
            );
            assert_eq!(world.stock(a, "gloop"), Ok(5));
            assert_eq!(world.stock_flow("gloop"), Ok(flow.clone()));
        }
    }

    // Removing more than is held, including from an empty stock.
    for (e, held, needed) in [(a, 5, 6), (z, 0, 1)] {
        let err = ResourceError::NotEnough {
            entity: e,
            resource: "gloop".to_string(),
            held,
            needed,
        };
        let mut tx = world.begin(info("bad", 1)).unwrap();
        assert_eq!(tx.remove(e, "gloop", needed), Err(err.clone()));
        assert_eq!(tx.stock(e, "gloop"), Ok(held));
        assert_eq!(tx.commit(), Err(TransactionError::ResourceRefused(err)));
        assert_eq!(world.stock(e, "gloop"), Ok(held));
        assert_eq!(world.stock_flow("gloop"), Ok(flow.clone()));
    }

    // Total inflows may not pass the i64 limit, even after the stock has left.
    let over = || ResourceError::Overflow("bulk".to_string());
    let mut tx = world.begin(info("big", 1)).unwrap();
    tx.add(a, "bulk", i64::MAX).unwrap();
    tx.commit().unwrap();
    for leave in [false, true] {
        if leave {
            let mut tx = world.begin(info("leave", 1)).unwrap();
            tx.remove(a, "bulk", i64::MAX).unwrap();
            tx.commit().unwrap();
        }
        let mut tx = world.begin(info("bad", 1)).unwrap();
        assert_eq!(tx.add(z, "bulk", 1), Err(over()));
        assert_eq!(tx.stock(z, "bulk"), Ok(0));
        assert_eq!(tx.commit(), Err(TransactionError::ResourceRefused(over())));
        assert_eq!(world.stock(z, "bulk"), Ok(0));
        let outflows = if leave { i64::MAX } else { 0 };
        assert_eq!(
            world.stock_flow("bulk"),
            Ok(StockFlow {
                inflows: i64::MAX,
                outflows
            })
        );
    }

    // The first refusal, of either kind, decides the error; a later success does not unblock.
    let mut tx = world.begin(info("mixed", 1)).unwrap();
    let first = tx.set_status(a, Status::Created).unwrap_err();
    assert_eq!(
        tx.add(a, "nope", 1).unwrap_err(),
        ResourceError::UnknownResource("nope".to_string())
    );
    tx.add(a, "gloop", 1).unwrap();
    assert_eq!(tx.commit(), Err(TransactionError::Refused(first)));
    let mut tx = world.begin(info("mixed", 1)).unwrap();
    let bad = ResourceError::UnknownResource("nope".to_string());
    assert_eq!(tx.add(a, "nope", 1), Err(bad.clone()));
    tx.set_status(a, Status::Created).unwrap_err();
    tx.set_status(a, Status::Active).unwrap();
    tx.add(a, "gloop", 1).unwrap();
    assert_eq!(tx.commit(), Err(TransactionError::ResourceRefused(bad)));
    assert_eq!(world.stock(a, "gloop"), Ok(5));
    assert_eq!(world.status(a), Ok(Status::Created));
}

#[test]
fn transfer_moves_stock_conserving_totals_and_refusals_change_nothing() {
    let mut world = World::new();
    world.register_type(zorp_type()).unwrap();
    for (name, transferable) in [("gloop", true), ("bulk", true), ("rock", false)] {
        let r = resource(
            name,
            "gram",
            ResourceNature::Durable,
            [true, true, transferable, false],
        );
        world.register_resource(r).unwrap();
    }
    let mut tx = world.begin(info("spawn", 1)).unwrap();
    let [a, b, ended, archived] = [(); 4].map(|_| tx.create_entity("Zorp", &[]).unwrap());
    tx.add(a, "gloop", 5).unwrap();
    tx.add(b, "rock", 3).unwrap();
    tx.set_status(ended, Status::Ended).unwrap();
    tx.set_status(archived, Status::Ended).unwrap();
    tx.set_status(archived, Status::Archived).unwrap();
    tx.commit().unwrap();
    let flow = StockFlow {
        inflows: 5,
        outflows: 0,
    };

    // Partial and whole transfers, one to an entity created in the same transaction.
    let mut tx = world.begin(info("gift", 1)).unwrap();
    tx.transfer(a, b, "gloop", 2).unwrap();
    assert_eq!((tx.stock(a, "gloop"), tx.stock(b, "gloop")), (Ok(3), Ok(2)));
    let c = tx.create_entity("Zorp", &[]).unwrap();
    tx.transfer(a, c, "gloop", 3).unwrap();
    assert_eq!((tx.stock(a, "gloop"), tx.stock(c, "gloop")), (Ok(0), Ok(3)));
    tx.commit().unwrap();
    let moved = |from, to, amount| Change::Transferred {
        from,
        to,
        resource: "gloop".to_string(),
        amount,
    };
    assert_eq!(
        world.events().last().unwrap().changes,
        vec![
            moved(a, b, 2),
            Change::Created { entity: c },
            moved(a, c, 3)
        ]
    );
    let stocks = |w: &World| [a, b, c].map(|e| w.stock(e, "gloop").unwrap());
    assert_eq!(stocks(&world), [0, 2, 3]);
    assert_eq!(world.stock_flow("gloop"), Ok(flow.clone()));

    // At the i64 limit.
    let mut tx = world.begin(info("big", 1)).unwrap();
    tx.add(a, "bulk", i64::MAX).unwrap();
    tx.transfer(a, b, "bulk", i64::MAX).unwrap();
    tx.commit().unwrap();
    assert_eq!(
        (world.stock(a, "bulk"), world.stock(b, "bulk")),
        (Ok(0), Ok(i64::MAX))
    );
    assert_eq!(
        world.stock_flow("bulk"),
        Ok(StockFlow {
            inflows: i64::MAX,
            outflows: 0
        })
    );

    // Dropped and refused transactions restore both sides, and forget entities they created.
    for refuse in [false, true] {
        let mut tx = world.begin(info("undo", 1)).unwrap();
        let d = tx.create_entity("Zorp", &[]).unwrap();
        tx.transfer(b, d, "gloop", 2).unwrap();
        tx.transfer(d, c, "gloop", 1).unwrap();
        assert_eq!((tx.stock(b, "gloop"), tx.stock(d, "gloop")), (Ok(0), Ok(1)));
        if refuse {
            tx.transfer(b, d, "gloop", 1).unwrap_err();
            assert!(tx.commit().is_err());
        } else {
            drop(tx);
        }
        assert_eq!(
            world.stock(d, "gloop"),
            Err(ResourceError::UnknownEntity(d))
        );
        assert_eq!(stocks(&world), [0, 2, 3]);
        assert_eq!(world.stock_flow("gloop"), Ok(flow.clone()));
    }

    // Each refusal: exact error, nothing changed, the commit refused.
    let mut other = World::new();
    other.register_type(zorp_type()).unwrap();
    let mut tx = other.begin(info("spawn", 1)).unwrap();
    let ids: Vec<_> = (0..9)
        .map(|_| tx.create_entity("Zorp", &[]).unwrap())
        .collect();
    tx.commit().unwrap();
    let unknown = ids[8];
    let not_enough = ResourceError::NotEnough {
        entity: b,
        resource: "gloop".to_string(),
        held: 2,
        needed: 3,
    };
    let mut cases = vec![
        (
            b,
            c,
            "nope",
            1,
            ResourceError::UnknownResource("nope".to_string()),
        ),
        (b, b, "gloop", 1, ResourceError::SameEntity(b)),
        (b, c, "gloop", 3, not_enough),
        (
            b,
            c,
            "rock",
            1,
            ResourceError::NotTransferable("rock".to_string()),
        ),
    ];
    for bad in [unknown, ended, archived] {
        let err = |e| match e == unknown {
            true => ResourceError::UnknownEntity(e),
            false => ResourceError::EntityClosed(e),
        };
        cases.push((bad, c, "gloop", 1, err(bad)));
        cases.push((b, bad, "gloop", 1, err(bad)));
    }
    for n in [0, -1, i64::MIN] {
        cases.push((b, c, "gloop", n, ResourceError::AmountNotPositive(n)));
    }
    for (from, to, r, n, err) in cases {
        let mut tx = world.begin(info("bad", 1)).unwrap();
        assert_eq!(tx.transfer(from, to, r, n), Err(err.clone()), "{r} {n}");
        assert_eq!(stocks(&tx), [0, 2, 3]);
        assert_eq!(tx.commit(), Err(TransactionError::ResourceRefused(err)));
        assert_eq!(stocks(&world), [0, 2, 3]);
        assert_eq!(world.stock(b, "rock"), Ok(3));
        assert_eq!(world.stock_flow("gloop"), Ok(flow.clone()));
    }
}
