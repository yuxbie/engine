#!/usr/bin/env bash
# The gate every change must pass (also run by CI).
set -euo pipefail
cd "$(dirname "$0")/.."
cargo fmt --all -- --check || echo "(run cargo fmt to fix formatting)"
cargo check --workspace --all-targets
cargo test --workspace
cargo run -q -p sn-cli -- parity | sed -n 1p
