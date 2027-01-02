#!/bin/sh
# Runs every local quality check that CI runs.
# Usage: scripts/check.sh
set -eu
cd "$(dirname "$0")/.."

cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps
scripts/check-publish.sh
scripts/check-licence.sh
scripts/check-line-length.sh
scripts/check-comment-style.py
