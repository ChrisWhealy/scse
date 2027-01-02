# SCSE — Subject-Centric Semantic Engine

* SCSE is a Rust proof of concept that uses ISO 13250-5 (Topic Map Reference Model) as the conceptual foundation;
* It is being developed to support bidirectional communication between a subject map and an LLM.

The governing document is the latest specification in docs/specifications/phase-1/.

## Status

The project is at stage S0.
Gates G0C, G0R and G0P are open.
The record is in docs/qualification/phase-1.md.

The `semantic-core` crate holds the primitive layer only.
This layer has hashes, UUIDs, identifiers, URIs, values and origins.
The other crates are empty.

## Build and check

The toolchain is pinned in rust-toolchain.toml.
Run `scripts/check.sh` to run every check that CI runs.

## Dependencies

The external crates are `sha2` and `sha1`, both from the RustCrypto project.
They compute SHA-256 and SHA-1 (see docs/decisions/0005-sha2-dependency.md and 0006-sha1-dependency.md).
UUIDs are implemented in the repository.
The planned next crates are `serde` and `serde_json`, for the DTO codec in stage S3.
