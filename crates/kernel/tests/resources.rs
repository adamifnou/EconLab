use econlab_kernel::{
    Change, EntityError, EntityId, EntityType, Event, RegistrationError, Resource, ResourceError,
    ResourceNature, Status, StockFlow, StockMismatch, Transaction, TransactionError,
    TransactionInfo, World,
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

#[test]
fn transform_turns_inputs_into_outputs_and_refusals_change_nothing() {
    let mut world = World::new();
    world.register_type(zorp_type()).unwrap();
    let names = ["flour", "labour", "bread", "seed", "rock", "glass", "bulk"];
    for name in names {
        let transformable = !["rock", "glass"].contains(&name);
        let r = resource(
            name,
            "gram",
            ResourceNature::Durable,
            [true, transformable, true, false],
        );
        world.register_resource(r).unwrap();
    }
    let mut tx = world.begin(info("spawn", 1)).unwrap();
    let [t, u, ended, archived] = [(); 4].map(|_| tx.create_entity("Zorp", &[]).unwrap());
    for (r, n) in [("flour", 10), ("labour", 6), ("seed", 5), ("rock", 2)] {
        tx.add(t, r, n).unwrap();
    }
    tx.add(u, "bulk", i64::MAX).unwrap();
    tx.set_status(ended, Status::Ended).unwrap();
    tx.set_status(archived, Status::Ended).unwrap();
    tx.set_status(archived, Status::Archived).unwrap();
    tx.commit().unwrap();
    let snap = |w: &World| {
        let all = |e| names.map(|r| w.stock(e, r).unwrap());
        (all(t), all(u), names.map(|r| w.stock_flow(r).unwrap()))
    };
    let flow = |w: &World, r| {
        let f = w.stock_flow(r).unwrap();
        (f.inflows, f.outflows)
    };
    let pairs = |list: &[(&str, i64)]| -> Vec<(String, i64)> {
        list.iter().map(|(r, n)| (r.to_string(), *n)).collect()
    };

    // 3 flour and 2 labour become 4 bread; the event keeps the order given.
    let mut tx = world.begin(info("bake", 1)).unwrap();
    tx.transform(t, &[("labour", 2), ("flour", 3)], &[("bread", 4)])
        .unwrap();
    tx.commit().unwrap();
    assert_eq!(
        world.events().last().unwrap().changes,
        vec![Change::Transformed {
            entity: t,
            inputs: pairs(&[("labour", 2), ("flour", 3)]),
            outputs: pairs(&[("bread", 4)]),
        }]
    );
    let held = |r| world.stock(t, r).unwrap();
    assert_eq!((held("flour"), held("labour"), held("bread")), (7, 4, 4));
    assert_eq!(
        (flow(&world, "flour"), flow(&world, "labour")),
        ((10, 3), (6, 2))
    );
    assert_eq!(flow(&world, "bread"), (4, 0));

    // A resource on both sides; and a non-transformable output is allowed.
    let mut tx = world.begin(info("sow", 1)).unwrap();
    tx.transform(t, &[("seed", 5)], &[("seed", 8)]).unwrap();
    tx.transform(t, &[("flour", 1)], &[("glass", 2)]).unwrap();
    tx.commit().unwrap();
    assert_eq!(
        (world.stock(t, "seed"), world.stock(t, "glass")),
        (Ok(8), Ok(2))
    );
    assert_eq!(flow(&world, "seed"), (13, 5));
    assert_eq!(flow(&world, "glass"), (2, 0));

    // A dropped transform restores everything, including an entity created in it.
    let before = snap(&world);
    let mut tx = world.begin(info("undo", 1)).unwrap();
    let d = tx.create_entity("Zorp", &[]).unwrap();
    tx.transform(t, &[("seed", 3)], &[("seed", 4), ("bread", 1)])
        .unwrap();
    tx.add(d, "flour", 2).unwrap();
    tx.transform(d, &[("flour", 2)], &[("bread", 2)]).unwrap();
    assert_eq!(tx.stock(d, "bread"), Ok(2));
    drop(tx);
    assert_eq!(snap(&world), before);
    assert_eq!(
        world.stock(d, "bread"),
        Err(ResourceError::UnknownEntity(d))
    );

    // Each refusal: exact error, nothing changed anywhere, the commit refused.
    let mut other = World::new();
    other.register_type(zorp_type()).unwrap();
    let mut tx = other.begin(info("spawn", 1)).unwrap();
    let ids: Vec<_> = (0..9)
        .map(|_| tx.create_entity("Zorp", &[]).unwrap())
        .collect();
    tx.commit().unwrap();
    let unknown = ids[8];
    let dup = |r: &str| ResourceError::DuplicateResource(r.to_string());
    let no = || ResourceError::UnknownResource("nope".to_string());
    let one = [("flour", 1)];
    let make = [("bread", 1)];
    let mut cases = vec![
        (t, vec![], make.to_vec(), ResourceError::NoInputs),
        (t, one.to_vec(), vec![], ResourceError::NoOutputs),
        (
            t,
            vec![("flour", 1), ("flour", 1)],
            make.to_vec(),
            dup("flour"),
        ),
        (
            t,
            one.to_vec(),
            vec![("bread", 1), ("bread", 1)],
            dup("bread"),
        ),
        (
            t,
            vec![("rock", 1)],
            make.to_vec(),
            ResourceError::NotTransformable("rock".to_string()),
        ),
        (
            t,
            vec![("flour", 1), ("labour", 5)],
            make.to_vec(),
            ResourceError::NotEnough {
                entity: t,
                resource: "labour".to_string(),
                held: 4,
                needed: 5,
            },
        ),
        (
            t,
            vec![("seed", 9)],
            vec![("seed", 20)],
            ResourceError::NotEnough {
                entity: t,
                resource: "seed".to_string(),
                held: 8,
                needed: 9,
            },
        ),
        (t, one.to_vec(), vec![("bread", 1), ("nope", 1)], no()),
        (
            t,
            one.to_vec(),
            vec![("bread", 1), ("bulk", 1)],
            ResourceError::Overflow("bulk".to_string()),
        ),
        (t, vec![("nope", 1)], make.to_vec(), no()),
    ];
    for n in [0, -1] {
        let err = ResourceError::AmountNotPositive(n);
        cases.push((t, vec![("flour", n)], make.to_vec(), err.clone()));
        cases.push((t, one.to_vec(), vec![("bread", n)], err));
    }
    for bad in [unknown, ended, archived] {
        let err = match bad == unknown {
            true => ResourceError::UnknownEntity(bad),
            false => ResourceError::EntityClosed(bad),
        };
        cases.push((bad, one.to_vec(), make.to_vec(), err));
    }
    let before = snap(&world);
    for (e, inputs, outputs, err) in cases {
        let mut tx = world.begin(info("bad", 1)).unwrap();
        assert_eq!(
            tx.transform(e, &inputs, &outputs),
            Err(err.clone()),
            "{inputs:?} {outputs:?}"
        );
        assert_eq!(snap(&tx), before);
        assert_eq!(tx.commit(), Err(TransactionError::ResourceRefused(err)));
        assert_eq!(snap(&world), before);
    }
}

#[test]
fn an_entity_holding_stock_cannot_end_until_the_stock_leaves() {
    let mut world = World::new();
    world.register_type(zorp_type()).unwrap();
    // Registration order differs from alphabetical order and from the order stock is added.
    for name in ["zeta", "alpha", "mid"] {
        let r = resource(name, "gram", ResourceNature::Durable, [true; 4]);
        world.register_resource(r).unwrap();
    }
    let mut tx = world.begin(info("spawn", 1)).unwrap();
    let [created, active, inactive, sink, g] =
        [(); 5].map(|_| tx.create_entity("Zorp", &[]).unwrap());
    for e in [created, active, inactive] {
        for r in ["mid", "alpha", "zeta"] {
            tx.add(e, r, 1).unwrap();
        }
    }
    // Moving to Active and Inactive while holding stock is fine.
    tx.set_status(active, Status::Active).unwrap();
    tx.set_status(inactive, Status::Active).unwrap();
    tx.set_status(inactive, Status::Inactive).unwrap();
    tx.commit().unwrap();
    let state = |w: &World, e| {
        (
            w.status(e).unwrap(),
            ["zeta", "alpha", "mid"].map(|r| w.stock(e, r).unwrap()),
        )
    };
    assert_eq!(state(&world, active).0, Status::Active);
    assert_eq!(state(&world, inactive).0, Status::Inactive);

    // Ending is refused, naming the first held resource in registration order.
    for e in [created, active, inactive] {
        let before = state(&world, e);
        let err = EntityError::HoldsStock {
            entity: e,
            resource: "zeta".to_string(),
        };
        let mut tx = world.begin(info("end", 1)).unwrap();
        assert_eq!(tx.set_status(e, Status::Ended), Err(err.clone()));
        assert_eq!(state(&tx, e), before);
        assert_eq!(tx.commit(), Err(TransactionError::Refused(err)));
        assert_eq!(state(&world, e), before);
    }

    // Stock added earlier in the same transaction blocks too.
    let mut tx = world.begin(info("end", 1)).unwrap();
    tx.add(g, "mid", 1).unwrap();
    let err = EntityError::HoldsStock {
        entity: g,
        resource: "mid".to_string(),
    };
    assert_eq!(tx.set_status(g, Status::Ended), Err(err));
    drop(tx);
    assert_eq!(state(&world, g), (Status::Created, [0; 3]));

    // Removing, transferring, or both, in the same transaction lets the entity end.
    let mut tx = world.begin(info("setup", 1)).unwrap();
    let [h1, h2, h3] = [(); 3].map(|_| tx.create_entity("Zorp", &[]).unwrap());
    for e in [h1, h2, h3] {
        tx.add(e, "mid", 2).unwrap();
        tx.add(e, "alpha", 3).unwrap();
    }
    tx.commit().unwrap();
    let mut tx = world.begin(info("wind up", 1)).unwrap();
    for r in ["mid", "alpha"] {
        tx.remove(h1, r, tx.stock(h1, r).unwrap()).unwrap();
        tx.transfer(h2, sink, r, tx.stock(h2, r).unwrap()).unwrap();
    }
    tx.remove(h3, "alpha", 3).unwrap();
    tx.transfer(h3, sink, "mid", 2).unwrap();
    // Another entity's stock does not block.
    for e in [h1, h2, h3] {
        tx.set_status(e, Status::Ended).unwrap();
    }
    tx.commit().unwrap();
    for e in [h1, h2, h3] {
        assert_eq!(state(&world, e), (Status::Ended, [0; 3]));
    }
    assert_eq!(state(&world, sink).1, [0, 3, 4]);

    // Rolling back "remove, then end" restores status and stock.
    let before = state(&world, created);
    let mut tx = world.begin(info("undo", 1)).unwrap();
    for r in ["mid", "alpha", "zeta"] {
        tx.remove(created, r, 1).unwrap();
    }
    tx.set_status(created, Status::Ended).unwrap();
    assert_eq!(state(&tx, created), (Status::Ended, [0; 3]));
    drop(tx);
    assert_eq!(state(&world, created), before);
}

#[test]
fn non_storable_stock_blocks_a_later_tick_until_expire_commits() {
    let mut world = World::new();
    world.register_type(zorp_type()).unwrap();
    // Registration order differs from alphabetical order: zinc comes before alpha.
    let names = ["zinc", "keep", "alpha", "bank"];
    for name in names {
        let storable = name == "keep" || name == "bank";
        let r = resource(
            name,
            "gram",
            ResourceNature::Consumable,
            [storable, true, true, false],
        );
        world.register_resource(r).unwrap();
    }
    let mut tx = world.begin(info("spawn", 1)).unwrap();
    let [e1, e2, e3] = [(); 3].map(|_| tx.create_entity("Zorp", &[]).unwrap());
    for (e, r, n) in [
        (e3, "alpha", 4),
        (e2, "zinc", 2),
        (e3, "zinc", 3),
        (e1, "alpha", 1),
        (e2, "keep", 7),
        (e1, "bank", 5),
    ] {
        tx.add(e, r, n).unwrap();
    }
    tx.commit().unwrap();
    let snap = |w: &World| {
        let stocks = [e1, e2, e3].map(|e| names.map(|r| w.stock(e, r).unwrap()));
        (stocks, names.map(|r| w.stock_flow(r).unwrap()))
    };
    let begin = |w: &mut World, tick| w.begin(info("t", tick)).err();
    let unexpired = |r: &str| Some(TransactionError::Unexpired(r.to_string()));

    // Stock that is not storable blocks a later tick, naming the first one in registration order.
    assert_eq!(begin(&mut world, 2), unexpired("zinc"));
    assert_eq!(begin(&mut world, 1), None);

    // A dropped expire restores stocks, flows and the block.
    let before = snap(&world);
    let mut tx = world.begin(info("expire", 1)).unwrap();
    tx.expire();
    assert_eq!(tx.stock(e2, "zinc"), Ok(0));
    drop(tx);
    assert_eq!(snap(&world), before);
    assert_eq!(begin(&mut world, 2), unexpired("zinc"));

    // Expire records one change per stock removed, and leaves storable stock alone.
    let mut tx = world.begin(info("expire", 1)).unwrap();
    tx.expire();
    tx.commit().unwrap();
    let expired = |entity, resource: &str, amount| Change::Expired {
        entity,
        resource: resource.to_string(),
        amount,
    };
    assert_eq!(
        world.events().last().unwrap().changes,
        vec![
            expired(e2, "zinc", 2),
            expired(e3, "zinc", 3),
            expired(e1, "alpha", 1),
            expired(e3, "alpha", 4)
        ]
    );
    let flows = |w: &World| names.map(|r| w.stock_flow(r).unwrap());
    let flow = |inflows, outflows| StockFlow { inflows, outflows };
    assert_eq!(
        flows(&world),
        [flow(5, 5), flow(7, 0), flow(5, 5), flow(5, 0)]
    );
    assert_eq!(snap(&world).0, [[0, 0, 0, 5], [0, 7, 0, 0], [0, 0, 0, 0]]);
    assert_eq!(begin(&mut world, 2), None);

    // Expire with nothing to expire records nothing.
    let mut tx = world.begin(info("expire", 2)).unwrap();
    tx.expire();
    assert_eq!(tx.commit(), Err(TransactionError::NothingToCommit));

    // Expire then add: the new stock blocks the next tick.
    let mut tx = world.begin(info("work", 2)).unwrap();
    tx.expire();
    tx.add(e1, "zinc", 2).unwrap();
    tx.commit().unwrap();
    assert_eq!(world.events().last().unwrap().changes.len(), 1);
    assert_eq!(begin(&mut world, 3), unexpired("zinc"));

    // Expire after a refused operation: the commit is still refused.
    let before = snap(&world);
    let mut tx = world.begin(info("work", 2)).unwrap();
    let bad = ResourceError::UnknownResource("nope".to_string());
    assert_eq!(tx.add(e1, "nope", 1), Err(bad.clone()));
    tx.expire();
    assert_eq!(tx.commit(), Err(TransactionError::ResourceRefused(bad)));
    assert_eq!(snap(&world), before);

    // Using the stock up unblocks the tick; a rolled-back addition does not block.
    let mut tx = world.begin(info("use", 2)).unwrap();
    tx.remove(e1, "zinc", 2).unwrap();
    tx.commit().unwrap();
    let mut tx = world.begin(info("work", 2)).unwrap();
    tx.add(e1, "alpha", 1).unwrap();
    drop(tx);
    assert_eq!(begin(&mut world, 3), None);

    // A transform that uses it all up unblocks too.
    let mut tx = world.begin(info("work", 2)).unwrap();
    tx.add(e2, "alpha", 3).unwrap();
    tx.commit().unwrap();
    assert_eq!(begin(&mut world, 3), unexpired("alpha"));
    let mut tx = world.begin(info("work", 2)).unwrap();
    tx.transform(e2, &[("alpha", 3)], &[("keep", 3)]).unwrap();
    tx.commit().unwrap();
    assert_eq!(begin(&mut world, 3), None);
}

#[test]
fn every_error_has_a_message_that_says_why() {
    let mut world = World::new();
    world.register_type(zorp_type()).unwrap();
    let mut tx = world.begin(info("spawn", 1)).unwrap();
    let e: EntityId = tx.create_entity("Zorp", &[]).unwrap();
    tx.commit().unwrap();
    let g = || "gloop".to_string();
    let errors: Vec<(Box<dyn std::error::Error>, Vec<&str>)> = vec![
        (Box::new(RegistrationError::EmptyResourceName), vec![]),
        (
            Box::new(RegistrationError::DuplicateResourceName(g())),
            vec!["gloop"],
        ),
        (Box::new(RegistrationError::EmptyUnit(g())), vec!["gloop"]),
        (Box::new(ResourceError::UnknownResource(g())), vec!["gloop"]),
        (Box::new(ResourceError::UnknownEntity(e)), vec![]),
        (Box::new(ResourceError::EntityClosed(e)), vec![]),
        (
            Box::new(ResourceError::AmountNotPositive(-4711)),
            vec!["-4711"],
        ),
        (
            Box::new(ResourceError::NotEnough {
                entity: e,
                resource: g(),
                held: 7351,
                needed: 9462,
            }),
            vec!["gloop", "7351", "9462"],
        ),
        (Box::new(ResourceError::SameEntity(e)), vec![]),
        (Box::new(ResourceError::NotTransferable(g())), vec!["gloop"]),
        (
            Box::new(ResourceError::NotTransformable(g())),
            vec!["gloop"],
        ),
        (Box::new(ResourceError::NoInputs), vec![]),
        (Box::new(ResourceError::NoOutputs), vec![]),
        (
            Box::new(ResourceError::DuplicateResource(g())),
            vec!["gloop"],
        ),
        (Box::new(ResourceError::Overflow(g())), vec!["gloop"]),
        (
            Box::new(EntityError::HoldsStock {
                entity: e,
                resource: g(),
            }),
            vec!["gloop"],
        ),
        (
            Box::new(TransactionError::ResourceRefused(
                ResourceError::UnknownResource(g()),
            )),
            vec!["gloop"],
        ),
        (Box::new(TransactionError::Unexpired(g())), vec!["gloop"]),
        (
            Box::new(StockMismatch {
                resource: g(),
                expected: 7351,
                actual: 9462,
            }),
            vec!["gloop", "7351", "9462"],
        ),
    ];
    for (error, needles) in errors {
        let message = error.to_string();
        assert!(
            !message.is_empty() && message != format!("{error:?}"),
            "{error:?}"
        );
        assert!(
            needles.iter().all(|n| message.contains(n)),
            "{error:?}: {message}"
        );
    }
}

const NAMES: [&str; 4] = ["wheat", "oil", "labour", "gem"];

#[derive(Clone)]
struct Model {
    ids: Vec<EntityId>,
    alive: Vec<bool>,
    stock: Vec<[i64; 4]>,
    inflow: [i64; 4],
    outflow: [i64; 4],
}

/// A few hundred mixed transactions, checked against an independent model after each one.
fn long_run() -> (Vec<i64>, Vec<StockFlow>, Vec<Event>) {
    let mut world = World::new();
    world.register_type(zorp_type()).unwrap();
    for name in NAMES {
        let flags = [name != "labour", name != "gem", true, false];
        world
            .register_resource(resource(name, "gram", ResourceNature::Durable, flags))
            .unwrap();
    }
    let mut seed = 12345u64;
    let mut next = |n: usize| {
        seed = seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        ((seed >> 33) % n as u64) as usize
    };
    let mut tx = world.begin(info("spawn", 1)).unwrap();
    let ids = [(); 2].map(|_| tx.create_entity("Zorp", &[]).unwrap());
    tx.commit().unwrap();
    let mut m = Model {
        ids: ids.to_vec(),
        alive: vec![true; 2],
        stock: vec![[0; 4]; 2],
        inflow: [0; 4],
        outflow: [0; 4],
    };
    // Committed operations 0..7 (create, add, remove, transfer, transform, expire, end), refusals, drops.
    let (mut seen, mut tick) = ([0; 9], 1);
    for n in 0..400 {
        if n % 25 == 24 {
            let mut tx = world.begin(info("expire", tick)).unwrap();
            tx.expire();
            let has = m.stock.iter().any(|s| s[2] > 0);
            assert_eq!(tx.commit().is_ok(), has);
            for s in &mut m.stock {
                m.outflow[2] += s[2];
                s[2] = 0;
            }
            seen[5] += has as usize;
            tick += 1;
        }
        let mut tx = world.begin(info("t", tick)).unwrap();
        let (mut p, mut refused, mut changed, mut used) = (m.clone(), false, false, [false; 7]);
        for _ in 0..1 + next(4) {
            let (op, len) = (next(7), p.ids.len());
            let (i, j, a, b) = (next(len), next(len), next(4), next(4));
            let (x, y) = (1 + next(6) as i64, 1 + next(6) as i64);
            let (id, id2) = (p.ids[i], p.ids[j]);
            let (want, ok) = match op {
                0 => {
                    p.ids.push(tx.create_entity("Zorp", &[]).unwrap());
                    p.alive.push(true);
                    p.stock.push([0; 4]);
                    (true, true)
                }
                1 => {
                    let ok = tx.add(id, NAMES[a], x).is_ok();
                    if ok {
                        p.stock[i][a] += x;
                        p.inflow[a] += x;
                    }
                    (p.alive[i], ok)
                }
                2 => {
                    let want = p.alive[i] && p.stock[i][a] >= x;
                    let ok = tx.remove(id, NAMES[a], x).is_ok();
                    if ok {
                        p.stock[i][a] -= x;
                        p.outflow[a] += x;
                    }
                    (want, ok)
                }
                3 => {
                    let want = p.alive[i] && p.alive[j] && i != j && p.stock[i][a] >= x;
                    let ok = tx.transfer(id, id2, NAMES[a], x).is_ok();
                    if ok {
                        p.stock[i][a] -= x;
                        p.stock[j][a] += x;
                    }
                    (want, ok)
                }
                4 => {
                    let want = p.alive[i] && a != 3 && p.stock[i][a] >= x;
                    let ok = tx.transform(id, &[(NAMES[a], x)], &[(NAMES[b], y)]).is_ok();
                    if ok {
                        p.stock[i][a] -= x;
                        p.outflow[a] += x;
                        p.stock[i][b] += y;
                        p.inflow[b] += y;
                    }
                    (want, ok)
                }
                5 => {
                    let has = p.stock.iter().any(|s| s[2] > 0);
                    tx.expire();
                    for s in &mut p.stock {
                        p.outflow[2] += s[2];
                        s[2] = 0;
                    }
                    (has, has)
                }
                _ => {
                    let want = p.alive[i] && p.stock[i] == [0; 4];
                    let ok = tx.set_status(id, Status::Ended).is_ok();
                    p.alive[i] &= !ok;
                    (want, ok)
                }
            };
            assert_eq!(ok, want, "transaction {n}, operation {op}");
            (changed, refused, used[op]) =
                (changed | ok, refused | (!ok && op != 5), used[op] | ok);
        }
        seen[7] += refused as usize;
        if next(10) < 7 {
            assert_eq!(tx.commit().is_ok(), !refused && changed, "transaction {n}");
            if !refused && changed {
                m = p;
                (0..7).for_each(|k| seen[k] += used[k] as usize);
            }
        } else {
            drop(tx);
            seen[8] += 1;
        }
        for r in 0..4 {
            let f = world.stock_flow(NAMES[r]).unwrap();
            assert_eq!(
                (f.inflows, f.outflows),
                (m.inflow[r], m.outflow[r]),
                "transaction {n}"
            );
            let mut sum = 0;
            for (k, id) in m.ids.iter().enumerate() {
                let held = world.stock(*id, NAMES[r]).unwrap();
                assert!(held >= 0 && held == m.stock[k][r], "transaction {n}");
                sum += held;
            }
            assert_eq!(sum, f.inflows - f.outflows);
        }
        assert!(world.check_stocks().is_ok());
    }
    assert!(seen.iter().all(|&k| k > 0), "{seen:?}");
    let stocks = m
        .ids
        .iter()
        .flat_map(|e| NAMES.map(|r| world.stock(*e, r).unwrap()))
        .collect();
    (
        stocks,
        NAMES.map(|r| world.stock_flow(r).unwrap()).to_vec(),
        world.events().to_vec(),
    )
}

#[test]
fn a_long_mixed_sequence_matches_an_independent_model_and_repeats_exactly() {
    assert_eq!(long_run(), long_run());
}
