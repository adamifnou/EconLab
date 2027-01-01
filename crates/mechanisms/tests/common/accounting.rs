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

fn whole(name: &str) -> Property {
    Property {
        name: name.to_string(),
        value_type: ValueType::Integer {
            min: Some(0),
            max: None,
        },
        optional: false,
        default: Value::Integer(0).into(),
        unit: None,
        mutable: true,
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
            whole("arrears"),
            whole("rate_bp"),
            whole("accrued_since"),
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
        // The other whole numbers of the claim, 0 unless the manifest says.
        let extras: Vec<(&'static str, i64)> = ["arrears", "rate_bp", "accrued_since"]
            .into_iter()
            .map(|name| match setup.parameter(name) {
                Some(Value::Integer(n)) => (name, *n),
                _ => (name, 0),
            })
            .collect();
        let repay = match setup.parameter("repay") {
            Some(Value::Integer(n)) => *n,
            _ => 0,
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
            let mut values = vec![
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
            ];
            values.extend(extras.iter().map(|(name, n)| (*name, Value::Integer(*n))));
            let claim = tx.create_entity("claim", &values)?;
            tx.set_status(claim, Status::Active)?;
            super::finish(tx)?;
            if repay > 0 {
                // Later on the same tick the debtor repays part: money back, principal down.
                let (a, b) = (money(tick, creditor), money(tick, debtor));
                let mut tx = tick.begin("repay", None, &[], &[])?;
                tx.set_property(debtor, "money", Value::Integer(b - repay))?;
                tx.set_property(creditor, "money", Value::Integer(a + repay))?;
                tx.set_property(claim, "principal", Value::Integer(principal - repay))?;
                super::finish(tx)?;
            }
            Ok(())
        }));
        Ok(())
    });
    let extra = |name: &str| Parameter {
        name: name.to_string(),
        value_type: ValueType::Integer {
            min: Some(0),
            max: None,
        },
        default: Some(Value::Integer(0)),
        unit: None,
        per_agent: false,
    };
    lend.parameters = vec![
        extra("repay"),
        extra("arrears"),
        extra("rate_bp"),
        extra("accrued_since"),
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
    issuing_world(balances, 0)
}

/// The same, the bank issuing `amount` a day (shared among the households) from day 1.
pub fn issuing_world(balances: &[i64], amount: i64) -> Manifest {
    let text = |value: &str| Value::String(value.to_string());
    let groups = balances
        .iter()
        .map(|m| holders("household", 1, *m))
        .collect();
    let mut manifest = super::world_of(groups, super::policy("household", amount, "day"));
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
        // 2: on tick 2 the victim goes Inactive, on tick 3 Ended; otherwise Ended on tick 2.
        let two_steps = matches!(setup.parameter("steps"), Some(Value::Integer(2)));
        setup.add_process(daily("end", "settlement", move |tick| {
            let now = if two_steps && tick.number() == 3 {
                Status::Ended
            } else if tick.number() == 2 {
                if two_steps {
                    Status::Inactive
                } else {
                    Status::Ended
                }
            } else {
                return Ok(());
            };
            let ids: Vec<_> = tick.entity_ids().collect();
            let last = ids[victim as usize];
            // Its money goes to the first other entity that holds money (claims hold none).
            let heir = ids
                .iter()
                .copied()
                .find(|id| *id != last && tick.property(*id, "money").is_ok())
                .unwrap();
            let money = |tick: &econlab_kernel::Tick<'_>, id| match tick.property(id, "money") {
                Ok(Value::Integer(n)) => n,
                _ => 0,
            };
            let (a, v) = (money(tick, heir), money(tick, last));
            let mut tx = tick.begin("end", None, &[], &[])?;
            if v > 0 {
                tx.set_property(heir, "money", Value::Integer(a + v))?;
                tx.set_property(last, "money", Value::Integer(0))?;
            }
            tx.set_status(last, now)?;
            super::finish(tx)
        }));
        Ok(())
    });
    ender.parameters = vec![
        Parameter {
            name: "victim".to_string(),
            value_type: ValueType::Integer {
                min: Some(0),
                max: None,
            },
            default: None,
            unit: None,
            per_agent: false,
        },
        Parameter {
            name: "steps".to_string(),
            value_type: ValueType::Integer {
                min: Some(1),
                max: Some(2),
            },
            default: Some(Value::Integer(1)),
            unit: None,
            per_agent: false,
        },
    ];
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

/// `ending_world(1)` where the claim has these whole numbers (the rest are 0): `principal`,
/// `arrears`, `rate_bp`, `accrued_since`.
pub fn ending_world_of(claim: [i64; 4]) -> (Manifest, Vec<Module>) {
    let (mut manifest, modules) = ending_world(1);
    let used = manifest
        .modules
        .iter_mut()
        .find(|m| m.id == "lend")
        .unwrap();
    used.parameters = ["principal", "arrears", "rate_bp", "accrued_since"]
        .iter()
        .zip(claim)
        .map(|(name, n)| (name.to_string(), Value::Integer(n)))
        .collect();
    (manifest, modules)
}

