//! `adjusting_prices` refuses to install when what it uses is missing or wrong.

use econlab_kernel::{Property, Resource, Value, ValueType};
use econlab_mechanisms::catalogue;
use econlab_model::{Category, Manifest, ManifestError, Model};

mod common;
use common::{
    adjusting_manifest, assert_refused, change_property, refusal, set_parameter, without_property,
};

const MODULE: &str = "adjusting_prices";

type Change = Box<dyn Fn(&mut Property)>;

fn text(name: &str) -> Value {
    Value::String(name.to_string())
}

fn whole(min: Option<i64>, max: Option<i64>) -> ValueType {
    ValueType::Integer { min, max }
}

fn flag(manifest: &mut Manifest, resource: &str, change: impl FnOnce(&mut Resource)) {
    change(
        manifest
            .resources
            .iter_mut()
            .find(|known| known.name == resource)
            .unwrap(),
    );
}

/// Asserts the refusal is an install refusal by the module whose message contains every word.
fn assert_refused_naming(case: &str, change: impl FnOnce(&mut Manifest), words: &[&str]) {
    match refusal(MODULE, change) {
        Some(ManifestError::Install { module, reason }) => {
            assert_eq!(module, MODULE, "{case}: {reason}");
            for word in words {
                assert!(reason.contains(word), "{case}: {reason:?} lacks {word:?}");
            }
        }
        other => panic!("{case}: expected an install refusal, got {other:?}"),
    }
}

#[test]
fn it_refuses_what_posted_prices_refuses_and_a_wage_or_price_that_is_not_a_required_mutable_whole_number_with_a_minimum_of_exactly_1()
 {
    // Unknown types, resources and money property.
    for name in ["household", "producer", "labour", "good", "money"] {
        assert_refused(
            MODULE,
            &format!("{name} unknown"),
            |manifest| set_parameter(manifest, MODULE, name, text("nowhere")),
            "nowhere",
        );
    }
    // Missing properties.
    assert_refused(
        MODULE,
        "wanted missing",
        |manifest| without_property(manifest, "household", "wanted"),
        "wanted",
    );
    for entity in ["household", "bakery"] {
        assert_refused(
            MODULE,
            &format!("money missing on {entity}"),
            |manifest| without_property(manifest, entity, "money"),
            "money",
        );
    }
    for (entity, property) in [("household", "wage"), ("bakery", "price")] {
        assert_refused_naming(
            &format!("{property} missing"),
            |manifest| without_property(manifest, entity, property),
            &[property, entity],
        );
    }
    // Wrong forms of wanted, money, wage and price.
    let forms = |extra_min: i64| -> Vec<(&str, &str, Change)> {
        vec![
            (
                "not a whole number",
                "whole number",
                Box::new(|p: &mut Property| {
                    p.value_type = ValueType::Float {
                        min: Some(1.0),
                        max: None,
                    };
                    p.default = Value::Float(1.0).into();
                }),
            ),
            (
                "optional",
                "optional",
                Box::new(|p: &mut Property| p.optional = true),
            ),
            (
                "no minimum",
                "minimum",
                Box::new(|p: &mut Property| p.value_type = whole(None, None)),
            ),
            (
                "minimum below the least",
                "minimum",
                Box::new(move |p: &mut Property| p.value_type = whole(Some(extra_min), None)),
            ),
        ]
    };
    for (case, cause, wrong) in forms(-1) {
        assert_refused_naming(
            &format!("wanted {case}"),
            |manifest| change_property(manifest, "household", "wanted", wrong),
            &["wanted", cause],
        );
    }
    for (entity, property, least) in [
        ("household", "money", -1),
        ("bakery", "money", -1),
        ("household", "wage", 0),
        ("bakery", "price", 0),
    ] {
        let mut wrong_forms = forms(least);
        wrong_forms.push((
            "immutable",
            "immutable",
            Box::new(|p: &mut Property| p.mutable = false),
        ));
        wrong_forms.push((
            "a maximum",
            "maximum",
            Box::new(move |p: &mut Property| p.value_type = whole(Some(least + 1), Some(100))),
        ));
        for (case, cause, wrong) in wrong_forms {
            assert_refused_naming(
                &format!("{property} on {entity} {case}"),
                |manifest| change_property(manifest, entity, property, wrong),
                &[property, entity, cause],
            );
        }
    }
    // The same type or resource twice, and a resource that cannot change hands.
    assert_refused(
        MODULE,
        "household and producer the same type",
        |manifest| set_parameter(manifest, MODULE, "producer", text("household")),
        "household",
    );
    assert_refused(
        MODULE,
        "labour and good the same resource",
        |manifest| set_parameter(manifest, MODULE, "good", text("labour")),
        "labour",
    );
    for resource in ["labour", "bread"] {
        assert_refused_naming(
            &format!("{resource} not transferable"),
            |manifest| flag(manifest, resource, |r| r.transferable = false),
            &[resource, "transferable"],
        );
    }
    // Money must not be a property that the module itself sets.
    for name in ["wanted", "wage", "price"] {
        assert_refused_naming(
            &format!("money named {name}"),
            |manifest| set_parameter(manifest, MODULE, "money", text(name)),
            &[name, "money"],
        );
    }
    // A minimum of 2 is refused too: it must be exactly 1.
    for (entity, property) in [("household", "wage"), ("bakery", "price")] {
        assert_refused_naming(
            &format!("{property} minimum 2"),
            |manifest| {
                change_property(manifest, entity, property, |p| {
                    p.value_type = whole(Some(2), None);
                    p.default = Value::Integer(2).into();
                });
            },
            &[property, entity, "minimum"],
        );
    }
    // With a minimum of 1, it installs without `urgent`.
    let installed = refusal(MODULE, |manifest| {
        without_property(manifest, "household", "urgent");
    });
    assert_eq!(installed, None);
}

