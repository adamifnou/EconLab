use econlab_kernel::hash_text;

/// Expected values come from a separate Python SipHash-2-4 (key 0, 0) that reproduces the
/// published reference vector 0x726fdb47dd0e0e31 (key 00..0f, empty message).
#[test]
fn hash_text_matches_independent_siphash_2_4_with_a_zero_key() {
    assert_eq!(hash_text(""), 0x1e924b9d737700d7);
    assert_eq!(hash_text("EconLab"), 0xcaf600fd929707ad);
}
