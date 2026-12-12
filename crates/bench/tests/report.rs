//! The quick report (Development tier, 100 people, 30 days) has every section SRS 19.1 asks
//! for. Numbers are not checked, only that each heading and label is present.
//!
//! Required substrings (case-sensitive):
//! - Headings: `## Machine`, `## Scenario`, `## Development`, `## UI responsiveness`,
//!   `## AC-20 verdict`.
//! - Under `## Machine`, the table cells: `| Chip |`, `| Memory |`, `| OS |`, `| Rust |`, `| Commit |`, `| Date |`.
//! - Under `## Development`, the SRS 19.1 field names as table labels: `Agent count`,
//!   `Tick duration`, `Median`, `p95`, `Memory consumption`, `Checkpoint duration`,
//!   `Sustained execution behaviour`.
//! - `not yet measurable` (UI responsiveness, no UI yet).
//! - `measured results, not supported capacities`.

use econlab_bench::quick_report;

#[test]
fn quick_report_has_every_srs_19_1_section_and_field() {
    let report = quick_report();
    let missing: Vec<&str> = [
        "## Machine",
        "| Chip |",
        "| Memory |",
        "| OS |",
        "| Rust |",
        "| Commit |",
        "| Date |",
        "## Scenario",
        "## Development",
        "Agent count",
        "Tick duration",
        "Median",
        "p95",
        "Memory consumption",
        "Checkpoint duration",
        "Sustained execution behaviour",
        "## UI responsiveness",
        "not yet measurable",
        "## AC-20 verdict",
        "measured results, not supported capacities",
    ]
    .into_iter()
    .filter(|needle| !report.contains(needle))
    .collect();
    assert!(
        missing.is_empty(),
        "report is missing {missing:?}:\n{report}"
    );
}
