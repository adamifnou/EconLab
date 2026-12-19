//! The ODD description of every example model mentions what the model holds, runs and starts from.

use std::fs;
use std::path::PathBuf;

use econlab_kernel::Value;
use econlab_mechanisms::catalogue;
use econlab_model::{Manifest, Model, describe_model};

fn examples() -> Vec<PathBuf> {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../examples");
    let mut files: Vec<PathBuf> = fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|x| x == "json"))
        .collect();
    files.sort();
    assert!(!files.is_empty());
    files
}

fn shown(value: &Value) -> String {
    match value {
        Value::Integer(n) => n.to_string(),
        Value::Float(x) => x.to_string(),
        Value::Boolean(b) => b.to_string(),
        Value::String(s) | Value::Enumeration(s) => s.clone(),
        Value::Null => "null".to_string(),
        other => panic!("unexpected parameter value {other:?}"),
    }
}

fn section<'a>(text: &'a str, heading: &str) -> &'a str {
    let from = text
        .find(heading)
        .unwrap_or_else(|| panic!("no heading {heading}"));
    let rest = &text[from + 1..];
    &text[from..from + 1 + rest.find("\n## ").unwrap_or(rest.len())]
}

fn on_one_line(text: &str, parts: &[&str]) -> bool {
    text.lines().any(|l| parts.iter().all(|p| l.contains(p)))
}

#[test]
fn every_example_is_described_in_full() {
    let catalogue = catalogue();
    for path in examples() {
        let file = path.file_name().unwrap().to_string_lossy().to_string();
        let manifest = Manifest::from_text(&fs::read_to_string(&path).unwrap()).unwrap();
        let model = Model::start(manifest, &catalogue).unwrap();
        let text = describe_model(&model, &catalogue);
        let m = model.manifest();
        let mut missing: Vec<String> = Vec::new();
        let mut need = |ok: bool, what: String| {
            if !ok {
                missing.push(what);
            }
        };

        for t in &m.entity_types {
            need(
                text.lines().any(|l| {
                    l == format!("### {}", t.name) || l.starts_with(&format!("### {} ", t.name))
                }),
                format!("entity type heading ### {}", t.name),
            );
            for p in &t.properties {
                let mut parts = vec![p.name.as_str()];
                parts.extend(p.unit.as_deref());
                need(
                    on_one_line(&text, &parts),
                    format!("property {}.{} {:?}", t.name, p.name, p.unit),
                );
            }
        }
        for r in &m.resources {
            need(
                on_one_line(&text, &[&r.name, &r.unit]),
                format!("resource {} ({})", r.name, r.unit),
            );
        }
        for u in &m.modules {
            let tag = format!("{} v{}", u.id, u.version);
            need(text.contains(&tag), format!("module {tag}"));
            for (name, value) in &u.parameters {
                let pair = format!("{name} = {}", shown(value));
                need(text.contains(&pair), format!("parameter {} {pair}", u.id));
            }
            let module = catalogue.iter().find(|c| c.id == u.id).unwrap();
            let submodels = section(&text, "## 7. Submodels");
            need(
                submodels.contains(&module.description.rule),
                format!("rule of {}", u.id),
            );
            need(
                submodels.contains(&module.description.source),
                format!("source of {}", u.id),
            );
        }
        for phase in &m.phases {
            need(text.contains(phase.as_str()), format!("phase {phase}"));
        }
        let overview = section(&text, "## 3. Process overview and scheduling");
        let mut at = 0;
        for (phase, name) in model.processes() {
            match overview[at..].find(&name) {
                Some(i) => at += i + name.len(),
                None => need(false, format!("process {phase}/{name} in run order")),
            }
        }
        for g in &m.initial {
            let group = format!("{} {}", g.count, g.entity_type);
            need(text.contains(&group), format!("group {group}"));
        }
        for c in &m.absent {
            need(
                text.lines().any(|l| {
                    l.starts_with("Deliberately not modelled:") && l.contains(&format!("{c:?}"))
                }),
                format!("absent {c:?} on the `Deliberately not modelled:` line"),
            );
        }
        let submodels = section(&text, "## 7. Submodels");
        for r in &m.rules {
            let heading = format!("### Rule {}", r.id);
            match submodels.find(&heading) {
                None => need(false, format!("rule heading {heading}")),
                Some(from) => {
                    let rest = &submodels[from + heading.len()..];
                    let block = &rest[..rest.find("\n### ").unwrap_or(rest.len())];
                    for (what, part) in [
                        ("name", &r.name),
                        ("description", &r.description),
                        ("phase", &r.phase),
                    ] {
                        need(
                            block.contains(part.as_str()),
                            format!("rule {} {what}", r.id),
                        );
                    }
                }
            }
        }

        assert!(missing.is_empty(), "{file} lacks:\n{}", missing.join("\n"));
    }
}

fn described(path: &PathBuf) -> (Model, String) {
    let catalogue = catalogue();
    let manifest = Manifest::from_text(&fs::read_to_string(path).unwrap()).unwrap();
    let model = Model::start(manifest, &catalogue).unwrap();
    let text = describe_model(&model, &catalogue);
    (model, text)
}

#[test]
fn a_description_is_the_same_for_every_start_and_after_running() {
    for path in examples() {
        let (_, first) = described(&path);
        let (mut stepped, second) = described(&path);
        for _ in 0..3 {
            stepped.step().unwrap();
        }
        assert_eq!(first, second, "{path:?}");
        assert_eq!(first, describe_model(&stepped, &catalogue()), "{path:?}");
    }
}

#[test]
fn every_example_has_an_up_to_date_description_file() {
    let write = std::env::var_os("ECONLAB_WRITE_MODELS").is_some();
    let docs = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../docs/models");
    for path in examples() {
        let (_, text) = described(&path);
        let target = docs.join(path.file_stem().unwrap()).with_extension("md");
        if write {
            fs::create_dir_all(&docs).unwrap();
            fs::write(&target, &text).unwrap();
        } else {
            assert_eq!(
                fs::read_to_string(&target).ok().as_deref(),
                Some(text.as_str()),
                "{target:?} is missing or stale: rerun with ECONLAB_WRITE_MODELS=1"
            );
        }
    }
}
