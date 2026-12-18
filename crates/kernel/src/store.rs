//! Column storage: one column per property, plain arrays with nulls tracked apart.

use std::borrow::Borrow;

use crate::schema::{Value, ValueType};

#[derive(Debug, Default)]
struct Cells<T> {
    values: Vec<T>,
    nulls: Vec<bool>,
}

impl<T: Default> Cells<T> {
    /// Overwrites `row`, or appends when `row` is `None`.
    fn put(&mut self, row: Option<usize>, value: Option<T>) {
        let (is_null, value) = (value.is_none(), value.unwrap_or_default());
        match row {
            Some(row) => {
                self.nulls[row] = is_null;
                self.values[row] = value;
            }
            None => {
                self.nulls.push(is_null);
                self.values.push(value);
            }
        }
    }

    fn pop(&mut self) {
        self.values.pop();
        self.nulls.pop();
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

    // Any other value is null: wrong types are refused before they reach storage.
    fn write(&mut self, row: Option<usize>, value: &Value) {
        match (self, value) {
            (Self::Boolean(c), Value::Boolean(v)) => c.put(row, Some(*v)),
            (Self::Integer(c), Value::Integer(v)) => c.put(row, Some(*v)),
            (Self::Float(c), Value::Float(v)) => c.put(row, Some(*v)),
            (Self::String(c), Value::String(v)) => c.put(row, Some(v.clone())),
            (Self::Enumeration(c), Value::Enumeration(v)) => c.put(row, Some(v.clone())),
            (Self::Reference(c), Value::Reference(v)) => c.put(row, Some(v.0)),
            (Self::Boolean(c), _) => c.put(row, None),
            (Self::Integer(c), _) => c.put(row, None),
            (Self::Float(c), _) => c.put(row, None),
            (Self::String(c), _) => c.put(row, None),
            (Self::Enumeration(c), _) => c.put(row, None),
            (Self::Reference(c), _) => c.put(row, None),
        }
    }

    fn pop(&mut self) {
        match self {
            Self::Boolean(c) => c.pop(),
            Self::Integer(c) => c.pop(),
            Self::Float(c) => c.pop(),
            Self::String(c) | Self::Enumeration(c) => c.pop(),
            Self::Reference(c) => c.pop(),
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
    pub(crate) fn push_row<V: Borrow<Value>>(&mut self, values: impl Iterator<Item = V>) -> usize {
        for (column, value) in self.columns.iter_mut().zip(values) {
            column.write(None, value.borrow());
        }
        self.rows += 1;
        self.rows - 1
    }

    /// Removes the last row.
    pub(crate) fn pop_row(&mut self) {
        self.columns.iter_mut().for_each(Column::pop);
        self.rows -= 1;
    }

    pub(crate) fn set(&mut self, column: usize, row: usize, value: &Value) {
        self.columns[column].write(Some(row), value);
    }

    pub(crate) fn get(&self, column: usize, row: usize) -> Value {
        self.columns[column].get(row)
    }
}
