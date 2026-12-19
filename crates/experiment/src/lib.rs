//! Runs a manifest over many seeds and scenarios and summarises the results.

mod experiment;
mod output;
mod run;
mod statistics;

pub use experiment::{Experiment, ExperimentError};
pub use run::{RunError, run_in_order};
pub use statistics::{Distribution, Summary, gini, paired_differences};
