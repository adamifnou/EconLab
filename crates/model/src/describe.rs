//! An ODD+D description of a model (Grimm et al. 2020; Müller et al. 2013), in Markdown.

use std::fmt::Write;

use econlab_kernel::Value;

use crate::module::Concept;
use crate::{Change, Compare, GroupValue, Model, Module, Rule};

/// Writes one section's body.
type Body = fn(&Model, &[Module]) -> String;

/// The sections in order.
const SECTIONS: [(&str, Body); 7] = [
    ("1. Purpose and patterns", purpose),
    ("2. Entities, state variables and scales", entities),
    ("3. Process overview and scheduling", processes),
    ("4. Design concepts", concepts),
    ("5. Initialization", initialization),
    ("6. Input data", input_data),
    ("7. Submodels", submodels),
];

/// The model's ODD+D description. The same model and catalogue always give the same text.
pub fn describe_model(model: &Model, catalogue: &[Module]) -> String {
    let manifest = model.manifest();
    let mut text = format!(
        "# {} v{}\n\nEngine {}.\n",
        manifest.name, manifest.version, manifest.engine
    );
    for (heading, body) in SECTIONS {
        // Writing to a String cannot fail.
        let _ = write!(text, "\n## {heading}\n\n{}\n", body(model, catalogue));
    }
    text
}

fn purpose(model: &Model, _: &[Module]) -> String {
    let manifest = model.manifest();
    let mut text = manifest
        .purpose
        .clone()
        .unwrap_or_else(|| "Not stated in the manifest.".to_string());
    if !manifest.absent.is_empty() {
        let absent: Vec<String> = manifest.absent.iter().map(|c| format!("{c:?}")).collect();
        let _ = write!(
            text,
            "\n\nDeliberately not modelled: {}.",
            absent.join(", ")
        );
    }
    text
}

fn entities(model: &Model, _: &[Module]) -> String {
    let manifest = model.manifest();
    let mut text = String::new();
    for t in &manifest.entity_types {
        let _ = writeln!(text, "### {} (version {})\n", t.name, t.version);
        for p in &t.properties {
            let unit = p.unit.as_deref().unwrap_or("none");
            let kind = format!("{:?}", p.value_type);
            let kind = kind.split(|c: char| !c.is_alphanumeric()).next();
            let change = if p.mutable { "changes" } else { "fixed" };
            let _ = writeln!(
                text,
                "- {}: {}, unit {unit}, {change}",
                p.name,
                kind.unwrap_or("")
            );
        }
        text.push('\n');
    }
    text.push_str("### Resources\n\n");
    for r in &manifest.resources {
        let flags = [
            (r.storable, "storable"),
            (r.transformable, "transformable"),
            (r.transferable, "transferable"),
            (r.location_dependent, "location dependent"),
        ];
        let flags: Vec<&str> = flags.iter().filter(|f| f.0).map(|f| f.1).collect();
        let _ = writeln!(
            text,
            "- {}: unit {}, {:?}, {}",
            r.name,
            r.unit,
            r.nature,
            flags.join(", ")
        );
    }
    text
}

fn processes(model: &Model, _: &[Module]) -> String {
    let manifest = model.manifest();
    let calendar = &manifest.calendar;
    let mut text = format!("One tick is one {}.", calendar.unit);
    for period in &calendar.periods {
        let _ = write!(text, " A {} is {} ticks.", period.name, period.ticks);
    }
    text.push_str("\n\nEach tick runs the phases in this order, and the processes of a phase in the order listed.\n");
    let all = model.processes();
    for phase in &manifest.phases {
        let _ = write!(text, "\n### {phase}\n\n");
        for (_, name) in all.iter().filter(|(p, _)| p == phase) {
            let _ = writeln!(text, "- {name}");
        }
    }
    text
}

fn initialization(model: &Model, _: &[Module]) -> String {
    let manifest = model.manifest();
    let mut text = format!("Seed: {}.\n", manifest.seed);
    for g in &manifest.initial {
        let _ = writeln!(text, "\n### {} {}\n", g.count, g.entity_type);
        for (name, value) in &g.values {
            let _ = writeln!(text, "- {name} = {}", group_value(value));
        }
        for (resource, amount) in &g.stocks {
            let _ = writeln!(text, "- holds {amount} {resource}");
        }
    }
    text
}

