//! The output JSON: metadata, rows, per-scenario summaries and the causality note.

use crate::{Experiment, Summary, paired_differences};
use econlab_kernel::{engine_version, hash_text};
use serde_json::{Map, Value as Json, json};

const NOTE: &str = "Paired seeds (common random numbers) are a variance-reduction method, \
not proof of causality (SRS 17.3). \
Summaries cover only non-null values, so read n with each. \
Each 95% CI is per scenario, metric and tick, unadjusted for multiple comparisons, \
and assumes independent seeds. \
Percentiles and the median are nearest rank: an even count gives the lower middle.";

/// `runs[i]` holds run `i`'s rows (`i = scenario_index * seeds + seed_index`); every run has the
/// same rows in the same layout.
pub(crate) fn build(
    experiment: &Experiment,
    metadata: Json,
    seeds: usize,
    runs: Vec<Vec<Json>>,
    events: Vec<Json>,
) -> String {
    let summaries = summaries(experiment, seeds, &runs);
    let rows: Vec<Json> = runs.into_iter().flatten().collect();
    let mut output = json!({
        "metadata": metadata,
        "note": NOTE,
        "rows": rows,
        "summaries": summaries,
    });
    if !experiment.events.is_empty() {
        output["events"] = Json::Array(events);
    }
    output.to_string()
}

/// What a reader needs to reproduce the run; nothing that changes between identical reruns.
pub(crate) fn metadata(experiment: &Experiment) -> Json {
    let modules: Vec<Json> = experiment
        .manifest
        .modules
        .iter()
        .map(|m| json!({"id": m.id, "version": m.version}))
        .collect();
    let mut metadata = json!({
        "engine": engine_version(),
        "modules": modules,
        "manifest_hash": format!("{:016x}", hash_text(&experiment.manifest.to_text())),
        "prng": "SipHash-2-4",
        "environment": format!("native {}-{}", std::env::consts::ARCH, std::env::consts::OS),
        "seeds": experiment.seeds(),
        "days": experiment.days,
        "every": experiment.every,
        "metrics": experiment.metrics,
        "scenarios": scenarios(experiment),
    });
    if !experiment.events.is_empty() {
        metadata["events"] = json!(experiment.events);
    }
    metadata
}

/// Each scenario as defined, with the hash of the manifest its runs start from (seed 0).
fn scenarios(experiment: &Experiment) -> Vec<Json> {
    experiment
        .definitions()
        .iter()
        .map(|scenario| {
            let mut entry = json!(scenario);
            let manifest = experiment
                .manifest_for(&scenario.name, 0)
                .expect("validated scenario");
            entry["manifest_hash"] = json!(format!("{:016x}", hash_text(&manifest.to_text())));
            entry
        })
        .collect()
}

/// Per scenario, then per tick and metric in row order, across seeds; null values are skipped.
fn summaries(experiment: &Experiment, seeds: usize, runs: &[Vec<Json>]) -> Vec<Json> {
    let scenarios = experiment.scenarios();
    let baseline = scenarios.iter().position(|s| *s == experiment.baseline);
    // One value per seed at position `at` of scenario `scenario`'s rows.
    let values = |scenario: usize, at: usize| -> Vec<Option<f64>> {
        (0..seeds)
            .map(|seed| runs[scenario * seeds + seed][at]["value"].as_f64())
            .collect()
    };
    let mut out = vec![];
    for (scenario, name) in scenarios.iter().enumerate() {
        for (at, row) in runs[scenario * seeds].iter().enumerate() {
            let own = values(scenario, at);
            let present: Vec<f64> = own.iter().flatten().copied().collect();
            let mut summary = fields(Summary::of(&present).as_ref(), present.len());
            summary.insert("scenario".into(), json!(name));
            summary.insert("metric".into(), row["metric"].clone());
            summary.insert("tick".into(), row["tick"].clone());
            let paired = baseline.filter(|&b| b != scenario).map(|b| {
                let (mine, base): (Vec<f64>, Vec<f64>) = own
                    .iter()
                    .zip(values(b, at))
                    .filter_map(|(m, b)| Some(((*m)?, b?)))
                    .unzip();
                Json::Object(fields(
                    paired_differences(&mine, &base).as_ref(),
                    mine.len(),
                ))
            });
            summary.insert("paired".into(), paired.unwrap_or(Json::Null));
            out.push(Json::Object(summary));
        }
    }
    out
}

/// `n` and the statistics; all null when there is no sample.
fn fields(summary: Option<&Summary>, n: usize) -> Map<String, Json> {
    let mut map = Map::new();
    map.insert("n".into(), json!(n));
    let pick = |f: fn(&Summary) -> Json| summary.map_or(Json::Null, f);
    map.insert("mean".into(), pick(|s| json!(s.mean)));
    map.insert("median".into(), pick(|s| json!(s.median)));
    map.insert("sd".into(), pick(|s| json!(s.sd)));
    map.insert("p10".into(), pick(|s| json!(s.p10)));
    map.insert("p25".into(), pick(|s| json!(s.p25)));
    map.insert("p75".into(), pick(|s| json!(s.p75)));
    map.insert("p90".into(), pick(|s| json!(s.p90)));
    map.insert("ci95".into(), pick(|s| json!(s.ci95)));
    map
}
