//! A village for the `mean_price` tests, shared by its test files.

use econlab_kernel::Value;
use econlab_model::{Category, Manifest, ModuleUse};

use super::expectations::whole;
use super::{bakery, household, set_parameter, village_of};

/// Two households and one bakery per price, running `mean_price` over all of them.
pub fn manifest_with_prices(prices: &[i64]) -> Manifest {
    let mut groups = vec![household(3, 0, 0), household(3, 0, 0)];
    for price in prices {
        let mut seller = bakery(0);
        seller
            .values
            .push(("price".to_string(), Value::Integer(*price).into()));
        groups.push(seller);
    }
    let mut manifest = village_of(groups);
    for (entity, property) in [("household", "mean"), ("bakery", "price")] {
        manifest
            .entity_types
            .iter_mut()
            .find(|e| e.name == entity)
            .unwrap()
            .properties
            .push(whole(property, None));
    }
    manifest
        .absent
        .retain(|category| *category != Category::Information);
    manifest.modules.push(ModuleUse {
        id: "mean_price".to_string(),
        version: 1,
        parameters: vec![],
    });
    for (name, value) in [
        ("agent", "household"),
        ("seller", "bakery"),
        ("price", "price"),
        ("mean", "mean"),
        ("every", "day"),
    ] {
        set_parameter(
            &mut manifest,
            "mean_price",
            name,
            Value::String(value.to_string()),
        );
    }
    manifest
}
