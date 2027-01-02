//! Worlds for the module `bank`.

use econlab_kernel::{EntityType, Period, Property, Resource, ResourceNature, Value, ValueType};
use econlab_model::{EntityGroup, GroupValue, Manifest, Spread};

use super::{holder_type, holders, policy, uses, world_of};

fn property(name: &str, value_type: ValueType, optional: bool) -> Property {
    Property {
        name: name.to_string(),
        value_type,
        optional,
        default: if optional {
            Value::Null
        } else {
            Value::Integer(0)
        }
        .into(),
        unit: None,
        mutable: true,
    }
}

fn whole(name: &str) -> Property {
    let kind = ValueType::Integer {
        min: Some(0),
        max: None,
    };
    property(name, kind, false)
}

fn reference(name: &str) -> Property {
    property(name, ValueType::Reference, true)
}

fn text(value: &str) -> Value {
    Value::String(value.to_string())
}

/// The bank's type: the totals and an owner, and no `money`.
fn lender_type() -> EntityType {
    EntityType {
        name: "lender".to_string(),
        version: 1,
        properties: vec![whole("issued"), whole("destroyed"), reference("owner")],
    }
}

/// The bank's claims, with the properties of ADR 0015 (`pledged` waits for 123).
fn loan_type() -> EntityType {
    EntityType {
        name: "loan".to_string(),
        version: 1,
        properties: vec![
            reference("creditor"),
            reference("debtor"),
            whole("principal"),
            whole("rate_bp"),
            whole("accrued_since"),
            whole("remainder"),
            whole("arrears"),
        ],
    }
}

/// A firm: `money` and the whole number of hours it wants to hire.
fn firm_type() -> EntityType {
    let mut firm = holder_type("firm");
    firm.properties.push(whole("hiring"));
    firm
}

/// The parameters of `bank`, the ticket's test values: year 360, 1,200 bp, 800 bp capital
/// requirement, 1,000 minimum capital, 25% repaid, servicing every 30 ticks, 2,000 paid in.
pub fn bank_parameters() -> Vec<(String, Value)> {
    let whole = |name: &str, n: i64| (name.to_string(), Value::Integer(n));
    vec![
        ("money".to_string(), text("money")),
        ("bank".to_string(), text("lender")),
        ("claim".to_string(), text("loan")),
        ("borrower".to_string(), text("firm")),
        ("wants".to_string(), text("hiring")),
        whole("per", 100),
        whole("year", 360),
        whole("rate_bp", 1200),
        whole("capital_bp", 800),
        whole("minimum_capital", 1000),
        whole("repay_bp", 2500),
        whole("capital", 2000),
        ("every".to_string(), text("month")),
        ("lend_phase".to_string(), text("planning")),
        ("service_phase".to_string(), text("settlement")),
    ]
}

/// Entities in id order: the state issuer C (type `bank`, issued 5,000 at install), the owner H
/// (a `household` with 5,000), the bank B (type `lender`, totals 0, owned by H) and one firm F
/// with no money. `issued_money` names `bank,lender`, `accounting` the same and the `loan` type,
/// then `bank` with `bank_parameters()`.
pub fn bank_world() -> Manifest {
    let mut params = policy("household", 0, "day");
    for (name, value) in &mut params {
        if name == "issuer" {
            *value = text("bank,lender");
        }
    }
    let mut manifest = world_of(vec![holders("household", 1, 5000)], params);
    manifest.entity_types.push(lender_type());
    manifest.entity_types.push(loan_type());
    manifest.entity_types.push(firm_type());
    manifest.initial.push(EntityGroup {
        entity_type: "lender".to_string(),
        count: 1,
        values: vec![
            ("issued".to_string(), Value::Integer(0).into()),
            ("destroyed".to_string(), Value::Integer(0).into()),
            (
                "owner".to_string(),
                GroupValue::Spread(Spread {
                    entity_type: "household".to_string(),
                    first: 1,
                    over: 1,
                }),
            ),
        ],
        stocks: vec![],
    });
    manifest.initial.push(holders("firm", 1, 0));
    let mut accounting = uses("accounting");
    accounting.parameters = vec![
        ("property".to_string(), text("money")),
        ("holder".to_string(), text("household,firm")),
        ("issuer".to_string(), text("bank,lender")),
        ("claim".to_string(), text("loan")),
        ("bank".to_string(), text("lender")),
        ("capital".to_string(), Value::Null),
        ("phase".to_string(), text(manifest.phases.last().unwrap())),
    ];
    manifest.modules.push(accounting);
    manifest.calendar.periods.push(Period {
        name: "month".to_string(),
        ticks: 30,
    });
    let mut bank = uses("bank");
    bank.parameters = bank_parameters();
    manifest.modules.push(bank);
    manifest
}