#[test]
fn its_changes_are_percentages_it_needs_money_and_demand_first_and_it_conflicts_with_the_other_allocation()
 {
    // Changes: 0 and 100 are fine, -1 and 101 and a missing one are not.
    for parameter in ["wage_change", "price_change"] {
        for fine in [0, 100] {
            let installed = refusal(MODULE, |manifest| {
                set_parameter(manifest, MODULE, parameter, Value::Integer(fine));
            });
            assert_eq!(installed, None, "{parameter} {fine}");
        }
        for wrong in [-1, 101] {
            let refused = refusal(MODULE, |manifest| {
                set_parameter(manifest, MODULE, parameter, Value::Integer(wrong));
            });
            assert!(
                matches!(
                    &refused,
                    Some(ManifestError::InvalidParameter { module, parameter: p, .. })
                        if module == MODULE && p == parameter
                ),
                "{parameter} {wrong}: {refused:?}"
            );
        }
        let refused = refusal(MODULE, |manifest| {
            manifest
                .modules
                .iter_mut()
                .find(|m| m.id == MODULE)
                .unwrap()
                .parameters
                .retain(|(name, _)| name != parameter);
        });
        assert!(
            matches!(
                &refused,
                Some(ManifestError::MissingParameter { module, parameter: p })
                    if module == MODULE && p == parameter
            ),
            "{parameter} missing: {refused:?}"
        );
    }

    let modules = common::market_modules();
    let start = |ids: &[&str]| {
        let mut manifest = adjusting_manifest((5, 5), 0, &[], &[]);
        let mut used = manifest.modules.clone();
        used.extend(econlab_mechanisms::money_village().modules);
        used.extend(econlab_mechanisms::village().modules);
        manifest.modules = ids
            .iter()
            .map(|id| {
                used.iter()
                    .find(|m| m.id == *id)
                    .cloned()
                    .unwrap_or_else(|| common::uses(id))
            })
            .collect();
        manifest
            .absent
            .retain(|category| *category != Category::Allocation);
        Model::start(manifest, &modules).err()
    };
    for (ids, interface) in [
        (["demand_stub", MODULE, "money_stub"], "money"),
        (["money_stub", MODULE, "demand_stub"], "household_demand"),
    ] {
        let refused = start(&ids);
        assert!(
            matches!(
                &refused,
                Some(ManifestError::MissingInterface { module, interface: i })
                    if module == MODULE && i.name == interface
            ),
            "{ids:?}: {refused:?}"
        );
    }
    for other in ["posted_prices", "administrative_allocation"] {
        for ids in [
            ["demand_stub", "money_stub", MODULE, other],
            ["demand_stub", "money_stub", other, MODULE],
        ] {
            let refused = start(&ids);
            assert!(
                matches!(&refused, Some(ManifestError::Conflict { .. })),
                "{ids:?}: {refused:?}"
            );
        }
    }

    let declared = catalogue()
        .into_iter()
        .find(|module| module.id == MODULE)
        .unwrap();
    assert_eq!(declared.version, 1);
    assert_eq!(declared.categories, vec![Category::Allocation]);
}

