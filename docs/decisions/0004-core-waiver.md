# ADR 0004 — scoped final-edition review waiver

- **Status:** Accepted — scoped waiver only
- **Owner and approver:** Chris Whealy
- **Approval date:** 30 December 2026
- **Evidence:** Asked explicitly whether CoreV1 development may begin after
  G0C and G0R pass, while Part 5-dependent work remains blocked until G0P,
  the owner replied “Approve the scoped waiver.”
- **Original approval reference:** Phase 1 v1.4 authoring PDF SHA-256
  `3c30506a9cd5094c92dedb07d0f9a336b9f676a6d7675545ecd683c178c9e648`.
- **Reviewed repository copy of v1.5:** SHA-256
  `25fcdd89f0fb08ea22afb2e14f64abbb2df7b3bd60c8a1657cffb33c057548ae`,
  verified against Git blob `7d96ce970f129e41391df99b6d2a5bdc63f77559`
  from commit `315116c018ed6ca7eb641f2d706f3c3feb6e9e9e`.
  The v1.5 pin records the reviewed fixed document, not a fresh or expanded
  waiver approval. The Git v1.4 PDF is a differently encoded copy of the
  same text (see SHA256SUMS).

## Decision and consequences

* Permit S1–S3 CoreV1 development only after G0C and G0R. Reserve but gate
* Property/Subclass, nonempty property rules and semantic-layer queries.
* Persist immutable capability profiles and retain replay of core_v1 maps.
* Do not implement or enable Part 5-dependent projection, ontology, navigation, merge algebra or legends until G0P and G2C pass.
* Version DTO changes explicitly; strict published-standard conformance remains a decision at G1.

The native identity, evidence and transactional/persistence mechanisms are independent of unverified final-edition semantics.
The committee draft does not establish the requirements of the published final standard.

## Acceptance evidence and outstanding work

The waiver is approved; this is not passage of G0C, G0R or G0P.
The owner elected on 31 December 2026 to untrack and ignore the ISO reference without rewriting public history.
Cleanup commit `8b7fbd8cc0fb6ed0bb201010c04268e71eb6e18f` removed the tracked reference and added the ignore rule; historical exposure remains.

Use v1.6 for current research protocol and scope. Repository, actual toolchain/CI checks and complete preregistration remain prerequisites.

No approval of G1, G2, G2-min or G2R is implied.
