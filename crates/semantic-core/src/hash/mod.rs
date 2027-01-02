//! Hash functions and hexadecimal text.
//!
//! The vetted `sha2` crate computes SHA-256, which provides the snapshot and transaction digests. The `sha1` crate
//! computes SHA-1, which UUID version 5 names require. Both crates come from the RustCrypto project. The specification
//! makes no security claim for SHA-1 (Appendix D).

mod sha1;
mod sha256;

pub use self::{sha1::sha1, sha256::sha256};

/// Length in bytes of a SHA-256 digest.
pub const SHA256_LEN: usize = 32;

/// Digits used for lower-case hexadecimal text.
const HEX_DIGITS: &[u8; 16] = b"0123456789abcdef";

// - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
/// Encodes bytes as lower-case hexadecimal text.
pub fn to_hex(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        out.push(char::from(HEX_DIGITS[usize::from(byte >> 4)]));
        out.push(char::from(HEX_DIGITS[usize::from(byte & 0x0f)]));
    }
    out
}

// - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
/// Decodes one lower-case hexadecimal digit.
///
/// Upper-case digits return `None`, because the native formats allow lower case only.
pub(crate) fn hex_value(digit: u8) -> Option<u8> {
    match digit {
        b'0'..=b'9' => Some(digit - b'0'),
        b'a'..=b'f' => Some(digit - b'a' + 10),
        _ => None,
    }
}

// - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
/// Decodes a 64-character lower-case hexadecimal string into a SHA-256 digest.
pub fn parse_sha256_hex(text: &str) -> Option<[u8; SHA256_LEN]> {
    let bytes = text.as_bytes();
    if bytes.len() != SHA256_LEN * 2 {
        return None;
    }
    let mut out = [0u8; SHA256_LEN];
    for (slot, pair) in out.iter_mut().zip(bytes.as_chunks::<2>().0) {
        *slot = (hex_value(pair[0])? << 4) | hex_value(pair[1])?;
    }
    Some(out)
}

// - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
#[cfg(test)]
mod unit_tests;
