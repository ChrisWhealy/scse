# ADR 0006 — `sha1` dependency for UUID version 5

- **Status:** Accepted
- **Owner:** Chris Whealy
- **Date:** 2 January 2027
- **Scope:** `semantic-core`, version 0.11 of `sha1`

## Decision

Use the external crate `sha1` to compute SHA-1.
The repository rules in `AGENTS.md` allow dependencies on vetted external crates.
`sha1` is such a crate.

## Reason

UUID version 5 is defined in terms of SHA-1, so the core needs a SHA-1 function.
The owner decided to use vetted crates for all hash functions and to keep no hash code in the repository.
The `sha2` crate does not provide SHA-1.

## Consequences

- This ADR replaces the SHA-1 implementation of about 100 lines that the repository held earlier.
- The crate shares the `digest` family of crates with `sha2`, so it adds only `sha1` itself.
- The specification makes no security claim for SHA-1.
  UUID version 5 uses it to name values and not to protect them.
- The Appendix D vectors and the published SHA-1 test vectors remain as unit tests.
