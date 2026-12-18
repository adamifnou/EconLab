use econlab_kernel::{DefaultValue, EntityType, Property, Random, Value, ValueType};
use econlab_model::{Between, EntityGroup, GroupValue, Manifest, Model};

mod common;
use common::bare_manifest;

fn whole(min: Option<i64>, max: Option<i64>) -> ValueType {
    ValueType::Integer { min, max }
}

fn property(name: &str, value_type: ValueType, default: DefaultValue) -> Property {
    Property {
        name: name.to_string(),
        value_type,
        optional: false,
        default,
        unit: None,
        mutable: true,
    }
}

fn group(count: u32, values: Vec<(String, GroupValue)>) -> EntityGroup {
    EntityGroup {
        entity_type: "person".to_string(),
        count,
        values,
        stocks: vec![],
    }
}

/// A "person" type whose second property, "ranged", defaults to a draw from `low..=high`.
fn manifest(ranged_type: ValueType, low: i64, high: i64, initial: Vec<EntityGroup>) -> Manifest {
    let mut m = bare_manifest();
    m.entity_types = vec![EntityType {
        name: "person".to_string(),
        version: 1,
        properties: vec![
            property("first", whole(None, None), Value::Integer(5).into()),
            property("ranged", ranged_type, DefaultValue::Between { low, high }),
        ],
    }];
    m.initial = initial;
    m
}

#[test]
fn a_ranged_default_round_trips_through_the_manifest_text_and_a_fixed_one_stays_bare() {
    let text = manifest(whole(None, None), 10, 20, vec![]).to_text();

    assert!(text.contains("\"Between\""), "{text}");
    assert!(!text.contains("\"Fixed\""), "{text}");
    assert_eq!(Manifest::from_text(&text).unwrap().to_text(), text);
}

#[test]
fn starting_members_that_omit_a_ranged_property_draw_it_and_groups_that_set_it_keep_theirs() {
    let set = |value| vec![("ranged".to_string(), value)];
    let initial = vec![
        group(20, vec![]),
        group(3, set(GroupValue::Plain(Value::Integer(99)))),
        group(
            3,
            set(GroupValue::Between(Between {
                low: 100,
                high: 100,
            })),
        ),
    ];
    let manifest = manifest(whole(None, None), 10, 20, initial);
    let seed = manifest.seed;
    let model = Model::start(manifest, &[]).unwrap();

    let ids: Vec<_> = model.world().living("person").collect();
    assert_eq!(ids.len(), 26);
    for (index, id) in ids.into_iter().enumerate() {
        let expected = match index {
            0..20 => Random::new(seed, "defaults")
                .for_entity(id)
                .split(1)
                .between(10, 20)
                .unwrap(),
            20..23 => 99,
            _ => 100,
        };
        assert_eq!(
            model.world().property(id, "ranged"),
            Ok(Value::Integer(expected)),
            "member {index}"
        );
    }
}

#[test]
fn starting_refuses_a_ranged_default_that_cannot_hold_and_names_the_type_and_property() {
    let cases = [
        ("low above high", whole(None, None), 20, 10),
        ("range below min", whole(Some(50), None), 10, 20),
        ("range above max", whole(None, Some(5)), 10, 20),
        ("not an integer", ValueType::Boolean, 10, 20),
    ];
    for (case, value_type, low, high) in cases {
        let error = Model::start(manifest(value_type, low, high, vec![]), &[])
            .err()
            .expect(case);
        let text = error.to_string();
        assert!(text.contains("person"), "{case}: {text}");
        assert!(text.contains("ranged"), "{case}: {text}");
    }
}
