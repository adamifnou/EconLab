#[test]
fn engine_version_matches_the_kernel_package_version() {
    assert_eq!(econlab_kernel::engine_version(), env!("CARGO_PKG_VERSION"));
}
