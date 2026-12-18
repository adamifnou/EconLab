use econlab_kernel::{EntityType, Property, Value, ValueType};
use econlab_model::{EntityGroup, Manifest, Model};

mod common;
use common::bare_manifest;

fn household_group_with_reserve_between_0_and_6() -> Manifest {
    let mut m = bare_manifest();
    m.entity_types = vec![EntityType {
        name: "household".to_string(),
        version: 1,
        properties: vec![Property {
            name: "reserve".to_string(),
            value_type: ValueType::Integer {
                min: Some(0),
                max: Some(10),
            },
            optional: false,
            default: Value::Integer(0).into(),
            unit: None,
            mutable: true,
        }],
    }];
    m.initial = vec![EntityGroup {
        entity_type: "household".to_string(),
        count: 1000,
        values: vec![],
        stocks: vec![],
    }];
    // The range is written as file text, as a manifest file holds it (ADR 0011).
    let between = concat!(
        "\"values\": [\n",
        "        [\n",
        "          \"reserve\",\n",
        "          {\n",
        "            \"Between\": {\n",
        "              \"low\": 0,\n",
        "              \"high\": 6\n",
        "            }\n",
        "          }\n",
        "        ]\n",
        "      ]"
    );
    let text = m.to_text().replace("\"values\": []", between);
    Manifest::from_text(&text).unwrap()
}

#[test]
fn a_between_range_gives_each_member_its_own_value_and_round_trips() {
    let manifest = household_group_with_reserve_between_0_and_6();
    let model = Model::start(manifest.clone(), &[]).unwrap();

    let mut seen = [false; 7];
    for id in model.world().living("household") {
        let Value::Integer(n) = model.world().property(id, "reserve").unwrap() else {
            panic!("reserve is not a whole number");
        };
        assert!((0..=6).contains(&n), "{n}");
        seen[n as usize] = true;
    }
    assert_eq!(seen, [true; 7]);

    let text = manifest.to_text();
    assert!(text.contains("\"Between\""), "{text}");
    assert_eq!(Manifest::from_text(&text).unwrap().to_text(), text);
}

fn property(name: &str, value_type: ValueType, default: Value) -> Property {
    Property {
        name: name.to_string(),
        value_type,
        optional: false,
        default: default.into(),
        unit: None,
        mutable: true,
    }
}

/// A "crowd" group of `crowd` members, then 3 households with reserve Between 0 and 1000,
/// built from file text; `low`/`high` and the ranged property can be changed.
fn crowd_then_households(crowd: u32, seed: u64, ranged: &str, low: i64, high: i64) -> Manifest {
    let whole = ValueType::Integer {
        min: None,
        max: None,
    };
    let mut m = bare_manifest();
    m.seed = seed;
    m.entity_types = ["crowd", "household"]
        .map(|name| EntityType {
            name: name.to_string(),
            version: 1,
            properties: vec![
                property("reserve", whole.clone(), Value::Integer(0)),
                property("label", ValueType::String, Value::String(String::new())),
            ],
        })
        .to_vec();
    let group = |entity_type: &str, count| EntityGroup {
        entity_type: entity_type.to_string(),
        count,
        values: vec![],
        stocks: vec![],
    };
    m.initial = vec![group("crowd", crowd), group("household", 3)];
    let between = format!(
        "\"values\": [[\"{ranged}\", {{\"Between\": {{\"low\": {low}, \"high\": {high}}}}}]]"
    );
    // Only the household group (the second) is ranged; the crowd's `values` stay empty.
    let text = m.to_text();
    let at = text.rfind("\"values\": []").unwrap();
    let text = format!(
        "{}{}{}",
        &text[..at],
        between,
        &text[at + "\"values\": []".len()..]
    );
    Manifest::from_text(&text).unwrap()
}

fn household_reserves(manifest: Manifest) -> Vec<Value> {
    let model = Model::start(manifest, &[]).unwrap();
    model
        .world()
        .living("household")
        .map(|id| model.world().property(id, "reserve").unwrap())
        .collect()
}

#[test]
fn between_draws_follow_the_seed_and_a_later_group_ignores_the_size_of_an_earlier_one() {
    let draws =
        |crowd, seed| household_reserves(crowd_then_households(crowd, seed, "reserve", 0, 1000));

    assert_eq!(draws(1, 7), draws(1, 7));
    assert_ne!(draws(1, 7), draws(1, 8));
    assert_eq!(draws(1, 7), draws(5, 7));
}

#[test]
fn a_between_with_low_above_high_or_on_a_property_that_is_not_whole_is_refused() {
    let start = |manifest| Model::start(manifest, &[]).err().map(|e| e.to_string());

    let backwards = start(crowd_then_households(1, 7, "reserve", 5, 4)).expect("refused");
    assert!(
        backwards.contains("group 2") && backwards.contains("household"),
        "{backwards}"
    );
    assert!(
        backwards.contains("low") && backwards.contains("high"),
        "{backwards}"
    );

    let text = start(crowd_then_households(1, 7, "label", 0, 4)).expect("refused");
    assert!(
        text.contains("group 2") && text.contains("household"),
        "{text}"
    );
    assert!(text.contains("whole"), "{text}");
}

#[test]
fn a_between_reaching_outside_the_property_bounds_is_refused_even_for_one_member() {
    let text = household_group_with_reserve_between_0_and_6()
        .to_text()
        .replace("\"count\": 1000", "\"count\": 1")
        .replace("\"high\": 6", "\"high\": 11");
    let manifest = Manifest::from_text(&text).unwrap();

    let message = Model::start(manifest, &[])
        .err()
        .expect("refused")
        .to_string();

    assert!(
        message.contains("group 1") && message.contains("household"),
        "{message}"
    );
    assert!(
        message.contains("outside") && message.contains("bounds"),
        "{message}"
    );
}
