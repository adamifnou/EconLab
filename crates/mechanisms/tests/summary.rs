//! The catalogue and the example villages seen through the generic summary.

use econlab_kernel::Value;
use econlab_mechanisms::{catalogue, village};
use econlab_model::{Manifest, Model, describe_catalogue};
use serde_json::json;

fn run_30_days(manifest: Manifest) -> Model {
    let mut model = Model::start(manifest, &catalogue()).unwrap();
    for _ in 0..30 {
        model.step().unwrap();
        model.take_events();
    }
    model
}

/// Checks the summary against the kernel's own view: counts, stock totals per entity, and
/// every mean equal to its sum over the living count.
fn agrees_with_the_world(model: &Model) -> serde_json::Value {
    let summary: serde_json::Value = serde_json::from_str(&model.summary()).unwrap();
    let world = model.world();
    for entity_type in world.entity_types() {
        let living: Vec<_> = world.living(&entity_type.name).collect();
        assert_eq!(
            summary["living"][&entity_type.name],
            json!(living.len()),
            "{}",
            entity_type.name
        );
        for (name, figures) in summary["properties"][&entity_type.name]
            .as_object()
            .unwrap()
        {
            let mean = figures["mean"].as_f64().unwrap();
            let sum: f64 = living
                .iter()
                .map(|id| match world.property(*id, name).unwrap() {
                    Value::Integer(n) => n as f64,
                    Value::Float(x) => x,
                    other => panic!("{name}: {other:?}"),
                })
                .sum();
            assert!((mean - sum / living.len() as f64).abs() < 1e-6, "{name}");
            assert!(
                (figures["sum"].as_f64().unwrap() - sum).abs() < 1e-6,
                "{name}"
            );
        }
    }
    for (resource, total) in summary["stocks"].as_object().unwrap() {
        let held: i64 = world
            .entity_types()
            .flat_map(|t| world.living(&t.name).collect::<Vec<_>>())
            .map(|id| world.stock(id, resource).unwrap())
            .sum();
        assert_eq!(*total, json!(held), "{resource}");
    }
    summary
}

#[test]
fn the_catalogue_description_lists_every_module_and_parameter_in_order() {
    let modules = catalogue();
    let described: serde_json::Value = serde_json::from_str(&describe_catalogue(&modules)).unwrap();
    let described = described.as_array().unwrap();
    assert_eq!(described.len(), modules.len());
    for (module, entry) in modules.iter().zip(described) {
        assert_eq!(entry["id"], json!(module.id));
        let names: Vec<_> = module.parameters.iter().map(|p| p.name.as_str()).collect();
        let listed: Vec<_> = entry["parameters"]
            .as_array()
            .unwrap()
            .iter()
            .map(|p| p["name"].as_str().unwrap())
            .collect();
        assert_eq!(listed, names, "{}", module.id);
    }
}

#[test]
fn the_phase_1_village_after_30_days() {
    let model = run_30_days(village());
    let summary = agrees_with_the_world(&model);
    // Counts match the manifest's 10 households and 1 bakery; the figures below are snapshots.
    assert_eq!(
        summary,
        json!({
            "tick": 30,
            "living": {"bakery": 1, "household": 10},
            "stocks": {"bread": 300, "labour": 0},
            "properties": {
                "bakery": {},
                "household": {
                    "hours": {"sum": 80, "mean": 8.0},
                    "need": {"sum": 30, "mean": 3.0},
                    "unmet": {"sum": 0, "mean": 0.0},
                    "urgent": {"sum": 30, "mean": 3.0},
                    "wanted": {"sum": 30, "mean": 3.0}
                }
            }
        })
    );
}

#[test]
fn first_village_json_gives_the_committed_day_30_summary() {
    let text = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../examples/first-village.json"
    ))
    .unwrap();
    let model = run_30_days(Manifest::from_text(&text).unwrap());
    let expected = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/first-village-day-30.json"
    ))
    .unwrap();
    let summary: serde_json::Value = serde_json::from_str(&model.summary()).unwrap();
    assert_eq!(
        summary,
        serde_json::from_str::<serde_json::Value>(&expected).unwrap()
    );
}

/// Protects plain-number manifests: later changes must keep this run's summary identical.
#[test]
fn growth_village_json_gives_the_committed_day_20_summary() {
    let text = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../examples/growth-village.json"
    ))
    .unwrap();
    let mut model = Model::start(Manifest::from_text(&text).unwrap(), &catalogue()).unwrap();
    for _ in 0..20 {
        model.step().unwrap();
        model.take_events();
    }
    let expected = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/growth-village-day-20.json"
    ))
    .unwrap();
    let summary: serde_json::Value = serde_json::from_str(&model.summary()).unwrap();
    assert_eq!(
        summary,
        serde_json::from_str::<serde_json::Value>(&expected).unwrap()
    );
}

/// Protects manifests without rules: the day-20 summary was recorded before rules existed.
#[test]
fn varied_village_json_gives_the_committed_day_20_summary() {
    let text = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../examples/varied-village.json"
    ))
    .unwrap();
    let mut model = Model::start(Manifest::from_text(&text).unwrap(), &catalogue()).unwrap();
    for _ in 0..20 {
        model.step().unwrap();
        model.take_events();
    }
    let expected = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/varied-village-day-20.json"
    ))
    .unwrap();
    let summary: serde_json::Value = serde_json::from_str(&model.summary()).unwrap();
    assert_eq!(
        summary,
        serde_json::from_str::<serde_json::Value>(&expected).unwrap()
    );
}

#[test]
fn the_catalogue_description_marks_only_the_repeatable_modules() {
    let described: serde_json::Value =
        serde_json::from_str(&describe_catalogue(&catalogue())).unwrap();
    let entry = |id: &str| {
        described
            .as_array()
            .unwrap()
            .iter()
            .find(|entry| entry["id"] == id)
            .unwrap()
    };
    assert_eq!(entry("snapshot")["repeatable"], json!(true));
    assert_eq!(entry("mean_price").get("repeatable"), None);
}