/// A checkpoint whose body was edited, under a header with the right checksum (FNV-1a, 64
/// bits, as the checkpoint format says).
pub fn resealed(edited: &str) -> String {
    let (_, body) = edited.split_once('\n').unwrap();
    let hash = body.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |hash, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
    });
    format!("econlab-checkpoint 1 {hash:016x}\n{body}")
}

/// A test module: on tick 1 the first household pays the second 50 in a `wage` event, then the
/// second pays the first 30 in a `sale` event.
pub fn trade() -> Module {
    module("trade", vec![], vec![], vec![], |setup| {
        setup.add_process(daily("trade", "settlement", |tick| {
            if tick.number() != 1 {
                return Ok(());
            }
            let ids: Vec<_> = tick.entity_ids().collect();
            for (kind, from, to, amount) in [("wage", 0, 1, 50), ("sale", 1, 0, 30)] {
                let money = |tick: &econlab_kernel::Tick<'_>, id| match tick.property(id, "money") {
                    Ok(Value::Integer(n)) => n,
                    other => panic!("{other:?}"),
                };
                let (a, b) = (money(tick, ids[from]), money(tick, ids[to]));
                let mut tx = tick.begin(kind, None, &[], &[])?;
                tx.set_property(ids[from], "money", Value::Integer(a - amount))?;
                tx.set_property(ids[to], "money", Value::Integer(b + amount))?;
                super::finish(tx)?;
            }
            Ok(())
        }));
        Ok(())
    })
}

/// `fixed_money_world` with `trade` listed last.
pub fn trading_world(balances: &[i64]) -> (Manifest, Vec<Module>) {
    let mut manifest = fixed_money_world(balances);
    manifest.modules.push(uses("trade"));
    let mut modules = catalogue();
    modules.push(trade());
    (manifest, modules)
}

/// A test module: on tick 1 the worker at position 5 (asking 5 in `capital_world`) asks 6, in
/// one `ask` event. No money moves.
pub fn raise() -> Module {
    module("raise", vec![], vec![], vec![], |setup| {
        setup.add_process(daily("raise", "settlement", |tick| {
            if tick.number() == 1 {
                let worker = tick.entity_ids().nth(5).unwrap();
                let mut tx = tick.begin("ask", None, &[], &[])?;
                tx.set_property(worker, "wage", Value::Integer(6))?;
                super::finish(tx)?;
            }
            Ok(())
        }));
        Ok(())
    })
}

/// `capital_world(true)` with `raise` listed last.
pub fn raising_world() -> (Manifest, Vec<Module>) {
    let mut manifest = capital_world(true);
    manifest.modules.push(uses("raise"));
    let mut modules = catalogue();
    modules.push(raise());
    (manifest, modules)
}

/// The lending world where the debtor repays 400 later on tick 1 (principal 1,000 to 600).
pub fn repaying_world() -> (Manifest, Vec<Module>) {
    let (mut manifest, modules) = lending_world(&[1500, 200]);
    let used = manifest
        .modules
        .iter_mut()
        .find(|m| m.id == "lend")
        .unwrap();
    used.parameters
        .push(("repay".to_string(), Value::Integer(400)));
    (manifest, modules)
}

/// A test module: on tick 1 a new household is born holding 50 taken from the first, in a
/// `birth` event; then the first gives it 5 in a `gift` event.
pub fn birth() -> Module {
    module("birth", vec![], vec![], vec![], |setup| {
        setup.add_process(daily("birth", "settlement", |tick| {
            if tick.number() != 1 {
                return Ok(());
            }
            let first = tick.entity_ids().next().unwrap();
            let Ok(Value::Integer(a)) = tick.property(first, "money") else {
                panic!("no money");
            };
            let mut tx = tick.begin("birth", None, &[], &[])?;
            tx.set_property(first, "money", Value::Integer(a - 50))?;
            let newborn = tx.create_entity("household", &[("money", Value::Integer(50))])?;
            tx.set_status(newborn, Status::Active)?;
            super::finish(tx)?;
            let mut tx = tick.begin("gift", None, &[], &[])?;
            tx.set_property(first, "money", Value::Integer(a - 55))?;
            tx.set_property(newborn, "money", Value::Integer(55))?;
            super::finish(tx)
        }));
        Ok(())
    })
}

/// `fixed_money_world` with `birth` listed last.
pub fn birth_world(balances: &[i64]) -> (Manifest, Vec<Module>) {
    let mut manifest = fixed_money_world(balances);
    manifest.modules.push(uses("birth"));
    let mut modules = catalogue();
    modules.push(birth());
    (manifest, modules)
}

