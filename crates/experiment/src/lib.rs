//! Runs a manifest over many seeds and scenarios and summarises the results.

mod branch;
mod experiment;
mod output;
mod patterns;
mod run;
mod statistics;

pub use branch::{branch_seed, run_branches};
pub use experiment::{
    AddRule, Experiment, ExperimentError, GroupCount, GroupProperty, GroupStock, ModuleOverride,
    Override, RuleOverride, Scenario, manifest_path,
};
pub use patterns::{
    PatternRoles, SeedMeasures, band_log_ratios, baxter_king, change_share, lag1_autocorrelation,
    pattern_report, population_sd, price_dispersion, seed_measures, share_below_mean, top_share,
};
pub use run::{RunError, run, run_checkpointed, run_in_order};
pub use statistics::{Distribution, Summary, gini, paired_differences};
