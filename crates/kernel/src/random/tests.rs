use super::sip;

/// Reference vectors from the SipHash-2-4 paper: key bytes 00..0f, message bytes 00, 01, ...
#[test]
fn siphash_matches_the_published_test_values() {
    let k0 = 0x0706050403020100;
    let k1 = 0x0f0e0d0c0b0a0908;
    let message: Vec<u8> = (0..63).collect();
    for (len, want) in [
        (0, 0x726fdb47dd0e0e31),
        (1, 0x74f839c593dc67fd),
        (7, 0xab0200f58b01d137),
        (8, 0x93f5f5799a932462),
        (15, 0xa129ca6149be45e5),
        (63, 0x958a324ceb064572),
    ] {
        assert_eq!(sip(k0, k1, &message[..len]), want, "length {len}");
    }
}
