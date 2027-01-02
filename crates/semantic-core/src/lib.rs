//! Core types of the subject-centric semantic engine.
//!
//! This crate follows specification v1.6 of the Phase 1 proof of concept. It does not perform any IO, and it does not
//! read the clock, random sources, the file system or the host environment. Adapters supply identifiers, actors and
//! timestamps.
//!
//! The crate currently holds only the primitive layer of stage S1. This layer has hashes, UUIDs, identifiers, URIs,
//! values and origins. Work on records, the planner and identity logic starts after gates G0C and G0R pass.

pub mod error;
pub mod hash;
pub mod ids;
pub mod origin;
pub mod uri;
pub mod uuid;
pub mod value;

pub use error::{E_FORMAT, FormatError};
pub use ids::{AssertionId, DecisionId, EvidenceId, MapId, ProxyId, Revision, SourceId, TxId};
pub use origin::{ActorRef, Origin, OriginMethod, Timestamp};
pub use uri::AsciiUri;
pub use uuid::Uuid;
pub use value::{Text, Typed, Value};
