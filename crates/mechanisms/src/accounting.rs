//! Balance sheets: who holds what, row by row, and the economy as the total of net worths.

use std::error::Error;

use econlab_kernel::{EntityId, Value};
use econlab_model::{Category, Description, Model, Module};

use crate::{OVERFLOW, integer, optional_text_parameter, text_parameter, whole_parameter};

/// One kind of holding across the economy.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    pub name: String,
    /// What each entity holds, in identifier order; zero cells left out.
    pub cells: Vec<(EntityId, i64)>,
    pub total: i64,
    /// Rows that need not sum to 0.
    pub exempt: bool,
}

/// The economy's rows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sheet {
    pub rows: Vec<Row>,
}

impl Sheet {
    /// What the entity holds across every row.
    pub fn net_worth(&self, id: EntityId) -> i64 {
        self.rows
            .iter()
            .flat_map(|row| &row.cells)
            .filter(|(entity, _)| *entity == id)
            .map(|(_, amount)| amount)
            .sum()
    }

    /// The sum of every entity's net worth.
    pub fn economy(&self) -> i64 {
        self.rows.iter().map(|row| row.total).sum()
    }
}

/// A whole-number parameter that may be left null.
fn null_whole(name: &str) -> econlab_model::Parameter {
    econlab_model::Parameter {
        default: Some(Value::Null),
        ..whole_parameter(name, 1, None)
    }
}

pub(crate) fn module() -> Module {
    Module {
        id: "accounting".to_string(),
        version: 1,
        categories: vec![Category::Finance],
        provides: vec![],
        requires: vec![],
        conflicts: vec![],
        parameters: vec![
            text_parameter("property"),
            text_parameter("holder"),
            optional_text_parameter("issuer"),
            optional_text_parameter("claim"),
            optional_text_parameter("capital"),
            null_whole("labour_per_capital"),
            optional_text_parameter("worker"),
            optional_text_parameter("wage"),
            optional_text_parameter("labour"),
            text_parameter("phase"),
        ],
        description: Description {
            inputs: "The money property and its holder types, and optionally the issuer type, the claim type, the capital resource with its labour need and the worker's wage and labour properties.".to_string(),
            outputs: "A balance sheet read on demand: a money row with one cell per holder.".to_string(),
            constraints: "Reading changes nothing. Holdings are whole numbers added with checked arithmetic.".to_string(),
            information: "Sees every holder's money.".to_string(),
            randomness: "None.".to_string(),
            failure: "A balance whose sum overflows is an error. The claims, real assets, issuer column, checks and flows are not built yet.".to_string(),
            rule: "The money row holds each living holder's money; its total is the money in the economy, and an entity's net worth is the sum of its cells.".to_string(),
            source: "EconLab design; ADR 0015.".to_string(),
            concepts: vec![],
        },
        repeatable: false,
        install: |_| Ok(()),
    }
}

/// The balance sheet of the model's present state, read with the accounting module's parameters.
pub fn balance_sheet(model: &Model) -> Result<Sheet, Box<dyn Error>> {
    let used = model
        .manifest()
        .modules
        .iter()
        .find(|used| used.id == "accounting")
        .ok_or("the model does not use accounting")?;
    let Some((_, Value::String(holders))) = used.parameters.iter().find(|(n, _)| n == "holder")
    else {
        return Err("parameter holder must be text".into());
    };
    let Some((_, Value::String(property))) = used.parameters.iter().find(|(n, _)| n == "property")
    else {
        return Err("parameter property must be text".into());
    };
    let world = model.world();
    let mut cells = Vec::new();
    for kind in holders.split(',') {
        for id in world.living(kind) {
            cells.push((id, integer(world, id, property)?));
        }
    }
    cells.sort_by_key(|(id, _)| *id);
    cells.retain(|(_, amount)| *amount != 0);
    let total = cells
        .iter()
        .try_fold(0_i64, |sum, (_, amount)| sum.checked_add(*amount))
        .ok_or(OVERFLOW)?;
    Ok(Sheet {
        rows: vec![Row {
            name: "money".to_string(),
            cells,
            total,
            exempt: false,
        }],
    })
}
