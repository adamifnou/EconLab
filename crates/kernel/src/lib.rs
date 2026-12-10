//! Engine kernel: economy-agnostic.

/// The engine version a Model Manifest declares: this package's Cargo version.
pub fn engine_version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}