/// A test module: on tick 1 it raises the first household's money by 7 from nothing, in a
/// `gift` event.
pub fn mint() -> Module {
    module("mint", vec![], vec![], vec![], |setup| {
        setup.add_process(daily("mint", "settlement", |tick| {
            if tick.number() == 1 {
                let ids: Vec<_> = tick.entity_ids().collect();
                let first = ids
                    .into_iter()
                    .find(|id| tick.property(*id, "money").is_ok())
                    .unwrap();
                let Ok(Value::Integer(a)) = tick.property(first, "money") else {
                    panic!("no money");
                };
                let mut tx = tick.begin("gift", None, &[], &[])?;
                tx.set_property(first, "money", Value::Integer(a + 7))?;
                super::finish(tx)?;
            }
            Ok(())
        }));
        Ok(())
    })
}

/// `accounting` with no money module and no issuer, and `mint` creating money from nothing.
pub fn minting_world(balances: &[i64]) -> (Manifest, Vec<Module>) {
    let mut manifest = fixed_money_world(balances);
    manifest.modules.remove(0);
    manifest.modules.push(uses("mint"));
    let mut modules = catalogue();
    modules.push(mint());
    (manifest, modules)
}

/// A bank and three households of 100 with `accounting` (the bank as issuer) and `mint`, which
/// raises the first household by 7 from nothing on tick 1. There is no money module.
pub fn issuing_and_minting_world() -> (Manifest, Vec<Module>) {
    let mut manifest = issuing_world(&[100, 100, 100], 0);
    // No money module: the bank has issued nothing, so the money row is off by 300 from the
    // start, and `mint` breaks the `gift` flow as well.
    manifest.modules.remove(0);
    manifest.absent.push(econlab_model::Category::Institutions);
    manifest.modules.push(uses("mint"));
    let mut modules = catalogue();
    modules.push(mint());
    (manifest, modules)
}

/// `ending_world(victim)` where the victim goes Inactive on tick 2 and Ended on tick 3.
pub fn ending_in_two_steps_world(victim: i64) -> (Manifest, Vec<Module>) {
    let (mut manifest, modules) = ending_world(victim);
    let used = manifest
        .modules
        .iter_mut()
        .find(|m| m.id == "ender")
        .unwrap();
    used.parameters
        .push(("steps".to_string(), Value::Integer(2)));
    (manifest, modules)
}

/// A test module: on tick 3 it creates a claim of the first household on the third household.
pub fn late_lend() -> Module {
    module("late_lend", vec![], vec![], vec![], |setup| {
        setup.add_process(daily("late", "settlement", |tick| {
            if tick.number() == 3 {
                let ids: Vec<_> = tick.entity_ids().collect();
                let mut tx = tick.begin("lend", None, &[], &[])?;
                let claim = tx.create_entity(
                    "claim",
                    &[
                        ("creditor", Value::Reference(ids[0])),
                        ("debtor", Value::Reference(ids[2])),
                        ("principal", Value::Integer(10)),
                    ],
                )?;
                tx.set_status(claim, Status::Active)?;
                super::finish(tx)?;
            }
            Ok(())
        }));
        Ok(())
    })
}

/// `ending_world(2)` (C ends on tick 2), then a claim on the ended C is written on tick 3.
pub fn lending_to_the_ended_world() -> (Manifest, Vec<Module>) {
    let (mut manifest, mut modules) = ending_world(2);
    manifest.modules.push(uses("late_lend"));
    modules.push(late_lend());
    (manifest, modules)
}

/// A test module: on tick 2 the third household buys the claim (the fourth entity) from the
/// first for 1,000, in a `sell_claim` event: money one way, the creditor the other.
pub fn sell_claim() -> Module {
    module("sell_claim", vec![], vec![], vec![], |setup| {
        setup.add_process(daily("sell", "settlement", |tick| {
            if tick.number() == 2 {
                let ids: Vec<_> = tick.entity_ids().collect();
                let (seller, buyer, claim) = (ids[0], ids[2], ids[3]);
                let money = |tick: &econlab_kernel::Tick<'_>, id| match tick.property(id, "money") {
                    Ok(Value::Integer(n)) => n,
                    other => panic!("{other:?}"),
                };
                let (a, c) = (money(tick, seller), money(tick, buyer));
                let mut tx = tick.begin("sell_claim", None, &[], &[])?;
                tx.set_property(buyer, "money", Value::Integer(c - 1000))?;
                tx.set_property(seller, "money", Value::Integer(a + 1000))?;
                tx.set_property(claim, "creditor", Value::Reference(buyer))?;
                super::finish(tx)?;
            }
            Ok(())
        }));
        Ok(())
    })
}

/// The lending world with a third household C holding 1,000, who buys the claim on tick 2.
pub fn selling_world() -> (Manifest, Vec<Module>) {
    let (mut manifest, mut modules) = lending_world(&[1500, 200, 1000]);
    manifest.modules.push(uses("sell_claim"));
    modules.push(sell_claim());
    (manifest, modules)
}
