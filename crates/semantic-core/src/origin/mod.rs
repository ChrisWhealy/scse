//! Origin of a record: who supplied it, how, and when (section 5).

use crate::{error::FormatError, uri::MAX_URI_BYTES};

// - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
/// A stable, namespaced actor identifier such as `fixture:operator`.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct ActorRef(String);

// - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
impl ActorRef {
    /// Requires a non-empty namespace, a colon and a non-empty name.
    ///
    /// The key must not contain whitespace or control characters.
    pub fn new(key: impl Into<String>) -> Result<Self, FormatError> {
        let key = key.into();
        if key.len() > MAX_URI_BYTES {
            return Err(FormatError::TooLong {
                field: "actor",
                max: MAX_URI_BYTES,
            });
        }
        let namespaced = key.split_once(':').is_some_and(|(ns, name)| !ns.is_empty() && !name.is_empty());
        let plain = key.chars().all(|c| !c.is_control() && !c.is_whitespace());
        if namespaced && plain { Ok(Self(key)) } else { Err(FormatError::BadActor) }
    }

    // - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    /// Returns the key.
    pub fn key(&self) -> &str {
        &self.0
    }
}

// - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
/// How a record entered the map.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum OriginMethod {
    /// Entered by a person.
    Manual,
    /// Read from an external file.
    Imported,
    /// Produced by an extraction tool.
    Extracted,
    /// Produced by an inference step.
    Inferred,
}

// - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
/// A UTC time in the form `YYYY-MM-DDTHH:MM:SSZ`.
///
/// The core never reads a clock. Adapters supply every timestamp.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct Timestamp(String);

// - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
impl Timestamp {
    /// Checks the layout and the calendar values, including leap years.
    pub fn new(text: impl Into<String>) -> Result<Self, FormatError> {
        let text = text.into();
        if is_valid_timestamp(&text) {
            Ok(Self(text))
        } else {
            Err(FormatError::BadTimestamp)
        }
    }

    // - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    /// Returns the timestamp text.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

// - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
/// Supplied provenance of a record.
///
/// The actor is never inferred from content.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct Origin {
    actor: ActorRef,
    method: OriginMethod,
    recorded_at: Timestamp,
}

// - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
impl Origin {
    /// Combines already validated parts.
    pub const fn new(actor: ActorRef, method: OriginMethod, recorded_at: Timestamp) -> Self {
        Self { actor, method, recorded_at }
    }

    // - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    /// Returns the actor.
    pub const fn actor(&self) -> &ActorRef {
        &self.actor
    }

    // - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    /// Returns the method.
    pub const fn method(&self) -> OriginMethod {
        self.method
    }

    // - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    /// Returns the time the record was made.
    pub const fn recorded_at(&self) -> &Timestamp {
        &self.recorded_at
    }
}

// - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
/// Returns true for leap years in the Gregorian calendar.
const fn is_leap_year(year: u32) -> bool {
    (year.is_multiple_of(4) && !year.is_multiple_of(100)) || year.is_multiple_of(400)
}

// - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
/// Returns the number of days in a month, or 0 for an invalid month.
const fn days_in_month(year: u32, month: u32) -> u32 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if is_leap_year(year) => 29,
        2 => 28,
        _ => 0,
    }
}

// - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
/// Reads a fixed number of ASCII digits.
fn digits(bytes: &[u8]) -> Option<u32> {
    bytes
        .iter()
        .try_fold(0u32, |acc, &b| b.is_ascii_digit().then(|| acc * 10 + u32::from(b - b'0')))
}

// - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
/// Checks the layout `YYYY-MM-DDTHH:MM:SSZ` and the value ranges.
fn is_valid_timestamp(text: &str) -> bool {
    let b = text.as_bytes();
    if b.len() != 20 || b[4] != b'-' || b[7] != b'-' || b[10] != b'T' || b[13] != b':' || b[16] != b':' || b[19] != b'Z'
    {
        return false;
    }
    let fields = (
        digits(&b[0..4]),
        digits(&b[5..7]),
        digits(&b[8..10]),
        digits(&b[11..13]),
        digits(&b[14..16]),
        digits(&b[17..19]),
    );
    let (Some(year), Some(month), Some(day), Some(hour), Some(minute), Some(second)) = fields else {
        return false;
    };
    (1..=days_in_month(year, month)).contains(&day) && hour < 24 && minute < 60 && second < 60
}

// - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
#[cfg(test)]
mod unit_tests;
