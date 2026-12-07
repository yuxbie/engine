#!/usr/bin/env bash
# The gate every change must pass (also run by CI).
set -euo pipefail
cd "$(dirname "$0")/.."
bash scripts/check-names.sh
cargo fmt --all -- --check
cargo check --workspace --all-targets
cargo test --workspace
cargo run -q -p sentez-cli -- parity | sed -n 1p
