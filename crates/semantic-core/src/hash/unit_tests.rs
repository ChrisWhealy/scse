use super::*;

// - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
#[test]
fn hex_round_trip() {
    let digest = sha256(b"{}");
    assert_eq!(parse_sha256_hex(&to_hex(&digest)), Some(digest));
}

// - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
#[test]
fn hex_rejects_upper_case_and_wrong_length() {
    assert_eq!(parse_sha256_hex(&"A".repeat(64)), None);
    assert_eq!(parse_sha256_hex("00"), None);
}
