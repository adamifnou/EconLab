use econlab_kernel::{
    Change, EntityType, RegistrationError, Resource, ResourceError, ResourceNature, Status,
    StockFlow, TransactionInfo, World,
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
