//! The PoC absolute ASCII URI (section 5).
use std::fmt;

use crate::error::FormatError;

/// Maximum length in bytes of a URI, key or actor string (section 14).
pub const MAX_URI_BYTES: usize = 1024;

// - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
/// An absolute ASCII URI that is kept in its exact lexical form.
///
/// The type never parses its contents to either:
/// * Decode percent escape values
/// * Modify upper/lower characters
/// * Request the content identified by the URI.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct AsciiUri(String);

// - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
impl AsciiUri {
    /// Checks the scheme, the allowed characters and the percent escapes.
    pub fn new(text: impl Into<String>) -> Result<Self, FormatError> {
        let text = text.into();
        validate(&text)?;
        Ok(Self(text))
    }

    // - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    /// Returns the exact lexical form.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

// - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
impl fmt::Display for AsciiUri {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

// - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
/// Returns true for the characters that RFC 3986 allows outside a percent escape.
const fn is_uri_char(byte: u8) -> bool {
    matches!(byte,
        b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9'
        | b'-' | b'.' | b'_' | b'~'
        | b':' | b'/' | b'?' | b'#' | b'[' | b']' | b'@'
        | b'!' | b'$' | b'&' | b'\'' | b'(' | b')' | b'*' | b'+' | b',' | b';' | b'=')
}

// - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
/// Applies every rule in order and reports the first that fails.
fn validate(text: &str) -> Result<(), FormatError> {
    if text.len() > MAX_URI_BYTES {
        return Err(FormatError::TooLong {
            field: "URI",
            max: MAX_URI_BYTES,
        });
    }
    let bytes = text.as_bytes();
    let colon = bytes.iter().position(|&b| b == b':').ok_or(FormatError::BadUri("no scheme"))?;
    let (scheme, rest) = (&bytes[..colon], &bytes[colon + 1..]);
    let scheme_ok = scheme.first().is_some_and(u8::is_ascii_alphabetic)
        && scheme
            .iter()
            .all(|&b| b.is_ascii_alphanumeric() || matches!(b, b'+' | b'-' | b'.'));
    if !scheme_ok {
        return Err(FormatError::BadUri("invalid scheme"));
    }
    if rest.is_empty() {
        return Err(FormatError::BadUri("nothing after the scheme"));
    }
    let mut index = 0;
    while index < rest.len() {
        let byte = rest[index];
        if byte == b'%' {
            let escape_ok = rest
                .get(index + 1..index + 3)
                .is_some_and(|pair| pair.iter().all(u8::is_ascii_hexdigit));
            if !escape_ok {
                return Err(FormatError::BadUri("malformed percent escape"));
            }
            index += 3;
        } else if is_uri_char(byte) {
            index += 1;
        } else {
            return Err(FormatError::BadUri("character not allowed"));
        }
    }
    Ok(())
}

// - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
#[cfg(test)]
mod unit_tests;
