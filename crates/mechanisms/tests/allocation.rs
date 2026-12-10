//! Assigning labour, draining producers and replacing the allocation module.

use econlab_kernel::Value;
use econlab_mechanisms::{catalogue, village};
use econlab_model::{Category, ManifestError, Model, Setup};

mod common;
use common::{
    Installed, bakery, daily, finish, household, interface, interface_at, module, set_parameter,
    transfers, uses, village_of,
};

#[test]
fn labour_goes_to_producers_in_turn_and_the_good_is_drained_in_identifier_order() {
    // One hour makes one loaf. Households give 1 to 5 hours; producers get 9 and 6 loaves.
    let needs = [4, 4, 4, 2, 1];
    let mut groups: Vec<_> = needs
        .iter()
        .zip(1..)
        .map(|(need, hours)| household(*need, hours, 0))
        .collect();
    groups.extend([bakery(0), bakery(0)]);
    let mut manifest = village_of(groups);
    set_parameter(
        &mut manifest,
        "recipe",
        "labour_per_batch",
        Value::Integer(1),
    );
    set_parameter(&mut manifest, "recipe", "good_per_batch", Value::Integer(1));
    let mut model = Model::start(manifest, &catalogue()).unwrap();
    let ids: Vec<_> = model.world().entity_ids().collect();
    let (h, p) = (&ids[..5], &ids[5..]);
    model.step().unwrap();
    let events = model.take_events();
    let labour = "labour".to_string();
    let bread = "bread".to_string();
    // The 1st, 3rd and 5th households go to the first producer, the 2nd and 4th to the second.
    assert_eq!(
        transfers(&events, 1, "assign"),
        [
            (h[0], p[0], labour.clone(), 1),
            (h[1], p[1], labour.clone(), 2),
            (h[2], p[0], labour.clone(), 3),
            (h[3], p[1], labour.clone(), 4),
            (h[4], p[0], labour, 5),
        ]
    );
    // The first producer's 9 loaves cover two households and 1 of the third's 4; the second
    // producer's 6 cover the rest.
    assert_eq!(
        transfers(&events, 1, "allocate"),
        [
            (p[0], h[0], bread.clone(), 4),
            (p[0], h[1], bread.clone(), 4),
            (p[0], h[2], bread.clone(), 1),
            (p[1], h[2], bread.clone(), 3),
            (p[1], h[3], bread.clone(), 2),
            (p[1], h[4], bread, 1),
        ]
    );
}

#[test]
fn listing_allocation_before_behavior_is_refused() {
    let mut manifest = village();
    manifest.modules.rotate_right(1);
    assert_eq!(manifest.modules[0].id, "administrative_allocation");
    let refused = Model::start(manifest, &catalogue()).err();
    assert_eq!(
        refused,
        Some(ManifestError::MissingInterface {
            module: "administrative_allocation".to_string(),
            interface: interface_at("household_demand", 2),
        })
    );
}

fn is_household(world: &econlab_kernel::World, id: econlab_kernel::EntityId) -> bool {
    world.property(id, "need").is_ok()
}

// Gives all labour to the first bakery and all bread to the first household.
fn install_free_for_all(setup: &mut Setup<'_>) -> Installed {
    setup.add_process(daily("labour", "planning", |tick| {
        let ids: Vec<_> = tick.entity_ids().collect();
        let baker = *ids.iter().find(|id| !is_household(tick, **id)).unwrap();
        let households: Vec<_> = ids
            .into_iter()
            .filter(|id| is_household(tick, *id))
            .collect();
        let mut tx = tick.begin("assign", None, &[], &[])?;
        for id in households {
            let held = tx.stock(id, "labour")?;
            if held > 0 {
                tx.transfer(id, baker, "labour", held)?;
            }
        }
        finish(tx)
    }));
    setup.add_process(daily("goods", "allocation", |tick| {
        let ids: Vec<_> = tick.entity_ids().collect();
        let first = *ids.iter().find(|id| is_household(tick, **id)).unwrap();
        let baker = *ids.iter().find(|id| !is_household(tick, **id)).unwrap();
        let held = tick.stock(baker, "bread")?;
        let mut tx = tick.begin("allocate", None, &[], &[])?;
        if held > 0 {
            tx.transfer(baker, first, "bread", held)?;
        }
        finish(tx)
    }));
    Ok(())
}

fn free_for_all() -> econlab_model::Module {
    module(
        "free_for_all",
        vec![Category::Allocation],
        vec![interface("allocation")],
        vec![interface_at("household_demand", 2)],
        install_free_for_all,
    )
}

#[test]
fn another_allocation_module_replaces_the_administrative_one_by_the_manifest_alone() {
    let mut manifest = village();
    let slot = manifest
        .modules
        .iter_mut()
        .find(|used| used.id == "administrative_allocation")
        .unwrap();
    *slot = uses("free_for_all");
    let mut modules = catalogue();
    modules.push(free_for_all());
    let mut model = Model::start(manifest, &modules).unwrap();
    let ids: Vec<_> = model.world().entity_ids().collect();
    for _ in 0..10 {
        model.step().unwrap();
    }
    let world = model.world();
    // Each day all 40 loaves go to the first household, which eats 3 of them.
    assert_eq!(world.stock(ids[0], "bread"), Ok(370));
    for household in &ids[1..10] {
        assert_eq!(world.stock(*household, "bread"), Ok(0));
        assert_eq!(world.property(*household, "unmet"), Ok(Value::Integer(3)));
    }
    assert_eq!(world.stock(ids[10], "bread"), Ok(0));
}

fn demand_stub(version: u32) -> econlab_model::Module {
    module(
        "demand_stub",
        vec![Category::Behavior],
        vec![interface_at("household_demand", version)],
        vec![],
        |_| Ok(()),
    )
}

/// The village with `subsistence` replaced by a stub providing `household_demand`.
fn start_with_stub(version: u32) -> Result<Model, ManifestError> {
    let mut manifest = village();
    let slot = manifest
        .modules
        .iter_mut()
        .find(|used| used.id == "subsistence")
        .unwrap();
    *slot = uses("demand_stub");
    let mut modules = catalogue();
    modules.push(demand_stub(version));
    Model::start(manifest, &modules)
}

#[test]
fn household_demand_is_version_two_so_a_version_one_provider_is_refused() {
    assert_eq!(
        start_with_stub(1).err(),
        Some(ManifestError::MissingInterface {
            module: "administrative_allocation".to_string(),
            interface: interface_at("household_demand", 2),
        })
    );
    assert!(start_with_stub(2).is_ok());

    let modules = catalogue();
    let found = |id: &str| modules.iter().find(|module| module.id == id).unwrap();
    assert_eq!(found("subsistence").version, 2);
    assert_eq!(
        found("subsistence").provides,
        [interface_at("household_demand", 2)]
    );
    assert_eq!(found("recipe").version, 1);
    assert_eq!(found("recipe").provides, [interface("production")]);
    assert_eq!(found("administrative_allocation").version, 2);
    assert_eq!(
        found("administrative_allocation").provides,
        [interface("allocation")]
    );
    assert_eq!(
        found("administrative_allocation").requires,
        [interface_at("household_demand", 2)]
    );

    let listed: Vec<_> = village()
        .modules
        .into_iter()
        .map(|used| (used.id, used.version))
        .collect();
    assert_eq!(
        listed,
        [
            ("subsistence".to_string(), 2),
            ("recipe".to_string(), 1),
            ("administrative_allocation".to_string(), 2),
        ]
    );
}
