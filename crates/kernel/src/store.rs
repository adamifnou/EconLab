//! Column storage: one column per property, plain arrays with nulls tracked apart.

use crate::schema::{Value, ValueType};

#[derive(Debug, Default)]
struct Cells<T> {
    values: Vec<T>,
    nulls: Vec<bool>,
}

impl<T: Default> Cells<T> {
    fn push(&mut self, value: Option<T>) {
        self.nulls.push(value.is_none());
        self.values.push(value.unwrap_or_default());
    }

    fn get(&self, row: usize) -> Option<&T> {
        (!self.nulls[row]).then(|| &self.values[row])
    }
}

#[derive(Debug)]
enum Column {
    Boolean(Cells<bool>),
    Integer(Cells<i64>),
    Float(Cells<f64>),
    String(Cells<String>),
    Enumeration(Cells<String>),
    Reference(Cells<u64>),
}

impl Column {
    fn new(value_type: &ValueType) -> Self {
        match value_type {
            ValueType::Boolean => Self::Boolean(Cells::default()),
            ValueType::Integer { .. } => Self::Integer(Cells::default()),
            ValueType::Float { .. } => Self::Float(Cells::default()),
            ValueType::String => Self::String(Cells::default()),
            ValueType::Enumeration { .. } => Self::Enumeration(Cells::default()),
            ValueType::Reference => Self::Reference(Cells::default()),
        }
    }

    // shortcut: a value of the wrong type is stored as null, not refused; B6 adds validation.
    fn push(&mut self, value: &Value) {
        match (self, value) {
            (Self::Boolean(c), Value::Boolean(v)) => c.push(Some(*v)),
            (Self::Integer(c), Value::Integer(v)) => c.push(Some(*v)),
            (Self::Float(c), Value::Float(v)) => c.push(Some(*v)),
            (Self::String(c), Value::String(v)) => c.push(Some(v.clone())),
            (Self::Enumeration(c), Value::Enumeration(v)) => c.push(Some(v.clone())),
            (Self::Reference(c), Value::Reference(v)) => c.push(Some(v.0)),
            (Self::Boolean(c), _) => c.push(None),
            (Self::Integer(c), _) => c.push(None),
            (Self::Float(c), _) => c.push(None),
            (Self::String(c), _) => c.push(None),
            (Self::Enumeration(c), _) => c.push(None),
            (Self::Reference(c), _) => c.push(None),
        }
    }

    fn get(&self, row: usize) -> Value {
        match self {
            Self::Boolean(c) => c.get(row).map_or(Value::Null, |v| Value::Boolean(*v)),
            Self::Integer(c) => c.get(row).map_or(Value::Null, |v| Value::Integer(*v)),
            Self::Float(c) => c.get(row).map_or(Value::Null, |v| Value::Float(*v)),
            Self::String(c) => c.get(row).map_or(Value::Null, |v| Value::String(v.clone())),
            Self::Enumeration(c) => c
                .get(row)
                .map_or(Value::Null, |v| Value::Enumeration(v.clone())),
            Self::Reference(c) => c
                .get(row)
                .map_or(Value::Null, |v| Value::Reference(crate::EntityId(*v))),
        }
    }
}

/// All entities of one type: row `r` of every column belongs to the same entity.
#[derive(Debug)]
pub(crate) struct Table {
    columns: Vec<Column>,
    rows: usize,
}

impl Table {
    pub(crate) fn new<'a>(value_types: impl Iterator<Item = &'a ValueType>) -> Self {
        Self {
            columns: value_types.map(Column::new).collect(),
            rows: 0,
        }
    }

    /// Appends a row, one value per column in order; returns its row number.
    pub(crate) fn push_row<'a>(&mut self, values: impl Iterator<Item = &'a Value>) -> usize {
        for (column, value) in self.columns.iter_mut().zip(values) {
            column.push(value);
        }
        self.rows += 1;
        self.rows - 1
    }

    pub(crate) fn get(&self, column: usize, row: usize) -> Value {
        self.columns[column].get(row)
    }
}
