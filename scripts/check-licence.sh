#!/bin/sh
# Fails when a crate's LICENSE file differs from the top-level LICENSE.
# Each crate carries its own copy, because Cargo packages only files inside the crate directory.
set -eu
cd "$(dirname "$0")/.."

status=0
for crate in crates/*/; do
    if ! cmp -s LICENSE "${crate}LICENSE"; then
        echo "check-licence: ${crate}LICENSE differs from LICENSE or is missing" >&2
        status=1
    fi
done
[ "$status" -eq 0 ] && echo "check-licence: ok"
exit "$status"
