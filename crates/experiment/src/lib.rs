//! Runs a manifest over many seeds and scenarios and summarises the results.

mod experiment;
mod statistics;

pub use experiment::{Experiment, ExperimentError};
pub use statistics::{Distribution, Summary, gini, paired_differences};
