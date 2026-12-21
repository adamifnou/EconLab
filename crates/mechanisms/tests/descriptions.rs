//! Every catalogue module explains itself (SRS 7.2, 15.2): the seven description fields,
//! plus the rule it implements and where that rule comes from.

#[test]
fn every_catalogue_module_declares_a_full_description() {
    let mut gaps = Vec::new();
    for module in econlab_mechanisms::catalogue() {
        let d = &module.description;
        for (field, text) in [
            ("inputs", &d.inputs),
            ("outputs", &d.outputs),
            ("constraints", &d.constraints),
            ("information", &d.information),
            ("randomness", &d.randomness),
            ("failure", &d.failure),
            ("rule", &d.rule),
            ("source", &d.source),
        ] {
            if text.trim().is_empty() {
                gaps.push(format!("{}: description.{field} is empty", module.id));
            }
        }
    }
    assert!(gaps.is_empty(), "undescribed fields:\n{}", gaps.join("\n"));
}

#[test]
fn every_module_that_runs_every_period_has_an_optional_at_and_describes_it() {
    let mut gaps = Vec::new();
    let mut found = 0;
    for module in econlab_mechanisms::catalogue() {
        if !module.parameters.iter().any(|p| p.name == "every") {
            continue;
        }
        found += 1;
        match module.parameters.iter().find(|p| p.name == "at") {
            None => gaps.push(format!("{}: no `at` parameter", module.id)),
            Some(at) => {
                if at.default != Some(econlab_kernel::Value::Null) {
                    gaps.push(format!("{}: `at` is not optional", module.id));
                }
            }
        }
        let text = format!("{} {}", module.description.inputs, module.description.rule);
        for word in ["at", "start", "end"] {
            if !text.contains(&format!("`{word}`")) {
                gaps.push(format!(
                    "{}: inputs and rule never name `{word}`",
                    module.id
                ));
            }
        }
    }
    assert!(found > 0, "no module has an `every` parameter");
    assert!(gaps.is_empty(), "gaps:\n{}", gaps.join("\n"));
}
