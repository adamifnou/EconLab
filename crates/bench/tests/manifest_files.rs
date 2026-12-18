//! Manifests saved as text read back exactly and run the same; the example files are what the
//! builders make. `ECONLAB_BLESS=1` rewrites the examples instead of comparing.

use std::path::PathBuf;

use econlab_bench::growth_village;
use econlab_kernel::Value;
use econlab_mechanisms::{catalogue, money_village, village};
use econlab_model::{EntityGroup, GroupValue, Manifest, ManifestError, Model};

const DAYS: u64 = 30;

fn run(manifest: Manifest) -> Model {
    let mut model = Model::start(manifest, &catalogue()).unwrap_or_else(|e| panic!("start: {e}"));
    for day in 1..=DAYS {
        assert_eq!(
            model.step().unwrap_or_else(|e| panic!("day {day}: {e}")),
            day
        );
        model.take_events();
    }
    model
}

fn example(file: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../examples")
        .join(file)
}

#[test]
fn every_builder_manifest_reads_back_equal() {
    for (name, m) in [
        ("village", village()),
        ("money village", money_village()),
        ("growth village", growth_village(100)),
    ] {
        assert_eq!(Manifest::from_text(&m.to_text()).unwrap(), m, "{name}");
    }
}

#[test]
fn a_saved_and_reloaded_manifest_runs_to_an_identical_checkpoint() {
    for (name, m) in [
        ("village", village()),
        ("growth village", growth_village(100)),
    ] {
        let reloaded = Manifest::from_text(&m.to_text()).unwrap();
        assert_eq!(
            run(m).save().unwrap(),
            run(reloaded).save().unwrap(),
            "{name}"
        );
    }
}

#[test]
fn a_file_that_reads_but_is_not_a_valid_economy_is_refused_by_start() {
    let mut m = village();
    m.modules[0].id = "no-such-module".to_string();
    let read = Manifest::from_text(&m.to_text()).unwrap();

    let error = Model::start(read, &catalogue())
        .err()
        .expect("must be refused");
    assert_eq!(
        error,
        ManifestError::UnknownModule("no-such-module".to_string())
    );
}

#[test]
fn the_example_files_are_what_their_builders_make_and_run_30_days() {
    let bless = std::env::var("ECONLAB_BLESS").is_ok_and(|v| v == "1");
    for (file, built) in [
        ("first-village.json", village()),
        ("growth-village.json", growth_village(1_000)),
    ] {
        let path = example(file);
        if bless {
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(&path, built.to_text()).unwrap();
        }
        let text =
            std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        assert_eq!(
            text,
            built.to_text(),
            "{file} differs; ECONLAB_BLESS=1 rewrites it"
        );

        let parsed = Manifest::from_text(&text).unwrap();
        assert_eq!(parsed, built, "{file}");
        assert_eq!(run(parsed).tick(), DAYS, "{file}");
    }
}

/// The same economy written the long way: every spread group becomes count-1 groups holding
/// plain references, member `i` of a spread referring to entity `first + i mod over`.
fn expanded(manifest: &Manifest) -> Manifest {
    let mut long = manifest.clone();
    long.initial = vec![];
    for group in &manifest.initial {
        for i in 0..u64::from(group.count) {
            let values = group
                .values
                .iter()
                .map(|(name, value)| match value {
                    GroupValue::Plain(value) => (name.clone(), value.clone().into()),
                    GroupValue::Between(_) => (name.clone(), value.clone()),
                    GroupValue::Spread(s) => {
                        let reference = serde_json::json!({"Reference": s.first + i % s.over});
                        (
                            name.clone(),
                            Value::into(serde_json::from_value(reference).unwrap()),
                        )
                    }
                })
                .collect();
            let spreads = group
                .values
                .iter()
                .any(|(_, v)| matches!(v, GroupValue::Spread(_)));
            if !spreads && i > 0 {
                continue;
            }
            long.initial.push(EntityGroup {
                entity_type: group.entity_type.clone(),
                count: if spreads { 1 } else { group.count },
                values,
                stocks: group.stocks.clone(),
            });
        }
    }
    long
}

#[test]
fn growth_village_uses_spreads_and_runs_360_days_like_its_long_form() {
    let short = growth_village(1_000);
    for entity_type in ["person", "bakery"] {
        let groups: Vec<_> = short
            .initial
            .iter()
            .filter(|g| g.entity_type == entity_type)
            .collect();
        assert_eq!(groups.len(), 1, "{entity_type} groups");
        assert!(
            groups[0]
                .values
                .iter()
                .any(|(_, v)| matches!(v, GroupValue::Spread(_))),
            "{entity_type} holds a spread"
        );
    }

    let days = |manifest: Manifest| {
        let mut model = Model::start(manifest, &catalogue()).unwrap();
        let (summaries, stopped) = model.step_days(360);
        assert_eq!(stopped, None);
        summaries
    };
    let long = days(expanded(&short));
    assert_eq!(long.len(), 360);
    for (day, (a, b)) in days(short).iter().zip(&long).enumerate() {
        assert_eq!(a, b, "day {}", day + 1);
    }
}
