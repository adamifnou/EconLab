use econlab_model::{Model, describe_model};

mod common;
use common::bare_manifest;

fn describe(purpose: Option<&str>) -> String {
    let mut manifest = bare_manifest();
    manifest.purpose = purpose.map(String::from);
    let model = Model::start(manifest, &[]).unwrap();
    describe_model(&model, &[])
}

fn section_one(text: &str) -> &str {
    let from = text.find("## 1. Purpose and patterns").unwrap();
    let rest = &text[from + 1..];
    &text[from..from + 1 + rest.find("\n## ").unwrap_or(rest.len())]
}

#[test]
fn the_description_has_the_odd_headings_in_order_with_the_purpose_in_the_first() {
    let text = describe(Some("Show how bread is shared."));

    let headings: Vec<&str> = text.lines().filter(|l| l.starts_with("## ")).collect();
    assert_eq!(
        headings,
        [
            "## 1. Purpose and patterns",
            "## 2. Entities, state variables and scales",
            "## 3. Process overview and scheduling",
            "## 4. Design concepts",
            "## 5. Initialization",
            "## 6. Input data",
            "## 7. Submodels",
        ]
    );
    assert!(section_one(&text).contains("Show how bread is shared."));
}

#[test]
fn a_manifest_without_a_purpose_says_so_in_the_first_section() {
    let text = describe(None);

    assert!(section_one(&text).contains("Not stated in the manifest."));
}
