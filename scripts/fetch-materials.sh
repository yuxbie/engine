#!/usr/bin/env bash
# Regenerates the procedural material textures in data/materials/textures/ using tools/gen_textures.py.
set -euo pipefail
cd "$(dirname "$0")/.."
python3 tools/gen_textures.py data/materials/textures
