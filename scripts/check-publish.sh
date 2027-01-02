#!/bin/sh
# Fails when any workspace package could be published (specification section 22).
set -eu
cd "$(dirname "$0")/.."

metadata=$(cargo metadata --no-deps --format-version 1)
packages=$(printf '%s' "$metadata" | grep -o '"publish":\[[^]]*\]\|"publish":null' | wc -l | tr -d ' ')
closed=$(printf '%s' "$metadata" | grep -o '"publish":\[\]' | wc -l | tr -d ' ')
if [ "$packages" != "$closed" ]; then
    echo "check-publish: a workspace package is publishable" >&2
    exit 1
fi
echo "check-publish: $closed packages, none publishable"
