//! Worlds for the module `accounting`.

use econlab_kernel::{EntityType, Property, Resource, ResourceNature, Status, Value, ValueType};
use econlab_mechanisms::{catalogue, village};
use econlab_model::{EntityGroup, Manifest, Module, Parameter};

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
    let mut lend = module("lend", vec![], vec![], vec![], |setup| {
        let Some(Value::Integer(principal)) = setup.parameter("principal").cloned() else {
            return Err("principal must be a whole number".into());
        };
        let no_debtor = matches!(setup.parameter("no_debtor"), Some(Value::Integer(1)));
        setup.add_process(daily("lend", "settlement", move |tick| {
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
                    (
                        "debtor",
                        if no_debtor {
                            Value::Null
                        } else {
                            Value::Reference(debtor)
                        },
                    ),
                    ("principal", Value::Integer(principal)),
                ],
            )?;
            tx.set_status(claim, Status::Active)?;
            super::finish(tx)
        }));
        Ok(())
    });
    lend.parameters = vec![
        Parameter {
            name: "no_debtor".to_string(),
            value_type: ValueType::Integer {
                min: Some(0),
                max: Some(1),
            },
            default: Some(Value::Integer(0)),
            unit: None,
            per_agent: false,
        },
        Parameter {
            name: "principal".to_string(),
            value_type: ValueType::Integer {
                min: None,
                max: None,
            },
            default: Some(Value::Integer(1000)),
            unit: None,
            per_agent: false,
        },
    ];
    lend
}

/// `fixed_money_world` with the `claim` type named to `accounting` and `lend` listed last.
pub fn lending_world(balances: &[i64]) -> (Manifest, Vec<Module>) {
    lending_world_of(balances, 1000)
}

/// The same, the claim written with this `principal` (the money moved is still 1,000).
pub fn lending_world_of(balances: &[i64], principal: i64) -> (Manifest, Vec<Module>) {
    lending_world_with(balances, principal, false)
}

/// The same, the claim written with no debtor if `no_debtor`.
pub fn lending_world_with(
    balances: &[i64],
    principal: i64,
    no_debtor: bool,
) -> (Manifest, Vec<Module>) {
    let mut manifest = fixed_money_world(balances);
    for (name, value) in &mut manifest.modules[1].parameters {
        if name == "claim" {
            *value = Value::String("claim".to_string());
        }
    }
    let mut used = uses("lend");
    used.parameters = vec![
        ("principal".to_string(), Value::Integer(principal)),
        (
            "no_debtor".to_string(),
            Value::Integer(i64::from(no_debtor)),
        ),
    ];
    manifest.modules.push(used);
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

/// Three households of 100, a firm holding 10 `capital`, then workers asking 3 (holding no
/// labour), 5 and 8 (each holding 8 hours if `labour_held`). `accounting` values capital at
/// 2 labour per unit.
pub fn capital_world(labour_held: bool) -> Manifest {
    let text = |value: &str| Value::String(value.to_string());
    let mut manifest = fixed_money_world(&[100, 100, 100]);
    manifest.initial.push(EntityGroup {
        stocks: vec![("capital".to_string(), 10)],
        ..holders("firm", 1, 0)
    });
    for (asked, hours) in [(3, 0), (5, 8), (8, 8)] {
        let hours = if labour_held { hours } else { 0 };
        manifest.initial.push(EntityGroup {
            entity_type: "worker".to_string(),
            count: 1,
            values: vec![("wage".to_string(), Value::Integer(asked).into())],
            stocks: if hours > 0 {
                vec![("labour".to_string(), hours)]
            } else {
                vec![]
            },
        });
    }
    manifest.entity_types.push(holder_type("firm"));
    manifest.entity_types.push(EntityType {
        name: "worker".to_string(),
        version: 1,
        properties: vec![Property {
            name: "wage".to_string(),
            value_type: ValueType::Integer {
                min: Some(0),
                max: None,
            },
            optional: false,
            default: Value::Integer(0).into(),
            unit: None,
            mutable: true,
        }],
    });
    for name in ["capital", "labour"] {
        manifest.resources.push(Resource {
            name: name.to_string(),
            unit: "unit".to_string(),
            nature: ResourceNature::Consumable,
            storable: true,
            transformable: true,
            transferable: true,
            location_dependent: false,
        });
    }
    for (name, value) in &mut manifest.modules[1].parameters {
        if name == "holder" {
            *value = text("household,firm");
        }
    }
    manifest.modules[1].parameters.extend([
        ("capital".to_string(), text("capital")),
        ("labour_per_capital".to_string(), Value::Integer(2)),
        ("worker".to_string(), text("worker")),
        ("wage".to_string(), text("wage")),
        ("labour".to_string(), text("labour")),
    ]);
    manifest.modules[1]
        .parameters
        .retain(|(name, value)| !(name == "capital" && *value == Value::Null));
    manifest
}

/// A test module: on tick 2 it ends the household at position `victim`, first handing all its
/// money to the first household in the same transaction (so `fixed_money` has no objection).
pub fn ender() -> Module {
    let mut ender = module("ender", vec![], vec![], vec![], |setup| {
        let Some(Value::Integer(victim)) = setup.parameter("victim").cloned() else {
            return Err("victim must be a whole number".into());
        };
        setup.add_process(daily("end", "settlement", move |tick| {
            if tick.number() != 2 {
                return Ok(());
            }
            let ids: Vec<_> = tick.entity_ids().collect();
            let (first, last) = (ids[0], ids[victim as usize]);
            let money = |tick: &econlab_kernel::Tick<'_>, id| match tick.property(id, "money") {
                Ok(Value::Integer(n)) => n,
                other => panic!("{other:?}"),
            };
            let (a, v) = (money(tick, first), money(tick, last));
            let mut tx = tick.begin("end", None, &[], &[])?;
            if v > 0 {
                tx.set_property(first, "money", Value::Integer(a + v))?;
                tx.set_property(last, "money", Value::Integer(0))?;
            }
            tx.set_status(last, Status::Ended)?;
            super::finish(tx)
        }));
        Ok(())
    });
    ender.parameters = vec![Parameter {
        name: "victim".to_string(),
        value_type: ValueType::Integer {
            min: Some(0),
            max: None,
        },
        default: None,
        unit: None,
        per_agent: false,
    }];
    ender
}

/// The lending world with a third household C (0 money) in which `ender` ends the household at
/// position `victim` on tick 2.
pub fn ending_world(victim: i64) -> (Manifest, Vec<Module>) {
    let (mut manifest, mut modules) = lending_world(&[1500, 200, 0]);
    let mut used = uses("ender");
    used.parameters = vec![("victim".to_string(), Value::Integer(victim))];
    manifest.modules.push(used);
    modules.push(ender());
    (manifest, modules)
}
