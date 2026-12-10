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
    entry(&mut world, "zeta").stocks.insert(a, 1234);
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
    entry(&mut world, "alpha").stocks.insert(b, 9);
    assert_eq!(world.check_stocks().unwrap_err().resource, "zeta");
    entry(&mut world, "zeta").stocks.insert(a, 7);
    assert_eq!(
        world.check_stocks(),
        Err(StockMismatch {
            resource: "alpha".to_string(),
            expected: 5,
            actual: 12
        })
    );
    entry(&mut world, "alpha").stocks.insert(b, 2);
    assert_eq!(world.check_stocks(), Ok(()));

    // Two holders of i64::MAX: the actual total is the i128 sum, with no overflow.
    entry(&mut world, "mid").stocks.insert(a, i64::MAX);
    entry(&mut world, "mid").stocks.insert(b, i64::MAX);
    assert_eq!(
        world.check_stocks(),
        Err(StockMismatch {
            resource: "mid".to_string(),
            expected: 4,
            actual: 2 * i64::MAX as i128
        })
    );
    entry(&mut world, "mid").stocks.insert(a, 4);
    entry(&mut world, "mid").stocks.remove(&b);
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
