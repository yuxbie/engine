#!/usr/bin/env bash
# Downloads the CC0 ambientCG sets listed in data/materials/sources.toml and packs them
# into data/materials/textures/ (colour+roughness, normal) at 256 px with the pack_materials example.
set -euo pipefail
cd "$(dirname "$0")/.."
work="${TMPDIR:-/tmp}/sentez-materials"
mkdir -p "$work" data/materials/textures
grep -E '^[A-Za-z]+ = ' data/materials/sources.toml | sed 's/ = "\(.*\)"/ \1/' > "$work/list.txt"
while read -r name id; do
  [ -d "$work/$id" ] && continue
  curl -sSL -o "$work/$id.zip" "https://ambientcg.com/get?file=${id}_1K-JPG.zip"
  mkdir -p "$work/$id" && unzip -q -o "$work/$id.zip" -d "$work/$id" && rm "$work/$id.zip"
done < "$work/list.txt"
cargo run -q --release -p sentez-render --example pack_materials -- "$work" "$work/list.txt" data/materials/textures
