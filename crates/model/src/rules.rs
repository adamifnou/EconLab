//! Declarative rules: plain data a manifest carries, read and written as JSON.

use std::collections::BTreeMap;

use econlab_kernel::{EntityId, EntityType, Process, Tick, Value, ValueType};

use crate::error::ManifestError;
use serde::{Deserialize, Serialize};

/// When `when` holds for an entity of `entity_type`, `then` applies.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rule {
    pub id: String,
    pub name: String,
    pub description: String,
    pub active: bool,
    pub phase: String,
    pub priority: i64,
    pub policy: String,
    pub entity_type: String,
    pub when: Condition,
    pub then: Action,
}

/// A property compared with a whole number.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Condition {
    pub property: String,
    pub compare: Compare,
    pub value: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Compare {
    #[serde(rename = "<")]
    Less,
    #[serde(rename = "<=")]
    LessOrEqual,
    #[serde(rename = "=")]
    Equal,
    #[serde(rename = ">=")]
    GreaterOrEqual,
    #[serde(rename = ">")]
    Greater,
    #[serde(rename = "!=")]
    NotEqual,
}

/// A change to one property.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Action {
    pub property: String,
    pub action: Change,
    pub value: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Change {
    Set,
    Add,
    AtLeast,
    AtMost,
}

/// Refuses the first rule, active or not, that could never work. Add new refusals here.
pub(crate) fn check(
    rules: &[Rule],
    types: &[EntityType],
    phases: &[String],
    guarded: &[(String, String)],
) -> Result<(), ManifestError> {
    for (index, rule) in rules.iter().enumerate() {
        let refuse = |reason: String| ManifestError::Rule {
            rule: rule.id.clone(),
            reason,
        };
        if rules[..index].iter().any(|earlier| earlier.id == rule.id) {
            return Err(refuse(format!("is listed twice: {}", rule.id)));
        }
        if rule.policy != "priority" {
            return Err(refuse(format!("has an unknown policy {}", rule.policy)));
        }
        if !phases.contains(&rule.phase) {
            return Err(refuse(format!("is in an unknown phase {}", rule.phase)));
        }
        let Some(kind) = types.iter().find(|t| t.name == rule.entity_type) else {
            return Err(refuse(format!(
                "is about an unknown type {}",
                rule.entity_type
            )));
        };
        for (name, changes) in [(&rule.when.property, false), (&rule.then.property, true)] {
            let Some(property) = kind.properties.iter().find(|p| p.name == *name) else {
                return Err(refuse(format!("uses {name}, which {} lacks", kind.name)));
            };
            if !matches!(property.value_type, ValueType::Integer { .. }) {
                return Err(refuse(format!("uses {name}, which is not a whole number")));
            }
            if property.optional {
                return Err(refuse(format!("uses {name}, which is optional")));
            }
            if changes && !property.mutable {
                return Err(refuse(format!("changes {name}, which is fixed")));
            }
            if changes && guarded.iter().any(|(t, p)| *t == kind.name && p == name) {
                return Err(refuse(format!("changes {name}, which a module guards")));
            }
        }
    }
    Ok(())
}

/// One process per phase that has active rules, run after that phase's module processes.
/// Phases come from `phases`, so the order is the schedule's.
pub(crate) fn processes(rules: &[Rule], phases: &[String], every: &str) -> Vec<Process> {
    phases
        .iter()
        .filter_map(|phase| {
            let mine: Vec<Rule> = rules
                .iter()
                .filter(|rule| rule.active && rule.phase == *phase)
                .cloned()
                .collect();
            (!mine.is_empty()).then(|| Process {
                // Module processes are `<module>/<name>`, so a name without `/` cannot clash.
                // shortcut: a phase name containing `/` could clash, when phases get validated.
                name: format!("rules:{phase}"),
                phase: phase.clone(),
                every: every.to_string(),
                offset: 0,
                run: Box::new(move |tick| run(&mine, tick)),
            })
        })
        .collect()
}

type Failure = Box<dyn std::error::Error>;

fn refusal(rule: &Rule, entity: EntityId, what: &str) -> Failure {
    // The kernel keeps an entity's number private; its serialized form is that number.
    let number = serde_json::to_string(&entity).unwrap_or_default();
    format!(
        "rule {} {what} for property {} of entity {number}",
        rule.id, rule.then.property
    )
    .into()
}

/// A property `check` has shown to be a required whole number.
fn integer(tick: &Tick<'_>, entity: EntityId, name: &str) -> Result<i64, Failure> {
    match tick.property(entity, name)? {
        Value::Integer(n) => Ok(n),
        other => Err(format!("property {name} holds {other:?}, not a whole number").into()),
    }
}

/// Every rule reads the same world, winners per (entity, property) are chosen, and all are
/// committed in one transaction.
fn run(rules: &[Rule], tick: &mut Tick<'_>) -> Result<(), Failure> {
    // (entity, property) -> (priority, new value, rule). Rules come in manifest order, so a strictly
    // higher priority replaces a winner and a tie keeps the earlier rule.
    let mut winners = BTreeMap::new();
    for rule in rules {
        for entity in tick.living(&rule.entity_type) {
            let now = integer(tick, entity, &rule.when.property)?;
            if !rule.when.compare.holds(now, rule.when.value) {
                continue;
            }
            let old = integer(tick, entity, &rule.then.property)?;
            let new = rule
                .then
                .action
                .apply(old, rule.then.value)
                .ok_or_else(|| refusal(rule, entity, "overflows"))?;
            let won = winners
                .entry((entity, rule.then.property.clone()))
                .or_insert((rule.priority, new, rule));
            if rule.priority > won.0 {
                *won = (rule.priority, new, rule);
            }
        }
    }
    if winners.is_empty() {
        return Ok(());
    }
    for ((entity, property), (_, new, rule)) in &winners {
        let bounds = tick
            .entity_type(&rule.entity_type)
            .and_then(|kind| kind.properties.iter().find(|p| p.name == *property))
            .map(|property| &property.value_type);
        if let Some(ValueType::Integer { min, max }) = bounds
            && (min.is_some_and(|min| *new < min) || max.is_some_and(|max| *new > max))
        {
            return Err(refusal(
                rule,
                *entity,
                &format!("would set {new}, outside its bounds"),
            ));
        }
    }
    let mut tx = tick.begin("rules", None, &[], &[])?;
    for ((entity, property), (_, new, _)) in winners {
        tx.set_property(entity, &property, Value::Integer(new))?;
    }
    tx.commit()?;
    Ok(())
}

impl Compare {
    fn holds(self, left: i64, right: i64) -> bool {
        match self {
            Compare::Less => left < right,
            Compare::LessOrEqual => left <= right,
            Compare::Equal => left == right,
            Compare::GreaterOrEqual => left >= right,
            Compare::Greater => left > right,
            Compare::NotEqual => left != right,
        }
    }
}

impl Change {
    /// `None` when an `add` overflows.
    fn apply(self, old: i64, value: i64) -> Option<i64> {
        match self {
            Change::Set => Some(value),
            Change::Add => old.checked_add(value),
            Change::AtLeast => Some(old.max(value)),
            Change::AtMost => Some(old.min(value)),
        }
    }
}