fn without(manifest: &mut Manifest, names: &[&str]) {
    for used in &mut manifest.modules {
        used.parameters
            .retain(|(name, _)| !names.contains(&name.as_str()));
    }
}

#[test]
fn search_period_and_shortfall_sum_are_refused_when_inconsistent_or_malformed_and_the_message_names_the_parameter()
 {
    type Case = (&'static str, &'static str, Box<dyn Fn(&mut Manifest)>);
    let edit = |change: fn(&mut Manifest)| Box::new(change) as Box<dyn Fn(&mut Manifest)>;
    let total = |change: fn(&mut Property)| {
        Box::new(move |m: &mut Manifest| common::change_property(m, "link", "total", change))
            as Box<dyn Fn(&mut Manifest)>
    };
    let cases: Vec<Case> = vec![
        ("valid month", "", edit(|_| {})),
        (
            "valid day, the calendar's unit",
            "",
            edit(|m| set_parameter(m, MODULE, "search_period", text("day"))),
        ),
        (
            "search_period without quantity search or shortfall_sum",
            "",
            edit(|m| without(m, &["quantity_search_ppm", "shortfall_sum"])),
        ),
        (
            "search_period without link",
            "search_period",
            edit(|m| {
                let links = [
                    "link",
                    "known",
                    "switch_ppm",
                    "visits",
                    "plan",
                    "plan_period",
                    "shortfall",
                    "quantity_search_ppm",
                    "shortfall_sum",
                ];
                without(m, &links);
            }),
        ),
        (
            "search_period not in the calendar",
            "search_period",
            edit(|m| set_parameter(m, MODULE, "search_period", text("fortnight"))),
        ),
        (
            "shortfall_sum without search_period",
            "shortfall_sum",
            edit(|m| without(m, &["search_period"])),
        ),
        (
            "shortfall_sum names nothing",
            "shortfall_sum",
            edit(|m| set_parameter(m, MODULE, "shortfall_sum", text("nowhere"))),
        ),
        (
            "shortfall_sum optional",
            "shortfall_sum",
            total(|p| p.optional = true),
        ),
        (
            "shortfall_sum not mutable",
            "shortfall_sum",
            total(|p| p.mutable = false),
        ),
        (
            "shortfall_sum not whole",
            "shortfall_sum",
            total(|p| {
                p.value_type = ValueType::Boolean;
                p.default = Value::Boolean(false).into();
            }),
        ),
        (
            "shortfall_sum names the shortfall property",
            "shortfall_sum",
            edit(|m| set_parameter(m, MODULE, "shortfall_sum", text("short"))),
        ),
        (
            "shortfall_sum without shortfall",
            "shortfall_sum",
            edit(|m| without(m, &["shortfall", "quantity_search_ppm"])),
        ),
        (
            "quantity_search_ppm with search_period but no shortfall_sum",
            "shortfall_sum",
            edit(|m| without(m, &["shortfall_sum"])),
        ),
    ];
    let mut wrong = vec![];
    for (case, word, change) in cases {
        let mut manifest = common::monthly::monthly_search(1, [100; 4], 250_000, 0);
        change(&mut manifest);
        match Model::start(manifest, &common::market_modules()).err() {
            None if word.is_empty() => {}
            Some(ManifestError::Install { module, reason })
                if module == MODULE && reason.contains(word) => {}
            Some(ManifestError::InvalidParameter {
                module, parameter, ..
            }) if module == MODULE && parameter == word => {}
            other => wrong.push(format!("{case}: {other:?}")),
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
