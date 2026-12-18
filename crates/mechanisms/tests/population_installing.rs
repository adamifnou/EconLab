//! `population` refuses to install when what it uses is missing or wrong.

use econlab_kernel::{Period, Property, Value, ValueType};
use econlab_mechanisms::{catalogue, village};
use econlab_model::{EntityGroup, GroupValue, Manifest, ManifestError, Model};

mod common;
use common::population::{Spec, home, id, person, row, spec};
use common::set_parameter;

type Change = Box<dyn Fn(&mut Manifest)>;
type Case = (String, Change, Vec<&'static str>);

fn refuse(cases: &mut Vec<Case>, label: &str, change: Change, words: &[&'static str]) {
    cases.push((label.to_string(), change, words.to_vec()));
}

fn text(name: &str) -> Value {
    Value::String(name.to_string())
}

fn whole(min: Option<i64>, max: Option<i64>) -> ValueType {
    ValueType::Integer { min, max }
}

/// Two homes of 5 money and 1 bread, each with one adult, and money in use.
fn base() -> Spec {
    let mut world = spec();
    world.money = true;
    world.homes = vec![home(5, 1); 2];
    world.people = vec![person(-9000, Some(0)), person(-9000, Some(1))];
    world
}

fn groups_of<'a>(
    manifest: &'a mut Manifest,
    entity_type: &'a str,
) -> impl Iterator<Item = &'a mut EntityGroup> {
    manifest
        .initial
        .iter_mut()
        .filter(move |group| group.entity_type == entity_type)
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

fn edit(entity_type: &'static str, name: &'static str, change: fn(&mut Property)) -> Change {
    Box::new(move |manifest| change(property(manifest, entity_type, name)))
}

/// Raises every starting value of the property to at least `least`, so the world stays valid.
fn at_least(manifest: &mut Manifest, entity_type: &str, name: &str, least: i64) {
    property(manifest, entity_type, name).default = Value::Integer(least).into();
    for group in groups_of(manifest, entity_type) {
        for (known, value) in &mut group.values {
            if known == name && matches!(value, GroupValue::Plain(Value::Integer(v)) if *v < least)
            {
                *value = Value::Integer(least).into();
            }
        }
    }
}

fn without_property(manifest: &mut Manifest, entity_type: &str, name: &str) {
    for group in groups_of(manifest, entity_type) {
        group.values.retain(|(known, _)| known != name);
    }
    let kind = manifest
        .entity_types
        .iter_mut()
        .find(|known| known.name == entity_type)
        .unwrap();
    kind.properties.retain(|known| known.name != name);
}

/// Changes the form of a property and its starting values to match.
fn retyped(entity_type: &'static str, name: &'static str, form: ValueType) -> Change {
    Box::new(move |manifest| {
        let (default, starting) = match &form {
            ValueType::String => (text(""), text("x")),
            ValueType::Float { .. } => (Value::Float(0.0), Value::Float(0.0)),
            ValueType::Reference => (Value::Null, Value::Reference(id(0))),
            _ => (Value::Integer(0), Value::Integer(0)),
        };
        let wanted = property(manifest, entity_type, name);
        wanted.value_type = form.clone();
        wanted.default = default.into();
        for group in groups_of(manifest, entity_type) {
            for (known, value) in &mut group.values {
                if known == name {
                    *value = starting.clone().into();
                }
            }
        }
    })
}

fn without_type(manifest: &mut Manifest, entity_type: &str) {
    manifest
        .entity_types
        .retain(|known| known.name != entity_type);
    manifest
        .initial
        .retain(|group| group.entity_type != entity_type);
    if entity_type == "household" {
        for group in groups_of(manifest, "person") {
            group.values.retain(|(known, _)| known != "home");
        }
    }
}

/// What came of installing, if it went wrong against what was expected.
fn problem(manifest: Manifest, words: &[&str]) -> Option<String> {
    match Model::start(manifest, &catalogue()) {
        Err(ManifestError::Install { module, reason }) => {
            if module != "population" {
                return Some(format!("refused by {module}: {reason}"));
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
    let mut cases: Vec<Case> = vec![];

    for (parameter, name) in [
        ("person", "person"),
        ("household", "household"),
        ("ages", "ages"),
        ("recipient", "state"),
    ] {
        refuse(
            &mut cases,
            &format!("{parameter} type missing"),
            Box::new(move |m| without_type(m, name)),
            &[name],
        );
        refuse(
            &mut cases,
            &format!("{parameter} type unknown"),
            Box::new(move |m| set_parameter(m, "population", parameter, text("nowhere"))),
            &["nowhere"],
        );
    }
    refuse(
        &mut cases,
        "good missing",
        Box::new(|m| {
            m.resources.retain(|r| r.name != "bread");
            for group in &mut m.initial {
                group.stocks.clear();
            }
        }),
        &["bread"],
    );
    refuse(
        &mut cases,
        "good not transferable",
        Box::new(|m| m.resources.iter_mut().for_each(|r| r.transferable = false)),
        &["bread"],
    );
    for (parameter, with) in [("year", "decade"), ("every", "fortnight")] {
        refuse(
            &mut cases,
            &format!("{parameter} not a unit or period"),
            Box::new(move |m| set_parameter(m, "population", parameter, text(with))),
            &[with],
        );
    }
    refuse(
        &mut cases,
        "a year is not a whole number of every",
        Box::new(|m| {
            m.calendar.periods.push(Period {
                name: "week".to_string(),
                ticks: 7,
            });
            set_parameter(m, "population", "every", text("week"));
        }),
        &["year", "week"],
    );
    // Two types the same, all six pairs.
    let named = [
        ("person", "person"),
        ("household", "household"),
        ("ages", "ages"),
        ("recipient", "state"),
    ];
    for (i, (first, first_type)) in named.into_iter().enumerate() {
        for (second, _) in named.into_iter().skip(i + 1) {
            refuse(
                &mut cases,
                &format!("{second} the same as {first}"),
                Box::new(move |m| set_parameter(m, "population", second, text(first_type))),
                &[first, second, "both", first_type],
            );
        }
    }
    // With one household, the recipient being it is the only fault.
    refuse(
        &mut cases,
        "recipient the same as household, with one household",
        Box::new(|m| {
            // Household 1 goes, and its person moves into household 0.
            let second = m.initial.iter().rposition(|g| g.entity_type == "household");
            m.initial.remove(second.unwrap());
            for (name, value) in &mut groups_of(m, "person").last().unwrap().values {
                if name == "home" {
                    *value = Value::Reference(id(0)).into();
                }
            }
            set_parameter(m, "population", "recipient", text("household"));
        }),
        &["recipient", "household", "both"],
    );

    // The properties.
    let float = || ValueType::Float {
        min: Some(0.0),
        max: None,
    };
    let each =
        |entity_type: &'static str, name: &'static str| -> Vec<(String, Change, Vec<&str>)> {
            let label = |what: &str| format!("{entity_type}.{name} {what}");
            vec![
                (
                    label("missing"),
                    Box::new(move |m: &mut Manifest| without_property(m, entity_type, name)),
                    vec![name],
                ),
                (
                    label("not a whole number"),
                    retyped(entity_type, name, ValueType::String),
                    vec![name],
                ),
            ]
        };
    for (entity_type, name) in [
        ("person", "born"),
        ("person", "home"),
        ("person", "parent"),
        ("household", "need"),
        ("household", "hours"),
        ("ages", "from"),
        ("ages", "births"),
        ("ages", "deaths"),
        ("ages", "need"),
        ("ages", "hours"),
    ] {
        for (label, change, words) in each(entity_type, name) {
            refuse(&mut cases, &label, change, &words);
        }
        refuse(
            &mut cases,
            &format!("{entity_type}.{name} a decimal"),
            retyped(entity_type, name, float()),
            &[name],
        );
    }
    refuse(
        &mut cases,
        "person.home not a reference",
        retyped("person", "home", whole(None, None)),
        &["home"],
    );
    refuse(
        &mut cases,
        "person.parent not a reference",
        retyped("person", "parent", whole(None, None)),
        &["parent"],
    );
    refuse(
        &mut cases,
        "born optional",
        edit("person", "born", |p| p.optional = true),
        &["born"],
    );
    refuse(
        &mut cases,
        "born mutable",
        edit("person", "born", |p| p.mutable = true),
        &["born"],
    );
    refuse(
        &mut cases,
        "home immutable",
        edit("person", "home", |p| p.mutable = false),
        &["home"],
    );
    refuse(
        &mut cases,
        "parent immutable",
        edit("person", "parent", |p| p.mutable = false),
        &["parent"],
    );
    for name in ["need", "hours"] {
        refuse(
            &mut cases,
            &format!("household.{name} optional"),
            Box::new(move |m| property(m, "household", name).optional = true),
            &[name],
        );
        refuse(
            &mut cases,
            &format!("household.{name} immutable"),
            Box::new(move |m| property(m, "household", name).mutable = false),
            &[name],
        );
        refuse(
            &mut cases,
            &format!("household.{name} without minimum"),
            Box::new(move |m| property(m, "household", name).value_type = whole(None, None)),
            &[name],
        );
        refuse(
            &mut cases,
            &format!("household.{name} minimum -1"),
            Box::new(move |m| property(m, "household", name).value_type = whole(Some(-1), None)),
            &[name],
        );
        refuse(
            &mut cases,
            &format!("household.{name} minimum 1"),
            Box::new(move |m| {
                property(m, "household", name).value_type = whole(Some(1), None);
                at_least(m, "household", name, 1);
            }),
            &[name],
        );
        refuse(
            &mut cases,
            &format!("household.{name} with a maximum"),
            Box::new(move |m| {
                property(m, "household", name).value_type = whole(Some(0), Some(100))
            }),
            &[name],
        );
    }
    for name in ["from", "births", "deaths", "need", "hours"] {
        refuse(
            &mut cases,
            &format!("ages.{name} optional"),
            Box::new(move |m| property(m, "ages", name).optional = true),
            &[name],
        );
        refuse(
            &mut cases,
            &format!("ages.{name} without minimum"),
            Box::new(move |m| {
                property(m, "ages", name).value_type = whole(
                    None,
                    if name == "births" || name == "deaths" {
                        Some(100_000)
                    } else {
                        None
                    },
                )
            }),
            &[name],
        );
        refuse(
            &mut cases,
            &format!("ages.{name} minimum -1"),
            Box::new(move |m| {
                property(m, "ages", name).value_type = whole(
                    Some(-1),
                    if name == "births" || name == "deaths" {
                        Some(100_000)
                    } else {
                        None
                    },
                )
            }),
            &[name],
        );
        refuse(
            &mut cases,
            &format!("ages.{name} minimum 1"),
            Box::new(move |m| {
                property(m, "ages", name).value_type = whole(
                    Some(1),
                    if name == "births" || name == "deaths" {
                        Some(100_000)
                    } else {
                        None
                    },
                );
                at_least(m, "ages", name, 1);
            }),
            &[name],
        );
    }
    for name in ["births", "deaths"] {
        refuse(
            &mut cases,
            &format!("ages.{name} without a maximum"),
            Box::new(move |m| property(m, "ages", name).value_type = whole(Some(0), None)),
            &[name],
        );
        refuse(
            &mut cases,
            &format!("ages.{name} maximum 100,001"),
            Box::new(move |m| property(m, "ages", name).value_type = whole(Some(0), Some(100_001))),
            &[name],
        );
    }

    // The money property, on the household and the recipient.
    for entity_type in ["household", "state"] {
        let words = vec!["money"];
        let add = |cases: &mut Vec<Case>, what: &str, change: Change| {
            cases.push((format!("{entity_type}.money {what}"), change, words.clone()));
        };
        add(
            &mut cases,
            "missing",
            Box::new(move |m| without_property(m, entity_type, "money")),
        );
        add(
            &mut cases,
            "immutable",
            Box::new(move |m| property(m, entity_type, "money").mutable = false),
        );
        add(
            &mut cases,
            "optional",
            Box::new(move |m| property(m, entity_type, "money").optional = true),
        );
        add(
            &mut cases,
            "with a maximum",
            Box::new(move |m| {
                property(m, entity_type, "money").value_type = whole(Some(0), Some(100))
            }),
        );
        add(
            &mut cases,
            "without minimum",
            Box::new(move |m| property(m, entity_type, "money").value_type = whole(None, None)),
        );
        add(
            &mut cases,
            "minimum 1",
            Box::new(move |m| {
                property(m, entity_type, "money").value_type = whole(Some(1), None);
                at_least(m, entity_type, "money", 1);
            }),
        );
        add(
            &mut cases,
            "text",
            retyped(
                if entity_type == "household" {
                    "household"
                } else {
                    "state"
                },
                "money",
                ValueType::String,
            ),
        );
    }

    // The recipient, the table and the people.
    refuse(
        &mut cases,
        "no recipient",
        Box::new(|m| m.initial.retain(|g| g.entity_type != "state")),
        &["state"],
    );
    refuse(
        &mut cases,
        "two recipients",
        Box::new(|m| groups_of(m, "state").for_each(|g| g.count = 2)),
        &["state"],
    );

    let mut failures = vec![];
    for (label, change, words) in cases {
        let mut manifest = base().manifest();
        change(&mut manifest);
        if let Some(why) = problem(manifest, &words) {
            failures.push(format!("{label}: {why}"));
        }
    }
    assert!(
        failures.is_empty(),
        "{} failures:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

#[test]
fn it_refuses_a_table_or_a_population_that_does_not_fit() {
    let worlds: Vec<(&str, Spec, Vec<&str>)> = {
        let with = |change: fn(&mut Spec)| {
            let mut world = base();
            change(&mut world);
            world
        };
        vec![
            (
                "no row from 0",
                with(|w| w.rows = vec![row(1, 0, 0, 2, 0), row(20, 0, 0, 3, 8)]),
                vec!["from"],
            ),
            ("no rows", with(|w| w.rows = vec![]), vec!["from"]),
            (
                "two rows from the same age",
                with(|w| w.rows = vec![row(0, 0, 0, 2, 0), row(0, 0, 0, 3, 8)]),
                vec!["from"],
            ),
            (
                "a person born after the start",
                with(|w| w.people[0].born = 5),
                vec!["born"],
            ),
            (
                "an empty household",
                with(|w| w.homes.push(home(0, 0))),
                vec!["household"],
            ),
            (
                "a homeless person and no household",
                with(|w| {
                    w.homes = vec![];
                    w.people = vec![person(-9000, None)];
                }),
                vec!["household"],
            ),
        ]
    };
    let mut failures = vec![];
    for (label, world, words) in worlds {
        if let Some(why) = problem(world.manifest(), &words) {
            failures.push(format!("{label}: {why}"));
        }
    }
    assert!(
        failures.is_empty(),
        "{} failures:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

#[test]
fn it_installs_with_or_without_money_in_village_and_with_the_unit_as_every() {
    let installs = |label: &str, manifest: Manifest| {
        let result = Model::start(manifest, &catalogue()).err();
        assert_eq!(result, None, "{label}");
    };
    let mut world = spec();
    world.homes = vec![home(0, 0); 2];
    world.people = vec![person(-9000, Some(1)), person(-9000, None)];
    installs("no money", world.manifest());

    let mut manifest = world.manifest();
    set_parameter(&mut manifest, "population", "money", Value::Null);
    installs("money null", manifest);

    installs("with money", base().manifest());

    let mut manifest = base().manifest();
    set_parameter(&mut manifest, "population", "every", text("day"));
    installs("every day", manifest);

    let mut manifest = base().manifest();
    for name in ["births", "deaths"] {
        property(&mut manifest, "ages", name).value_type = whole(Some(0), Some(50_000));
    }
    installs("a maximum of 50,000", manifest);

    let mut empty = spec();
    empty.homes = vec![];
    empty.people = vec![];
    installs("no people and no households", empty.manifest());

    // In `village()`, which has no money, with the types added and its households inhabited.
    let mut inhabited = spec();
    inhabited.people = (0..10).map(|_| person(-9000, None)).collect();
    installs("in village()", inhabited.added_to(village()));
}

#[test]
fn it_refuses_an_active_person_whose_home_is_not_a_household() {
    // Household 0 has two people, so none is empty; the third lives in the recipient (id 4) or in
    // an age row (id 1).
    let mut failures = vec![];
    for (label, home_id) in [("the recipient", 4), ("an age row", 1)] {
        let mut world = spec();
        world.homes = vec![home(0, 0)];
        world.people = vec![
            person(-9000, Some(0)),
            person(-9000, Some(0)),
            person(-9000, Some(home_id)),
        ];
        if let Some(why) = problem(world.manifest(), &["home"]) {
            failures.push(format!("living in {label}: {why}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
