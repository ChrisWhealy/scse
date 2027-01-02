#!/bin/sh
# Fails when a Rust, TOML, shell or workflow line is longer than 120 bytes.
# Counting bytes is stricter than counting characters, which is the safe direction.
# Markdown is exempt because it uses one sentence per line.
# rustfmt.toml is exempt because it is the reference option list copied from the other projects.
set -eu
cd "$(dirname "$0")/.."

files=$(LC_ALL=C git ls-files --cached --others --exclude-standard -- \
    '*.rs' '*.toml' '*.sh' '*.py' '*.yml' ':!rustfmt.toml')
long=$(printf '%s\n' "$files" | xargs grep -n -E '^.{121,}$' /dev/null || true)
if [ -n "$long" ]; then
    printf '%s\n' "$long" >&2
    echo "check-line-length: lines longer than 120 bytes" >&2
    exit 1
fi
echo "check-line-length: ok"
