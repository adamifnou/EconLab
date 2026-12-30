//! The growth village after 30 days, seen through the generic summary.

use econlab_bench::growth_village;
use econlab_kernel::Value;
use econlab_mechanisms::catalogue;
use econlab_model::Model;
use serde_json::json;

#[test]
fn the_growth_village_of_100_after_30_days() {
    let mut model = Model::start(growth_village(100), &catalogue()).unwrap();
    for _ in 0..30 {
        model.step().unwrap();
        model.take_events();
    }
    let summary: serde_json::Value = serde_json::from_str(&model.summary()).unwrap();

    // Independent checks against the kernel's own view.
    let world = model.world();
    for entity_type in world.entity_types() {
        let living: Vec<_> = world.living(&entity_type.name).collect();
        assert_eq!(summary["living"][&entity_type.name], json!(living.len()));
        for (name, figures) in summary["properties"][&entity_type.name]
            .as_object()
            .unwrap()
        {
            let sum: f64 = living
                .iter()
                .map(|id| match world.property(*id, name).unwrap() {
                    Value::Integer(n) => n as f64,
                    Value::Float(x) => x,
                    other => panic!("{name}: {other:?}"),
                })
                .sum();
            let mean = figures["mean"].as_f64().unwrap();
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

    // Snapshot: 100 households and 100 persons are the manifest's; the rest is what the run gave.
    assert_eq!(
        summary,
        json!({
            "tick": 30,
            "living": {"ages": 3, "bakery": 1, "bank": 1, "household": 100, "person": 100, "state": 1},
            "stocks": {"bread": 0, "capital": 71, "labour": 0},
            "properties": {
                "ages": {
                    "births": {"sum": 1500, "mean": 500.0},
                    "deaths": {"sum": 6700, "mean": 2233.3333333333335},
                    "from": {"sum": 85, "mean": 28.333333333333332},
                    "hours": {"sum": 8, "mean": 2.6666666666666665},
                    "need": {"sum": 7, "mean": 2.3333333333333335}
                },
                "bakery": {
                    "hiring": {"sum": 710, "mean": 710.0},
                    "money": {"sum": 13615, "mean": 13615.0},
                    "price": {"sum": 121, "mean": 121.0}
                },
                "bank": {
                    "destroyed": {"sum": 0, "mean": 0.0},
                    "issued": {"sum": 45300, "mean": 45300.0}
                },
                "household": {
                    "hours": {"sum": 800, "mean": 8.0},
                    "money": {"sum": 31685, "mean": 316.85},
                    "need": {"sum": 300, "mean": 3.0},
                    "unmet": {"sum": 182, "mean": 1.82},
                    "urgent": {"sum": 300, "mean": 3.0},
                    "wage": {"sum": 5630, "mean": 56.3},
                    "wanted": {"sum": 300, "mean": 3.0}
                },
                "person": {"born": {"sum": -900000, "mean": -9000.0}},
                "state": {"money": {"sum": 0, "mean": 0.0}}
            }
        })
    );
}
