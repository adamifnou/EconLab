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
