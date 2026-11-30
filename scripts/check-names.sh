#!/usr/bin/env bash
# Fails when a retired project name is still present anywhere in the tree.
set -euo pipefail
cd "$(dirname "$0")/.."
old_a="brick""forge"
old_b="bf""place"
old_c="bf""pak"
old_d="BF""PACK"
old_e="\\bbf[-_]"
if grep -rIiE --exclude-dir=.git --exclude-dir=target --exclude-dir=node_modules --exclude=api-dump.json \
  "$old_a|$old_b|$old_c|$old_d|$old_e" . ; then
  echo "retired names found" >&2
  exit 1
fi
echo "names: clean"
