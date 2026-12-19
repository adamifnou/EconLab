use econlab_model::{Concept, Description, Model, describe_model};

mod common;
use common::{bare_manifest, module, uses};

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

#[test]
fn design_concepts_list_all_ten_labels_with_only_the_declared_one_modelled() {
    let mut probe = module("probe", |_| Ok(()));
    probe.description = Description {
        concepts: vec![(Concept::Prediction, "some text".to_string())],
        ..Default::default()
    };
    let mut manifest = bare_manifest();
    manifest.modules = vec![uses("probe")];
    let catalogue = [probe];
    let model = Model::start(manifest, &catalogue).unwrap();
    let text = describe_model(&model, &catalogue);

    let from = text.find("## 4. Design concepts").unwrap();
    let rest = &text[from + 1..];
    let body = &text[from..from + 1 + rest.find("\n## ").unwrap_or(rest.len())];
    let lines: Vec<&str> = body.lines().filter(|l| l.starts_with("- ")).collect();
    let labels = [
        "Background",
        "Decision-making",
        "Learning",
        "Sensing",
        "Prediction",
        "Interaction",
        "Collectives",
        "Heterogeneity",
        "Stochasticity",
        "Observation",
    ];
    assert_eq!(lines.len(), labels.len(), "{body}");
    for (line, label) in lines.iter().zip(labels) {
        assert!(line.starts_with(&format!("- {label}: ")), "{label}: {line}");
        if label == "Observation" {
            assert!(!line.ends_with("not modelled"), "{line}");
        } else if label == "Prediction" {
            assert!(
                line.contains("probe") && line.contains("some text"),
                "{line}"
            );
        } else {
            assert_eq!(*line, format!("- {label}: not modelled"));
        }
    }
}

#[test]
fn information_and_source_feed_the_sensing_and_background_lines_and_observation_is_recorded() {
    let mut probe = module("probe", |_| Ok(()));
    probe.description = Description {
        information: "sees its own stock".to_string(),
        source: "Someone 1999".to_string(),
        ..Default::default()
    };
    let mut manifest = bare_manifest();
    manifest.modules = vec![uses("probe")];
    let catalogue = [probe];
    let model = Model::start(manifest, &catalogue).unwrap();
    let text = describe_model(&model, &catalogue);

    let from = text.find("## 4. Design concepts").unwrap();
    let rest = &text[from + 1..];
    let body = &text[from..from + 1 + rest.find("\n## ").unwrap_or(rest.len())];
    let line = |label: &str| {
        body.lines()
            .find(|l| l.starts_with(&format!("- {label}: ")))
            .unwrap_or_else(|| panic!("no {label} line in {body}"))
    };
    let sensing = line("Sensing");
    assert!(
        sensing.contains("probe") && sensing.contains("sees its own stock"),
        "{sensing}"
    );
    assert!(
        line("Background").contains("Someone 1999"),
        "{}",
        line("Background")
    );
    let observation = line("Observation");
    assert!(!observation.ends_with("not modelled"), "{observation}");
    assert!(
        observation.contains("event") && observation.contains("summary"),
        "{observation}"
    );
}
