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
            default: Value::Integer(0),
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
    // The Rust type has no Between yet, so the range is written as file text (ADR 0011).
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
