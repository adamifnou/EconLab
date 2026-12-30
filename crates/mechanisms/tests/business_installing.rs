//! `business` refuses to install when what it uses is missing or wrong (ticket 16, Scope 4).

use econlab_kernel::{EntityType, Property, Value, ValueType};
use econlab_model::{Manifest, ManifestError, Model};

mod common;
use common::business::{Bakery, Plan, business_manifest};
use common::{adjusting_manifest, market_modules, set_parameter};

type Change = Box<dyn Fn(&mut Manifest)>;

fn text(name: &str) -> Value {
    Value::String(name.to_string())
}

fn base() -> Manifest {
    let plan = Plan {
        hours_per_capital: 2,
        labour_per_capital: 2,
        invest: 25,
    };
    business_manifest(
        &plan,
        &Bakery {
            money: 0,
            bread: 0,
            capital: 0,
        },
    )
}

fn property<'a>(manifest: &'a mut Manifest, entity_type: &str, name: &str) -> &'a mut Property {
    manifest
        .entity_types
        .iter_mut()
        .find(|known| known.name == entity_type)
        .unwrap()
        .properties
        .iter_mut()
        .find(|known| known.name == name)
        .unwrap()
}

/// Edits one property of the bakery, which `posted_prices` is told to leave alone by `hiring`
/// being null, so that no other module is the refuser.
fn bakery(name: &'static str, edit: fn(&mut Property)) -> Change {
    Box::new(move |m| {
        set_parameter(m, "posted_prices", "hiring", Value::Null);
        edit(property(m, "bakery", name));
    })
}

/// A type that is not the household, to own businesses, with the properties given.
fn investor(properties: Vec<Property>) -> Change {
    Box::new(move |m| {
        m.entity_types.push(EntityType {
            name: "investor".to_string(),
            version: 1,
            properties: properties.clone(),
        });
        set_parameter(m, "business", "owner", text("investor"));
    })
}

fn money_as(value_type: ValueType, optional: bool, mutable: bool) -> Property {
    let default = match value_type {
        ValueType::String => Value::String(String::new()),
        _ => Value::Integer(0),
    };
    Property {
        name: "money".to_string(),
        value_type,
        optional,
        default: default.into(),
        unit: None,
        mutable,
    }
}

fn whole(min: Option<i64>) -> ValueType {
    ValueType::Integer { min, max: None }
}

/// What came of installing, if it went wrong against what was expected.
fn problem(module: &str, manifest: Manifest, words: &[&str]) -> Option<String> {
    match Model::start(manifest, &market_modules()) {
        Err(ManifestError::Install {
            module: refuser,
            reason,
        }) => {
            if refuser != module {
                return Some(format!("refused by {refuser}: {reason}"));
            }
            let lacking: Vec<_> = words.iter().filter(|w| !reason.contains(**w)).collect();
            (!lacking.is_empty()).then(|| format!("{reason:?} lacks {lacking:?}"))
        }
        Err(other) => Some(format!("expected an install refusal, got {other:?}")),
        Ok(_) => Some("installed".to_string()),
    }
}

