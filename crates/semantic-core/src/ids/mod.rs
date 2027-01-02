//! Identifier newtypes and the revision counter.
//!
//! Each identifier has its own type. The compiler therefore rejects one kind of reference where another kind is needed.
//! Every constructor rejects the nil UUID (invariant I02).

use std::{fmt, str::FromStr};

use crate::{error::FormatError, uuid::Uuid};

/// Defines one identifier newtype.
macro_rules! define_id {
    ($(#[$meta:meta])* $name:ident) => {
        // - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
        $(#[$meta])*
        #[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
        pub struct $name(Uuid);

        // - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
        impl $name {
            /// Wraps a UUID and rejects the nil value.
            pub fn new(uuid: Uuid) -> Result<Self, FormatError> {
                if uuid.is_nil() { Err(FormatError::NilId) } else { Ok(Self(uuid)) }
            }

            // - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
            /// Returns the underlying UUID.
            pub const fn uuid(&self) -> Uuid {
                self.0
            }
        }

        // - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                self.0.fmt(f)
            }
        }

        // - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
        impl FromStr for $name {
            type Err = FormatError;

            fn from_str(text: &str) -> Result<Self, FormatError> {
                Self::new(text.parse()?)
            }
        }
    };
}

define_id!(
    /// Durable local representative of a subject.
    ProxyId
);
define_id!(
    /// Identifier of one immutable assertion record.
    AssertionId
);
define_id!(
    /// Identifier of one evidence row.
    EvidenceId
);
define_id!(
    /// Identifier of one source descriptor.
    SourceId
);
define_id!(
    /// Identifier of one identity decision.
    DecisionId
);
define_id!(
    /// Identifier of one transaction.
    TxId
);
define_id!(
    /// Identifier of one subject map.
    MapId
);

// - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
/// Position of a commit in the journal.
///
/// The genesis state has revision 0.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct Revision(pub u64);

// - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
impl Revision {
    /// The genesis revision.
    pub const GENESIS: Self = Self(0);

    /// Returns the next revision, or `None` on overflow.
    pub const fn next(self) -> Option<Self> {
        match self.0.checked_add(1) {
            Some(value) => Some(Self(value)),
            None => None,
        }
    }

    // - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    /// Returns the previous revision, or `None` for genesis.
    pub const fn previous(self) -> Option<Self> {
        match self.0.checked_sub(1) {
            Some(value) => Some(Self(value)),
            None => None,
        }
    }
}

// - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
impl fmt::Display for Revision {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

// - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
#[cfg(test)]
mod unit_tests;
