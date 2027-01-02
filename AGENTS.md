# Working rules for this repository

## Source of Truth

The current specification is the highest-numbered PDF in docs/specifications/phase-1/.
The specification says which stage and gate allow each piece of work.

* Do not implement scored semantics before gates G0C and G0R pass.
* Do not implement Part 5 semantics before gate G0P passes.

## Coding Principles

* Project crates must not contain any `unsafe` code.
* The core crate does not perform any IO, does not read from a clock, random sources, the file system or the host environment.
* **Dependencies**
   * Wherever practically possible, avoid the use of external crates.
   * External crate dependencies are acceptable when:
      - The crate delivers a significant degree of functionality and is also considered to be "industry standard"; E.G. `serde` and `serde_json` etc.
      - The crate has been externally vetted (E.G `sha2`).
   * Write small units of functionality such as UUIDs and hashes in this repository instead of adding a crate.
   * Record every added dependency and the reason in docs/decisions/.
* **Unit Tests**
   * For any module that requires unit tests, those tests should be in a separate file called `unit_tests.rs`
   * If multiple modules in the same directory each require unit tests, these modules should be promoted to directories containing the files `mod.rs` and `unit_tests.rs`.

## Code Formatting

* Every line of code and every comment is at most 120 characters long.
  `.toml` files are an exception to this rule.
* Each `struct`, `enum`, `impl`, `fn` or `#[cfg(test)]` declaration is preceded by a decorator comment line composed of repeated pairs of `space hyphen` charatacters up until column 120.
* The above rule does not apply to the first function declared within an `impl`.
* All `use` statements avoid repeating crate prefixes.
   So instead of writing:
   ```
   use crate::error::FormatError;
   use crate::uuid::Uuid;
   ```
   Write:
   ```
   use crate::{error::FormatError, uuid::Uuid};
   ```

* Run `cargo fmt --all` to format code.

## Comments and documentation

Write in simplified technical English using principels derived from the ASD-STE100 standard (see <https://www.asd-ste100.org/> for details)

1. One idea per sentence.
2. Keep sentences to about 25 words.
   The hard limit is 30 words.
3. Use one verb instead of a verb phrase.
4. Avoid nominalisations.
   Write "analyse", not "perform an analysis".
5. Avoid phrasal verbs.
6. Avoid the use of run-on clauses unless such a clause does not violate any of the preceding rules.
7. Fill each comment line greedily up to column 120.
8. In Markdown files, put each sentence on its own line.
   Keep table rows on one line.

`scripts/check-comment-style.py` reports sentences over 30 words.
`scripts/check-line-length.sh` reports lines over 120 bytes.
The other rules need a reader.

## Checks

Run `scripts/check.sh` before every commit.
It runs formatting, lints, tests, documentation, the publish policy and the style checks.

Do not commit or push unless the owner asks.
