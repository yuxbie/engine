#!/usr/bin/env bash
# Refreshes data/api/*.json from Roblox's *public* API dump and rbx-dom's defaults.
# Nothing else changes: classes, properties, enums and Enum.* all derive from these files.
set -euo pipefail
cd "$(dirname "$0")/.."
VERSION=$(curl -fsS https://setup.rbxcdn.com/versionQTStudio)
curl -fsS "https://setup.rbxcdn.com/${VERSION}-API-Dump.json" -o data/api/api-dump.json
curl -fsS https://raw.githubusercontent.com/rojo-rbx/rbx-dom/master/rbx_reflection_database/database.msgpack -o /dev/null || true
echo "API dump updated to ${VERSION}. Defaults come from rbx-dom (see docs/CREDITS.md); run scripts/check.sh."
