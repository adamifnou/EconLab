//! The Lengnick (2013) docking inputs: `docs/docking/lengnick-2013/ic1.json` starts at paper
//! size in the state protocol section 6.1 (IC-1) gives, in the scales of section 8.1.

use std::collections::BTreeSet;

use econlab_kernel::{EntityId, Value};
use econlab_mechanisms::catalogue;
use econlab_model::{Manifest, Model};

const UNIT: i64 = 1_000_000_000;
const GOOD: i64 = 1_000;
const HOUSEHOLDS: usize = 1_000;
const FIRMS: usize = 100;

#[test]
fn ic1_manifest_loads_at_paper_size_and_starts_in_the_protocol_state() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/docking/lengnick-2013/ic1.json"
    );
    let text = std::fs::read_to_string(path).expect("ic1.json exists");
    let manifest = Manifest::from_text(&text).expect("manifest file");
    let model = Model::start(manifest, &catalogue()).expect("ic1 starts");
    let world = model.world();
    let whole = |id: EntityId, name: &str| match world.property(id, name) {
        Ok(Value::Integer(n)) => n,
        other => panic!("{name} of {id:?}: {other:?}"),
    };

    let households: Vec<EntityId> = world.living("household").collect();
    let firms: Vec<EntityId> = world.living("firm").collect();
    assert_eq!(households.len(), HOUSEHOLDS);
    assert_eq!(firms.len(), FIRMS);

    let mut workers = vec![0; FIRMS];
    for &h in &households {
        assert_eq!(whole(h, "money"), 100 * UNIT);
        assert_eq!(whole(h, "reservation_wage"), 60 * UNIT);
        assert_eq!(world.property(h, "jobless"), Ok(Value::Boolean(false)));
        let Ok(Value::Reference(employer)) = world.property(h, "employer") else {
            panic!("{h:?} is not employed");
        };
        workers[firms.iter().position(|f| *f == employer).expect("a firm")] += 1;
    }
    assert_eq!(workers, vec![10; FIRMS]);

    for &f in &firms {
        assert_eq!(whole(f, "wage"), 60 * UNIT);
        assert_eq!(whole(f, "price"), 1_000_000);
        assert_eq!(world.stock(f, "good"), Ok(360 * GOOD));
        assert_eq!(whole(f, "d_old"), 600 * GOOD);
        assert_eq!(whole(f, "money"), 60 * UNIT);
        assert_eq!(whole(f, "employees"), 10);
    }

    let mut sellers: Vec<BTreeSet<EntityId>> = vec![BTreeSet::new(); HOUSEHOLDS];
    let mut links = 0;
    for link in world.living("link") {
        let (Ok(Value::Reference(buyer)), Ok(Value::Reference(seller))) = (
            world.property(link, "buyer"),
            world.property(link, "seller"),
        ) else {
            panic!("{link:?} lacks a buyer or a seller");
        };
        assert!(firms.contains(&seller), "{link:?} sells to a non-firm");
        let at = households
            .iter()
            .position(|h| *h == buyer)
            .expect("household");
        assert!(
            sellers[at].insert(seller),
            "{buyer:?} links {seller:?} twice"
        );
        links += 1;
    }
    assert_eq!(links, 7 * HOUSEHOLDS);
    assert!(sellers.iter().all(|s| s.len() == 7));

    let money: i64 = households
        .iter()
        .chain(&firms)
        .map(|id| whole(*id, "money"))
        .sum();
    assert_eq!(money, 106_000 * UNIT);
}
