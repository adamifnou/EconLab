//! Worlds for the module `accounting`.

use econlab_kernel::{EntityType, Property, Status, Value, ValueType};
use econlab_mechanisms::{catalogue, village};
use econlab_model::{Manifest, Module};

use super::{ALL_CATEGORIES, daily, holder_type, holders, module, uses};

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

/// A `claim` type: references `creditor` and `debtor`, and a `principal` that may go below 0 so
/// that the claims invariant, not the type, has to refuse it.
fn claim_type() -> EntityType {
    let reference = |name: &str| Property {
        name: name.to_string(),
        value_type: ValueType::Reference,
        optional: true,
        default: Value::Null.into(),
        unit: None,
        mutable: true,
    };
    EntityType {
        name: "claim".to_string(),
        version: 1,
        properties: vec![
            reference("creditor"),
            reference("debtor"),
            Property {
                name: "principal".to_string(),
                value_type: ValueType::Integer {
                    min: None,
                    max: None,
                },
                optional: false,
                default: Value::Integer(0).into(),
                unit: None,
                mutable: true,
            },
        ],
    }
}

/// A test module: on tick 1 the first household lends the second 1,000, creating a claim
/// entity and moving the money in one transaction.
pub fn lend() -> Module {
    module("lend", vec![], vec![], vec![], |setup| {
        setup.add_process(daily("lend", "settlement", |tick| {
            if tick.number() != 1 {
                return Ok(());
            }
            let ids: Vec<_> = tick.entity_ids().collect();
            let (creditor, debtor) = (ids[0], ids[1]);
            let money = |tick: &econlab_kernel::Tick<'_>, id| match tick.property(id, "money") {
                Ok(Value::Integer(n)) => n,
                other => panic!("{other:?}"),
            };
            let (a, b) = (money(tick, creditor), money(tick, debtor));
            let mut tx = tick.begin("lend", None, &[], &[])?;
            tx.set_property(creditor, "money", Value::Integer(a - 1000))?;
            tx.set_property(debtor, "money", Value::Integer(b + 1000))?;
            let claim = tx.create_entity(
                "claim",
                &[
                    ("creditor", Value::Reference(creditor)),
                    ("debtor", Value::Reference(debtor)),
                    ("principal", Value::Integer(1000)),
                ],
            )?;
            tx.set_status(claim, Status::Active)?;
            super::finish(tx)
        }));
        Ok(())
    })
}

/// `fixed_money_world` with the `claim` type named to `accounting` and `lend` listed last.
pub fn lending_world(balances: &[i64]) -> (Manifest, Vec<Module>) {
    let mut manifest = fixed_money_world(balances);
    for (name, value) in &mut manifest.modules[1].parameters {
        if name == "claim" {
            *value = Value::String("claim".to_string());
        }
    }
    manifest.modules.push(uses("lend"));
    manifest.entity_types.push(claim_type());
    let mut modules = catalogue();
    modules.push(lend());
    (manifest, modules)
}

/// `issued_money` over a bank and `balances` (households), then `accounting` naming the bank
/// as issuer. Nothing is issued after the start.
pub fn issued_world(balances: &[i64]) -> Manifest {
    let text = |value: &str| Value::String(value.to_string());
    let groups = balances
        .iter()
        .map(|m| holders("household", 1, *m))
        .collect();
    let mut manifest = super::world_of(groups, super::policy("household", 0, "day"));
    let mut accounting = uses("accounting");
    accounting.parameters = vec![
        ("property".to_string(), text("money")),
        ("holder".to_string(), text("household")),
        ("issuer".to_string(), text("bank")),
        ("claim".to_string(), Value::Null),
        ("capital".to_string(), Value::Null),
        ("phase".to_string(), text(manifest.phases.last().unwrap())),
    ];
    manifest.modules.push(accounting);
    manifest
}
