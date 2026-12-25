//! A one-household village for the `planned_spending` tests, shared by its test files.

use econlab_kernel::{Period, Value};
use econlab_model::{Category, Manifest, ModuleUse};

use super::expectations::whole;
use super::{ALL_CATEGORIES, household, set_parameter, village_of};

/// One household with money `m` and mean price `p`, running `planned_spending` at the start of a
/// 7-tick week; the village's own modules (so no `subsistence`) are left out.
pub fn manifest_with(m: i64, p: i64, alpha: (i64, i64)) -> Manifest {
    let mut agent = household(0, 0, 0);
    for (name, value) in [("money", m), ("price", p)] {
        agent
            .values
            .push((name.to_string(), Value::Integer(value).into()));
    }
    let mut manifest = village_of(vec![agent]);
    manifest.modules.clear();
    manifest.calendar.periods.push(Period {
        name: "week".to_string(),
        ticks: 7,
    });
    manifest
        .entity_types
        .iter_mut()
        .find(|entity| entity.name == "household")
        .unwrap()
        .properties
        .extend(["money", "price", "plan", "unpriced"].map(|name| whole(name, None)));
    manifest.absent = ALL_CATEGORIES
        .into_iter()
        .filter(|category| *category != Category::Behavior)
        .collect();
    manifest.modules.push(ModuleUse {
        id: "planned_spending".to_string(),
        version: 1,
        parameters: vec![],
    });
    for (name, value) in [
        ("agent", Value::String("household".to_string())),
        ("money", Value::String("money".to_string())),
        ("price", Value::String("price".to_string())),
        ("plan", Value::String("plan".to_string())),
        ("unpriced", Value::String("unpriced".to_string())),
        ("every", Value::String("week".to_string())),
        ("at", Value::String("start".to_string())),
        ("alpha_num", Value::Integer(alpha.0)),
        ("alpha_den", Value::Integer(alpha.1)),
        ("price_unit", Value::Integer(1000)),
        ("plan_unit", Value::Integer(1000)),
    ] {
        set_parameter(&mut manifest, "planned_spending", name, value);
    }
    manifest
}
