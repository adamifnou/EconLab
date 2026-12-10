//! Helpers shared by the test files; each file uses only some of them.
#![allow(dead_code)]

use econlab_kernel::Value;
use econlab_mechanisms::village;
use econlab_model::{EntityGroup, Manifest};

/// The village with one household per entry of `needs` (offering no labour), then the bakery
/// holding `bread`. Entities are created households first, bakery last.
pub fn village_with(needs: &[i64], bread: i64) -> Manifest {
    let mut manifest = village();
    let mut households: Vec<EntityGroup> = needs
        .iter()
        .map(|need| EntityGroup {
            entity_type: "household".to_string(),
            count: 1,
            values: [("need", *need), ("hours", 0), ("wanted", 0), ("unmet", 0)]
                .map(|(name, value)| (name.to_string(), Value::Integer(value)))
                .to_vec(),
            stocks: vec![],
        })
        .collect();
    let mut bakery = manifest.initial.pop().unwrap();
    bakery.stocks = if bread > 0 {
        vec![("bread".to_string(), bread)]
    } else {
        vec![]
    };
    households.push(bakery);
    manifest.initial = households;
    manifest
}