#[test]
fn it_refuses_a_type_resource_period_or_property_that_is_missing_or_wrong() {
    let mut cases: Vec<(String, Change, Vec<&str>)> = vec![];
    let mut refuse = |label: &str, change: Change, words: &[&'static str]| {
        cases.push((label.to_string(), change, words.to_vec()));
    };
    let param = |name: &'static str, with: &'static str| -> Change {
        Box::new(move |m| set_parameter(m, "business", name, text(with)))
    };
    // Unknown types and resources.
    for name in [
        "producer",
        "owner",
        "recipient",
        "labour",
        "good",
        "capital",
    ] {
        refuse(
            &format!("{name} unknown"),
            param(name, "nowhere"),
            &["nowhere"],
        );
    }
    refuse(
        "money property unknown",
        param("money", "nomoney"),
        &["nomoney"],
    );
    refuse(
        "every not a period",
        param("every", "fortnight"),
        &["fortnight"],
    );
    // Two the same.
    refuse(
        "producer is the owner",
        param("producer", "household"),
        &["household"],
    );
    refuse(
        "owner is the recipient",
        param("owner", "state"),
        &["state"],
    );
    refuse(
        "recipient is the producer",
        param("recipient", "bakery"),
        &["bakery"],
    );
    refuse("good is the labour", param("good", "labour"), &["labour"]);
    refuse("capital is the good", param("capital", "bread"), &["bread"]);
    refuse(
        "capital is the labour",
        param("capital", "labour"),
        &["labour"],
    );
    // The capital's form.
    refuse(
        "capital not storable",
        Box::new(|m| {
            m.resources
                .iter_mut()
                .find(|r| r.name == "capital")
                .unwrap()
                .storable = false
        }),
        &["capital"],
    );
    refuse(
        "capital not transformable",
        Box::new(|m| {
            m.resources
                .iter_mut()
                .find(|r| r.name == "capital")
                .unwrap()
                .transformable = false;
        }),
        &["capital"],
    );
    refuse(
        "capital not transferable",
        Box::new(|m| {
            m.resources
                .iter_mut()
                .find(|r| r.name == "capital")
                .unwrap()
                .transferable = false;
        }),
        &["capital"],
    );
    // The producer's properties.
    refuse(
        "producer.owner missing",
        bakery("owner", |p| p.name = "boss".to_string()),
        &["owner"],
    );
    refuse(
        "producer.owner not a reference",
        bakery("owner", |p| {
            p.value_type = whole(None);
            p.default = Value::Null.into();
        }),
        &["owner"],
    );
    refuse(
        "producer.owner immutable",
        bakery("owner", |p| p.mutable = false),
        &["owner"],
    );
    refuse(
        "producer.hiring missing",
        bakery("hiring", |p| p.name = "hired".to_string()),
        &["hiring"],
    );
    refuse(
        "producer.hiring not a whole number",
        bakery("hiring", |p| {
            p.value_type = ValueType::String;
            p.default = Value::String(String::new()).into();
        }),
        &["hiring"],
    );
    refuse(
        "producer.hiring optional",
        bakery("hiring", |p| p.optional = true),
        &["hiring"],
    );
    refuse(
        "producer.hiring immutable",
        bakery("hiring", |p| p.mutable = false),
        &["hiring"],
    );
    refuse(
        "producer.hiring without minimum",
        bakery("hiring", |p| p.value_type = whole(None)),
        &["hiring"],
    );
    refuse(
        "producer.hiring with minimum 1",
        bakery("hiring", |p| {
            p.value_type = whole(Some(1));
            p.default = Value::Integer(1).into();
        }),
        &["hiring"],
    );
    refuse(
        "producer.hiring with a maximum",
        bakery("hiring", |p| {
            p.value_type = ValueType::Integer {
                min: Some(0),
                max: Some(9),
            };
        }),
        &["hiring"],
    );
    refuse(
        "producer.money default not 0",
        bakery("money", |p| p.default = Value::Integer(5).into()),
        &["money"],
    );
    // The owner's and the recipient's money.
    refuse(
        "owner without money",
        investor(vec![]),
        &["investor", "money"],
    );
    refuse(
        "owner money not a whole number",
        investor(vec![money_as(ValueType::String, false, true)]),
        &["investor", "money"],
    );
    refuse(
        "owner money immutable",
        investor(vec![money_as(whole(Some(0)), false, false)]),
        &["investor", "money"],
    );
    refuse(
        "recipient without money",
        Box::new(|m| {
            m.entity_types
                .iter_mut()
                .find(|t| t.name == "state")
                .unwrap()
                .properties
                .clear();
            m.initial
                .iter_mut()
                .find(|g| g.entity_type == "state")
                .unwrap()
                .values
                .clear();
        }),
        &["state", "money"],
    );
    refuse(
        "labour not transformable",
        Box::new(|m| {
            m.resources.push(econlab_kernel::Resource {
                name: "idle".to_string(),
                unit: "hour".to_string(),
                nature: econlab_kernel::ResourceNature::Renewable,
                storable: false,
                transformable: false,
                transferable: true,
                location_dependent: false,
            });
            set_parameter(m, "business", "labour", text("idle"));
        }),
        &["idle"],
    );
    refuse(
        "owner money with a minimum of 1",
        investor(vec![Property {
            default: Value::Integer(1).into(),
            ..money_as(whole(Some(1)), false, true)
        }]),
        &["investor", "money"],
    );
    refuse(
        "recipient money with a minimum of 1",
        Box::new(|m| {
            let money = property(m, "state", "money");
            money.value_type = whole(Some(1));
            money.default = Value::Integer(1).into();
            for group in m.initial.iter_mut().filter(|g| g.entity_type == "state") {
                group.values = vec![("money".to_string(), Value::Integer(1).into())];
            }
        }),
        &["state", "money"],
    );
    // The recipient: exactly one active entity.
    for count in [0, 2] {
        refuse(
            &format!("{count} recipients"),
            Box::new(move |m| {
                m.initial
                    .iter_mut()
                    .find(|g| g.entity_type == "state")
                    .unwrap()
                    .count = count;
            }),
            &["state"],
        );
    }

    let failures: Vec<_> = cases
        .into_iter()
        .filter_map(|(label, change, words)| {
            let mut manifest = base();
            change(&mut manifest);
            problem("business", manifest, &words).map(|why| format!("{label}: {why}"))
        })
        .collect();
    assert!(failures.is_empty(), "{failures:#?}");
}

