#!/usr/bin/env bash
# The tests with real nodes, which find each other on this computer and can't reach the real Freenet. FREENET_ARCHIVE is
# Freenet's release: $(nix build --no-link --print-out-paths .#freenet)
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
: "${FREENET_ARCHIVE:?the release of Freenet}"
cd "$here/../rust-lib/core"
cargo test --locked --test live --no-run
exec "$here/offline.sh" cargo test --locked --offline --test live -- --ignored "$@"
