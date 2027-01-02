//! A 128-bit UUID in lower-case hyphenated text form that the native formats require.
use std::{fmt, str::FromStr};

use crate::{
    error::FormatError,
    hash::{hex_value, sha1, to_hex},
};

// - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
/// A UUID stored as 16 bytes.
///
/// Ordering compares the 16 bytes, as section 5 requires.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct Uuid([u8; 16]);

// - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
impl Uuid {
    /// The all-zero UUID.
    pub const NIL: Self = Self([0; 16]);

    // - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    /// Wraps 16 bytes.
    pub const fn from_bytes(bytes: [u8; 16]) -> Self {
        Self(bytes)
    }

    // - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    /// Builds a UUID from a 128-bit integer, most significant byte first.
    ///
    /// The test fixtures use this form.
    pub const fn from_u128(value: u128) -> Self {
        Self(value.to_be_bytes())
    }

    // - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    /// Returns the 16 bytes.
    pub const fn as_bytes(&self) -> &[u8; 16] {
        &self.0
    }

    // - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    /// Returns true for the all-zero UUID.
    pub fn is_nil(&self) -> bool {
        self.0 == [0; 16]
    }

    // - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    /// Derives a version 5 UUID from a namespace and a name (RFC 9562, section 5.5).
    pub fn new_v5(namespace: &Self, name: &[u8]) -> Self {
        let mut input = Vec::with_capacity(16 + name.len());
        input.extend_from_slice(&namespace.0);
        input.extend_from_slice(name);
        let digest = sha1(&input);
        let mut bytes = [0u8; 16];
        bytes.copy_from_slice(&digest[..16]);
        bytes[6] = (bytes[6] & 0x0f) | 0x50;
        bytes[8] = (bytes[8] & 0x3f) | 0x80;
        Self(bytes)
    }
}

// - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
impl fmt::Display for Uuid {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let hex = to_hex(&self.0);
        write!(
            f,
            "{}-{}-{}-{}-{}",
            &hex[0..8],
            &hex[8..12],
            &hex[12..16],
            &hex[16..20],
            &hex[20..32]
        )
    }
}

// - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
impl FromStr for Uuid {
    type Err = FormatError;

    /// Accepts only the lower-case hyphenated form with 36 characters.
    fn from_str(text: &str) -> Result<Self, FormatError> {
        let bytes = text.as_bytes();
        if bytes.len() != 36 {
            return Err(FormatError::BadUuid);
        }
        let mut out = [0u8; 16];
        let mut nibbles = 0usize;
        for (position, &ch) in bytes.iter().enumerate() {
            if matches!(position, 8 | 13 | 18 | 23) {
                if ch != b'-' {
                    return Err(FormatError::BadUuid);
                }
                continue;
            }
            let value = hex_value(ch).ok_or(FormatError::BadUuid)?;
            out[nibbles / 2] |= if nibbles.is_multiple_of(2) { value << 4 } else { value };
            nibbles += 1;
        }
        Ok(Self(out))
    }
}

// - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
#[cfg(test)]
mod unit_tests;