#[test]
fn the_labour_market_refuses_a_hiring_property_that_is_missing_or_not_a_whole_number() {
    for (what, change) in [("missing", None), ("a string", Some(ValueType::String))] {
        let edit = |m: &mut Manifest, module: &str| {
            set_parameter(m, module, "hiring", text("hiring"));
            if let Some(form) = &change {
                m.entity_types
                    .iter_mut()
                    .find(|t| t.name == "bakery")
                    .unwrap()
                    .properties
                    .push(Property {
                        name: "hiring".to_string(),
                        value_type: form.clone(),
                        optional: true,
                        default: Value::Null.into(),
                        unit: None,
                        mutable: true,
                    });
            }
        };
        let mut posted = common::market_manifest(1, 1, 1, &[], &[]);
        edit(&mut posted, "posted_prices");
        let mut adjusting = adjusting_manifest((0, 0), 1, &[], &[]);
        edit(&mut adjusting, "adjusting_prices");
        for (module, manifest) in [("posted_prices", posted), ("adjusting_prices", adjusting)] {
            assert_eq!(
                problem(module, manifest, &["hiring"]),
                None,
                "{module}, {what}"
            );
        }
    }
}

/// The base world with `entry_price` set to "mean_price", the household holding a whole-number
/// `mean_price` and the bakery a whole-number `price` it can change; `change` then spoils it.
fn entry_priced(change: impl Fn(&mut Manifest)) -> Manifest {
    let mut manifest = base();
    set_parameter(&mut manifest, "posted_prices", "hiring", Value::Null);
    let mut mean = money_as(whole(None), false, true);
    mean.name = "mean_price".to_string();
    let mut price = mean.clone();
    price.name = "price".to_string();
    manifest.entity_types[0].properties.push(mean);
    manifest.entity_types[1].properties.push(price);
    set_parameter(&mut manifest, "business", "entry_price", text("mean_price"));
    change(&mut manifest);
    manifest
}

#[test]
fn it_refuses_an_entry_price_the_owner_or_the_producer_cannot_supply() {
    assert_eq!(
        problem("business", entry_priced(|_| {}), &[]),
        Some("installed".to_string())
    );
    let spoil = |label: &str, change: Change, words: &[&str]| {
        let manifest = entry_priced(change);
        problem("business", manifest, words).map(|why| format!("{label}: {why}"))
    };
    let failures: Vec<_> = [
        spoil(
            "owner lacks the property",
            Box::new(|m| {
                m.entity_types[0]
                    .properties
                    .retain(|p| p.name != "mean_price")
            }),
            &["mean_price"],
        ),
        spoil(
            "owner's property is text",
            Box::new(|m| {
                let p = property(m, "household", "mean_price");
                p.value_type = ValueType::String;
                p.default = Value::String(String::new()).into();
            }),
            &["mean_price"],
        ),
        spoil(
            "owner's property is optional",
            Box::new(|m| property(m, "household", "mean_price").optional = true),
            &["mean_price"],
        ),
        spoil(
            "producer has no price",
            Box::new(|m| m.entity_types[1].properties.retain(|p| p.name != "price")),
            &["price"],
        ),
        spoil(
            "producer's price is text",
            Box::new(|m| {
                let p = property(m, "bakery", "price");
                p.value_type = ValueType::String;
                p.default = Value::String(String::new()).into();
            }),
            &["price"],
        ),
        spoil(
            "producer's price cannot change",
            Box::new(|m| property(m, "bakery", "price").mutable = false),
            &["price"],
        ),
    ]
    .into_iter()
    .flatten()
    .collect();
    assert!(failures.is_empty(), "{failures:#?}");
}
