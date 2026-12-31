//! Worlds for the module `accounting`.

use econlab_kernel::Value;
use econlab_mechanisms::{catalogue, village};
use econlab_model::Manifest;

use super::{ALL_CATEGORIES, holder_type, holders, uses};

/// `fixed_money` then `accounting` over `household` holders of `money`, no issuer, claim or
/// capital; the check runs in the manifest's last phase.
pub fn fixed_money_world(balances: &[i64]) -> Manifest {
    let text = |value: &str| Value::String(value.to_string());
    let base = village();
    let mut money = uses("fixed_money");
    money.parameters = vec![("property".to_string(), text("money"))];
    let mut accounting = uses("accounting");
    accounting.parameters = vec![
        ("property".to_string(), text("money")),
        ("holder".to_string(), text("household")),
        ("issuer".to_string(), Value::Null),
        ("claim".to_string(), Value::Null),
        ("capital".to_string(), Value::Null),
        ("phase".to_string(), text(base.phases.last().unwrap())),
    ];
    let used: Vec<_> = catalogue()
        .into_iter()
        .filter(|m| m.id == "fixed_money" || m.id == "accounting")
        .flat_map(|m| m.categories)
        .collect();
    Manifest {
        modules: vec![money, accounting],
        absent: ALL_CATEGORIES
            .into_iter()
            .filter(|category| !used.contains(category))
            .collect(),
        entity_types: vec![holder_type("household")],
        resources: vec![],
        initial: balances
            .iter()
            .map(|m| holders("household", 1, *m))
            .collect(),
        ..base
    }
}
