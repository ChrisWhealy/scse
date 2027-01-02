//! Tagged values (section 5).
//!
//! Floating-point numbers are not native values. A typed value keeps its exact lexical text instead.

use crate::{error::FormatError, ids::ProxyId, uri::AsciiUri};

/// Maximum length in bytes of a text or lexical value (section 14).
pub const MAX_TEXT_BYTES: usize = 64 * 1024;

// - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
/// Text with an optional language tag.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct Text {
    text: String,
    lang: Option<String>,
}

// - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
impl Text {
    /// Checks the length and the optional language tag.
    pub fn new(text: impl Into<String>, lang: Option<String>) -> Result<Self, FormatError> {
        let text = text.into();
        check_len(&text)?;
        if let Some(tag) = &lang {
            check_language(tag)?;
        }
        Ok(Self { text, lang })
    }

    // - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    /// Returns the text, unchanged from the input.
    pub fn text(&self) -> &str {
        &self.text
    }

    // - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    /// Returns the language tag, if any.
    pub fn lang(&self) -> Option<&str> {
        self.lang.as_deref()
    }
}

// - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
/// A lexical form paired with the URI of its datatype.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct Typed {
    lexical: String,
    datatype: AsciiUri,
}

// - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
impl Typed {
    /// Checks the length of the lexical form.
    ///
    /// The engine does not check the lexical form against the datatype.
    pub fn new(lexical: impl Into<String>, datatype: AsciiUri) -> Result<Self, FormatError> {
        let lexical = lexical.into();
        check_len(&lexical)?;
        Ok(Self { lexical, datatype })
    }

    // - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    /// Returns the lexical form.
    pub fn lexical(&self) -> &str {
        &self.lexical
    }

    // - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    /// Returns the datatype URI.
    pub const fn datatype(&self) -> &AsciiUri {
        &self.datatype
    }
}

// - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
/// A value carried by a property, name or occurrence.
///
/// Equality is exact structural equality, with no coercion between variants.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum Value {
    /// Text with an optional language tag.
    Text(Text),
    /// A signed 64-bit integer.
    I64(i64),
    /// A Boolean.
    Bool(bool),
    /// A URI kept in its lexical form.
    AsciiUri(AsciiUri),
    /// A reference to a proxy.
    Proxy(ProxyId),
    /// A lexical form with a datatype.
    Typed(Typed),
}

// - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
/// Rejects text that is longer than the limit.
fn check_len(text: &str) -> Result<(), FormatError> {
    if text.len() > MAX_TEXT_BYTES {
        return Err(FormatError::TooLong {
            field: "text",
            max: MAX_TEXT_BYTES,
        });
    }
    Ok(())
}

// - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
/// Accepts a lower-case BCP 47 subset.
///
/// The primary subtag has 2 to 8 letters. Each further subtag has 1 to 8 letters or digits.
fn check_language(tag: &str) -> Result<(), FormatError> {
    let mut parts = tag.split('-');
    let primary = parts.next().unwrap_or("");
    let primary_ok = (2..=8).contains(&primary.len()) && primary.bytes().all(|b| b.is_ascii_lowercase());
    let rest_ok =
        parts.all(|p| (1..=8).contains(&p.len()) && p.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit()));
    if primary_ok && rest_ok { Ok(()) } else { Err(FormatError::BadLanguage) }
}

// - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
#[cfg(test)]
mod unit_tests;
