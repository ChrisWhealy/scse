//! Errors raised while checking primitive values.
use std::fmt;

/// Stable code that the specification assigns to every malformed primitive (section 10).
pub const E_FORMAT: &str = "E_FORMAT";

// - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
/// A primitive value that breaks a format rule.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum FormatError {
    /// A UUID is not in lower-case hyphenated form.
    BadUuid,
    /// An identifier is the nil UUID.
    NilId,
    /// A URI breaks the PoC ASCII URI rules.
    BadUri(&'static str),
    /// A language tag is outside the supported BCP 47 subset.
    BadLanguage,
    /// A timestamp is not a valid UTC RFC 3339 time with second precision.
    BadTimestamp,
    /// An actor key is empty, too long or not namespaced.
    BadActor,
    /// A field is empty although the specification requires content.
    Empty(&'static str),
    /// A field is longer than its limit in bytes.
    TooLong {
        /// Name of the field.
        field: &'static str,
        /// Maximum length in bytes.
        max: usize,
    },
}

// - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
impl FormatError {
    /// Returns the stable error code.
    pub const fn code(&self) -> &'static str {
        E_FORMAT
    }
}

// - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
impl fmt::Display for FormatError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{E_FORMAT}: ")?;
        match self {
            Self::BadUuid => f.write_str("UUID must be lower-case and hyphenated"),
            Self::NilId => f.write_str("identifier must not be the nil UUID"),
            Self::BadUri(reason) => write!(f, "invalid URI: {reason}"),
            Self::BadLanguage => f.write_str("unsupported language tag"),
            Self::BadTimestamp => f.write_str("timestamp must be UTC RFC 3339 with second precision"),
            Self::BadActor => f.write_str("actor key must be a non-empty, namespaced string"),
            Self::Empty(field) => write!(f, "{field} must not be empty"),
            Self::TooLong { field, max } => write!(f, "{field} is longer than {max} bytes"),
        }
    }
}

// - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
impl std::error::Error for FormatError {}
