use econlab_kernel::{EntityType, RegistrationError, Resource, ResourceNature, World};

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
