//! A setting read from each agent's own property is refused at install unless every value the
//! property can hold is a valid setting.

use econlab_kernel::{Property, Value, ValueType};
use econlab_model::Manifest;

mod common;
use common::{assert_refused_because, set_parameter};

/// Gives the type a property `own`, then points the module's parameter at it.
fn own_property(
    manifest: &mut Manifest,
    entity_type: &str,
    module: &str,
    parameter: &str,
    value_type: ValueType,
    optional: bool,
) {
    manifest
        .entity_types
        .iter_mut()
        .find(|entity| entity.name == entity_type)
        .unwrap()
        .properties
        .push(Property {
            name: "own".to_string(),
            value_type: value_type.clone(),
            optional,
            default: match (&value_type, optional) {
                (_, true) => Value::Null.into(),
                (ValueType::String, _) => Value::String(String::new()).into(),
                _ => Value::Integer(1).into(),
            },
            unit: None,
            mutable: true,
        });
    set_parameter(
        manifest,
        module,
        parameter,
        Value::String("own".to_string()),
    );
}

fn whole(min: Option<i64>, max: Option<i64>) -> ValueType {
    ValueType::Integer { min, max }
}

#[test]
fn a_per_agent_setting_is_refused_unless_its_property_exists_is_required_whole_and_within_the_parameter()
 {
    // (module, parameter, entity type of the property, the property's type, optional, cause)
    let cases = [
        (
            "random_need",
            "variation",
            "household",
            ValueType::String,
            false,
            "whole number",
        ),
        (
            "random_need",
            "variation",
            "household",
            whole(Some(-1), Some(2)),
            false,
            "minimum",
        ),
        (
            "random_need",
            "reserve",
            "household",
            whole(Some(0), None),
            true,
            "optional",
        ),
        (
            "subsistence",
            "reserve",
            "household",
            ValueType::String,
            false,
            "whole number",
        ),
        (
            "subsistence",
            "reserve",
            "household",
            whole(Some(0), None),
            true,
            "optional",
        ),
        (
            "subsistence",
            "reserve",
            "household",
            whole(Some(-1), None),
            false,
            "minimum",
        ),
        (
            "subsistence",
            "reserve",
            "household",
            whole(None, None),
            false,
            "minimum",
        ),
        (
            "adjusting_prices",
            "price_change",
            "bakery",
            whole(Some(0), Some(200)),
            false,
            "maximum",
        ),
        (
            "adjusting_prices",
            "price_change",
            "bakery",
            whole(Some(0), None),
            false,
            "maximum",
        ),
        (
            "adjusting_prices",
            "wage_change",
            "household",
            whole(Some(0), Some(200)),
            false,
            "maximum",
        ),
        (
            "adjusting_prices",
            "wage_change",
            "household",
            whole(Some(-5), Some(50)),
            false,
            "minimum",
        ),
    ];
    for (module, parameter, entity_type, value_type, optional, cause) in cases {
        assert_refused_because(
            module,
            &format!("{parameter} from {value_type:?}, optional {optional}"),
            |manifest| {
                own_property(
                    manifest,
                    entity_type,
                    module,
                    parameter,
                    value_type,
                    optional,
                );
            },
            "own",
            cause,
        );
    }
}

#[test]
fn a_per_agent_setting_naming_a_property_the_type_lacks_is_refused() {
    for (module, parameter) in [
        ("subsistence", "reserve"),
        ("random_need", "reserve"),
        ("random_need", "variation"),
        ("adjusting_prices", "price_change"),
        ("adjusting_prices", "wage_change"),
    ] {
        assert_refused_because(
            module,
            parameter,
            |manifest| {
                set_parameter(
                    manifest,
                    module,
                    parameter,
                    Value::String("own".to_string()),
                );
            },
            "own",
            "no property",
        );
    }
}
