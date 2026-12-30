//! `business` with `entry_price`: a new business opens at the founder's own expectation.

use common::business::{Bakery, Plan, business_manifest};
use common::expectations::whole;
use common::{money_of, run, set_parameter};
use econlab_kernel::Value;

mod common;

const STAKE: i64 = 5;

#[test]
fn a_new_business_opens_at_its_founders_value_of_the_entry_price_property() {
    // Entities: the household 0 (money 50, mean_price 187), the bakery 1, the state 2; the
    // business founded this day is entity 3.
    let plan = Plan {
        hours_per_capital: 2,
        labour_per_capital: 2,
        invest: 25,
    };
    let bakery = Bakery {
        money: 0,
        bread: 0,
        capital: 0,
    };
    let mut manifest = business_manifest(&plan, &bakery);
    manifest.entity_types[0]
        .properties
        .push(whole("mean_price", None));
    let mut price = whole("price", None);
    price.default = Value::Integer(1).into();
    manifest.entity_types[1].properties.push(price);
    manifest.initial[0].values = vec![
        ("money".to_string(), Value::Integer(50).into()),
        ("mean_price".to_string(), Value::Integer(187).into()),
    ];
    for (name, value) in [
        ("stake", Value::Integer(STAKE)),
        ("founding", Value::Integer(100_000)),
        ("entry_price", Value::String("mean_price".to_string())),
    ] {
        set_parameter(&mut manifest, "business", name, value);
    }
    let day = run(manifest);
    let founded = day.model.world().entity_ids().nth(3).unwrap();
    assert_eq!(day.count("found"), 1);
    assert_eq!(
        day.model.world().property(founded, "price").unwrap(),
        Value::Integer(187)
    );
    assert_eq!(money_of(day.model.world(), founded), STAKE);
    assert_eq!(day.money(0), 50 - STAKE);
    let total: i64 = day
        .model
        .world()
        .entity_ids()
        .map(|id| money_of(day.model.world(), id))
        .sum();
    assert_eq!(total, 50);
}

#[test]
fn a_founder_whose_entry_price_value_is_0_or_less_does_not_found_and_keeps_its_money() {
    for value in [0, -3] {
        let plan = Plan {
            hours_per_capital: 2,
            labour_per_capital: 2,
            invest: 25,
        };
        let bakery = Bakery {
            money: 0,
            bread: 0,
            capital: 0,
        };
        let mut manifest = business_manifest(&plan, &bakery);
        let mut expected = whole("mean_price", None);
        expected.value_type = econlab_kernel::ValueType::Integer {
            min: None,
            max: None,
        };
        manifest.entity_types[0].properties.push(expected);
        let mut price = whole("price", None);
        price.default = Value::Integer(1).into();
        manifest.entity_types[1].properties.push(price);
        manifest.initial[0].values = vec![
            ("money".to_string(), Value::Integer(50).into()),
            ("mean_price".to_string(), Value::Integer(value).into()),
        ];
        for (name, setting) in [
            ("stake", Value::Integer(STAKE)),
            ("founding", Value::Integer(100_000)),
            ("entry_price", Value::String("mean_price".to_string())),
        ] {
            set_parameter(&mut manifest, "business", name, setting);
        }
        let day = run(manifest);
        assert_eq!(day.count("found"), 0, "value {value}");
        assert_eq!(day.model.world().entity_ids().count(), 3, "value {value}");
        assert_eq!(day.money(0), 50, "value {value}");
        let total: i64 = (0..3).map(|at| day.money(at)).sum();
        assert_eq!(total, 50, "value {value}");
    }
}

#[test]
fn the_description_of_business_states_entry_price_and_the_skip_rule() {
    let catalogue = econlab_mechanisms::catalogue();
    let d = &catalogue
        .iter()
        .find(|module| module.id == "business")
        .unwrap()
        .description;
    // (field, text, substrings it must contain)
    let checks: [(&str, &str, &[&str]); 4] = [
        ("inputs", &d.inputs, &["`entry_price`"]),
        ("information", &d.information, &["`entry_price`", "own"]),
        (
            "rule",
            &d.rule,
            &["`entry_price`", "0 or less", "not found"],
        ),
        ("failure", &d.failure, &["`entry_price`"]),
    ];
    for (field, text, words) in checks {
        for word in words {
            assert!(text.contains(word), "{field} lacks {word:?}: {text}");
        }
    }
}