/// The firm F starts with this `money` and `hiring`.
pub fn firm_wants(manifest: &mut Manifest, money: i64, hiring: i64) {
    let firm = manifest
        .initial
        .iter_mut()
        .find(|group| group.entity_type == "firm")
        .unwrap();
    firm.values = vec![
        ("money".to_string(), Value::Integer(money).into()),
        ("hiring".to_string(), Value::Integer(hiring).into()),
    ];
}

/// Four firms (ids 3 to 6). Each day their `hiring` follows a fixed pattern; on the day before a
/// servicing some are drained to H (so they fall into arrears) and some are handed 300 by H (so
/// they catch up).
pub fn churn() -> econlab_model::Module {
    super::module("churn", vec![], vec![], vec![], |setup| {
        setup.add_process(super::daily("churn", "demographics", |tick| {
            let t = tick.number() as i64;
            let ids: Vec<_> = tick.entity_ids().collect();
            let h = ids[1];
            let mut tx = tick.begin("churn", None, &[], &[])?;
            let money = |tx: &econlab_kernel::Transaction<'_>, id| match tx.property(id, "money") {
                Ok(Value::Integer(n)) => n,
                other => panic!("{other:?}"),
            };
            for k in 0..4i64 {
                let firm = ids[3 + k as usize];
                let hiring = ((t / 10 + k) % 5) * 4;
                if tx.property(firm, "hiring") != Ok(Value::Integer(hiring)) {
                    tx.set_property(firm, "hiring", Value::Integer(hiring))?;
                }
                if t % 30 == 29 {
                    let (from, to, amount) = match (t / 30 + k) % 3 {
                        0 => (firm, h, (money(&tx, firm) - 3).max(0)),
                        1 => (h, firm, money(&tx, h).min(300)),
                        _ => continue,
                    };
                    let (a, b) = (money(&tx, from), money(&tx, to));
                    tx.set_property(from, "money", Value::Integer(a - amount))?;
                    tx.set_property(to, "money", Value::Integer(b + amount))?;
                }
            }
            super::finish(tx)
        }));
        Ok(())
    })
}

/// A resource the banks may take as collateral: storable, or not.
fn resource(name: &str, storable: bool) -> Resource {
    Resource {
        name: name.to_string(),
        unit: "unit".to_string(),
        nature: ResourceNature::Consumable,
        storable,
        transformable: true,
        transferable: true,
        location_dependent: false,
    }
}

/// `bank_world()` with collateral (ticket 123): the claim type gains `pledged`, a `worker` type
/// with a `wage` is declared, `capital` (storable) and `idea` (not storable) are resources, and
/// `bank` is given `collateral` `capital`, `ltv_bp` 5,000, `worker`, `wage` and
/// `labour_per_capital` 40.
pub fn collateral_world() -> Manifest {
    let mut manifest = bank_world();
    manifest
        .entity_types
        .iter_mut()
        .find(|entity| entity.name == "loan")
        .unwrap()
        .properties
        .push(whole("pledged"));
    manifest.entity_types.push(EntityType {
        name: "worker".to_string(),
        version: 1,
        properties: vec![whole("wage")],
    });
    manifest.resources.push(resource("capital", true));
    manifest.resources.push(resource("idea", false));
    let bank = manifest.modules.iter_mut().find(|m| m.id == "bank");
    bank.unwrap().parameters.extend([
        ("collateral".to_string(), text("capital")),
        ("ltv_bp".to_string(), Value::Integer(5000)),
        ("worker".to_string(), text("worker")),
        ("wage".to_string(), text("wage")),
        ("labour_per_capital".to_string(), Value::Integer(40)),
    ]);
    manifest
}

