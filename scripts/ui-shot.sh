#!/usr/bin/env bash
# Renders the editor to a PNG without a display or GPU (CPU rasteriser).
set -euo pipefail
cd "$(dirname "$0")/.."
out="${1:-docs/screenshots/studio.png}"
cargo run -q -p sn-studio -- examples/hello-world/game.snplace --screenshot "$out" --select Baseplate
