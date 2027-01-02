//! SHA-1 digests, computed by the `sha1` crate (see docs/decisions/0006-sha1-dependency.md).
//!
//! The specification uses SHA-1 only to name UUID version 5 values.

use sha1::Digest;

// - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
/// Returns the SHA-1 digest of a complete message.
pub fn sha1(data: &[u8]) -> [u8; 20] {
    ::sha1::Sha1::digest(data).into()
}

// - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
#[cfg(test)]
mod unit_tests;