/// One `worker` for each wage, in order (ids after the firm's), asking that wage.
pub fn workers_asking(manifest: &mut Manifest, wages: &[i64]) {
    for wage in wages {
        manifest.initial.push(EntityGroup {
            entity_type: "worker".to_string(),
            count: 1,
            values: vec![("wage".to_string(), Value::Integer(*wage).into())],
            stocks: vec![],
        });
    }
}

/// The firm F starts holding `units` of `resource`.
pub fn firm_holds(manifest: &mut Manifest, resource: &str, units: i64) {
    let firm = manifest
        .initial
        .iter_mut()
        .find(|group| group.entity_type == "firm")
        .unwrap();
    firm.stocks.push((resource.to_string(), units));
}

/// `collateral_world()` with `business` over the firm: the household H is the owner and the
/// heir, a `state` (one entity, created last) is the recipient, and a firm with less money than
/// `close_below` closes in `settlement`. The firm F's `owner` is H; `labour` and `bread` are
/// declared. The catalogue must be given `allocation_stub()`. Firms get their `hiring` from `business` as well as from the test plans.
pub fn business_over_the_bank(close_below: i64) -> Manifest {
    use econlab_model::Category;
    let mut manifest = collateral_world();
    manifest
        .absent
        .retain(|category| *category != Category::Production && *category != Category::Ownership);
    manifest.resources.push(resource("labour", true));
    manifest.resources.push(resource("bread", true));
    let firm = manifest
        .entity_types
        .iter_mut()
        .find(|entity| entity.name == "firm")
        .unwrap();
    firm.properties.push(reference("owner"));
    manifest.entity_types.push(EntityType {
        name: "state".to_string(),
        version: 1,
        properties: vec![whole("money")],
    });
    let owned = manifest
        .initial
        .iter_mut()
        .find(|group| group.entity_type == "firm")
        .unwrap();
    owned.values.push((
        "owner".to_string(),
        GroupValue::Spread(Spread {
            entity_type: "household".to_string(),
            first: 0,
            over: 1,
        }),
    ));
    manifest.initial.push(holders("state", 1, 0));
    let accounting = manifest.modules.iter_mut().find(|m| m.id == "accounting");
    for (name, held) in &mut accounting.unwrap().parameters {
        if name == "holder" {
            *held = text("household,firm,state");
        }
    }
    let text = |name: &str, value: &str| (name.to_string(), text(value));
    let whole = |name: &str, n: i64| (name.to_string(), Value::Integer(n));
    let mut business = uses("business");
    business.parameters = vec![
        text("producer", "firm"),
        text("owner", "household"),
        text("recipient", "state"),
        text("labour", "labour"),
        text("good", "bread"),
        text("capital", "capital"),
        text("money", "money"),
        whole("hours_per_capital", 8),
        whole("labour_per_capital", 40),
        whole("invest", 25),
        whole("wear", 0),
        whole("keep_per_hour", 1),
        whole("close_below", close_below),
        whole("stake", 1),
        whole("founding", 0),
        text("every", "day"),
    ];
    let mut recipe = uses("recipe");
    recipe.parameters = vec![
        text("producer", "firm"),
        text("labour", "labour"),
        text("good", "bread"),
        whole("labour_per_batch", 2),
        whole("good_per_batch", 1),
    ];
    manifest.modules.push(uses("allocation_stub"));
    manifest.modules.push(recipe);
    manifest.modules.push(business);
    manifest
}

/// A test module that provides `allocation` and does nothing (`business` requires it).
pub fn allocation_stub() -> econlab_model::Module {
    super::module(
        "allocation_stub",
        vec![],
        vec![super::interface("allocation")],
        vec![],
        |_| Ok(()),
    )
}

/// The firm type gains a whole `asked` (0 by default), the firm F starts with `asked` at
/// `initial`, and `bank` is given `asked`. Call it after `firm_wants`, which replaces F's values.
pub fn with_asked(manifest: &mut Manifest, initial: i64) {
    manifest
        .entity_types
        .iter_mut()
        .find(|entity| entity.name == "firm")
        .unwrap()
        .properties
        .push(whole("asked"));
    manifest
        .initial
        .iter_mut()
        .find(|group| group.entity_type == "firm")
        .unwrap()
        .values
        .push(("asked".to_string(), Value::Integer(initial).into()));
    let bank = manifest.modules.iter_mut().find(|m| m.id == "bank");
    bank.unwrap()
        .parameters
        .push(("asked".to_string(), text("asked")));
}
