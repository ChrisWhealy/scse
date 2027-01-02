# ADR 0005 — `sha2` dependency for SHA-256

- **Status:** Accepted
- **Owner:** Chris Whealy
- **Date:** 2 January 2027
- **Scope:** `semantic-core`, version 0.11 of `sha2`

## Decision

Use the external crate `sha2` to compute SHA-256.
The repository rules in `AGENTS.md` allow dependencies on vetted external crates.
`sha2` is such a crate.

## Reason

SHA-256 protects the journal, the snapshot digest and the transaction body digest.
A mistake in a hand-written hash would silenty break integrity checks.
The `sha2` crate is widely used, audited and maintained by the RustCrypto project.

## Consequences

- The first release of the core crate had its own SHA-256.
  This ADR replaces it.
- The crate adds a small group of RustCrypto dependencies.
  These are `digest`, `block-buffer`, `crypto-common`, `const-oid`, `hybrid-array`, `typenum`, `cfg-if`, `cpufeatures` and `libc`.
- SHA-1 for UUID version 5 uses the `sha1` crate from the same project (ADR 0006).
- The project crates still contain no `unsafe` code.
  Dependencies can contain it.
- Commit Cargo.lock so that builds use the audited versions.