fn group_value(value: &GroupValue) -> String {
    match value {
        GroupValue::Plain(value) => show(value),
        GroupValue::Between(b) => format!(
            "each drawn at random from {} to {}, both included, every whole number equally likely",
            b.low, b.high
        ),
        GroupValue::Spread(s) => format!(
            "the {} numbered {} onward, member i taking number {} plus i modulo {}",
            s.entity_type, s.first, s.first, s.over
        ),
    }
}

fn input_data(_: &Model, _: &[Module]) -> String {
    "None beyond the manifest.".to_string()
}

fn submodels(model: &Model, catalogue: &[Module]) -> String {
    let mut text = String::new();
    for used in &model.manifest().modules {
        let _ = writeln!(text, "### {} v{}\n", used.id, used.version);
        for (name, value) in &used.parameters {
            let _ = writeln!(text, "- {name} = {}", show(value));
        }
        // `Model::start` has already matched every used module to the catalogue.
        if let Some(module) = catalogue.iter().find(|m| m.id == used.id) {
            let d = &module.description;
            let fields = [
                ("Inputs", &d.inputs),
                ("Outputs", &d.outputs),
                ("Constraints", &d.constraints),
                ("Information", &d.information),
                ("Randomness", &d.randomness),
                ("Failure", &d.failure),
                ("Rule", &d.rule),
                ("Source", &d.source),
            ];
            for (label, field) in fields {
                let _ = write!(text, "\n**{label}.** {field}\n");
            }
        }
        text.push('\n');
    }
    for rule in &model.manifest().rules {
        text.push_str(&rule_text(rule));
    }
    text
}

fn rule_text(rule: &Rule) -> String {
    let compare = match rule.when.compare {
        Compare::Less => "is below",
        Compare::LessOrEqual => "is at most",
        Compare::Equal => "equals",
        Compare::GreaterOrEqual => "is at least",
        Compare::Greater => "is above",
        Compare::NotEqual => "differs from",
    };
    let change = match rule.then.action {
        Change::Set => "set to",
        Change::Add => "add",
        Change::AtLeast => "raise to at least",
        Change::AtMost => "lower to at most",
    };
    let active = if rule.active { "active" } else { "not active" };
    format!(
        "### Rule {id}\n\n{name}: {description}\n\n\
         - Status: {active}\n- Phase: {phase}\n- Priority: {priority}, policy {policy}\n\
         - Applies to: {kind}\n- When its {cp} {compare} {cv}\n- Then {change} {av} on {ap}\n\n",
        id = rule.id,
        name = rule.name,
        description = rule.description,
        phase = rule.phase,
        priority = rule.priority,
        policy = rule.policy,
        kind = rule.entity_type,
        cp = rule.when.property,
        cv = rule.when.value,
        av = rule.then.value,
        ap = rule.then.property,
    )
}

fn show(value: &Value) -> String {
    match value {
        Value::Integer(n) => n.to_string(),
        Value::Float(x) => x.to_string(),
        Value::Boolean(b) => b.to_string(),
        Value::String(s) | Value::Enumeration(s) => s.clone(),
        Value::Null => "null".to_string(),
        other => format!("{other:?}"),
    }
}

/// What the engine records of every model (SRS 16.5), whatever its modules.
const OBSERVATION: &str =
    "the engine records every event and a summary of the world at each tick (SRS 16.5).";

fn concepts(model: &Model, catalogue: &[Module]) -> String {
    let used: Vec<&Module> = model
        .manifest()
        .modules
        .iter()
        .filter_map(|u| catalogue.iter().find(|m| m.id == u.id))
        .collect();
    let mut lines = vec![];
    for concept in Concept::ALL {
        let mut supplied: Vec<String> = vec![];
        for m in &used {
            let d = &m.description;
            // Sensing and Background come from fields every module already declares.
            let derived = match concept {
                Concept::Sensing => &d.information,
                Concept::Background => &d.source,
                _ => "",
            };
            let derived = Some(derived).filter(|t| !t.is_empty());
            let declared = d.concepts.iter().filter(|c| c.0 == concept);
            let texts = derived.into_iter().chain(declared.map(|c| c.1.as_str()));
            supplied.extend(texts.map(|t| format!("{}: {t}", m.id)));
        }
        if concept == Concept::Observation {
            supplied.push(OBSERVATION.to_string());
        }
        let text = match supplied.is_empty() {
            true => "not modelled".to_string(),
            false => supplied.join(" "),
        };
        lines.push(format!("- {}: {text}", concept.label()));
    }
    lines.join("\n")
}
