#!/usr/bin/env bash
# Fails when a retired project name or crate prefix is still present anywhere in the tree.
# Intentional survivors: the .snplace / .snpak extensions and the SNPACK01 magic (file-format compatibility).
set -euo pipefail
cd "$(dirname "$0")/.."
old_a="brick""forge"
old_b="bf""place"
old_c="bf""pak"
old_d="BF""PACK"
old_e="\\bbf[-_]"
old_f="(^|[^A-Za-z0-9])(sn[-_]|SN_)|\\bsn\\b"
if grep -rIiE --exclude-dir=.git --exclude-dir=target --exclude-dir=node_modules --exclude=api-dump.json \
  "$old_a|$old_b|$old_c|$old_d|$old_e" . ; then
  echo "retired names found" >&2
  exit 1
fi
# .github/workflows is skipped until the pending copies in docs/pending-workflows are installed
# (the push token has no `workflow` scope); the pending copies themselves are checked.
if grep -rIE --exclude-dir=.git --exclude-dir=target --exclude-dir=node_modules --exclude-dir=workflows --exclude=api-dump.json \
  --exclude=check-names.sh "$old_f" . ; then
  echo "old sn prefix found (use sentez-, sentez_, SENTEZ_, sentez)" >&2
  exit 1
fi
if find crates -maxdepth 1 -name 'sn-*' | grep -q .; then
  echo "crate directory with old prefix" >&2
  exit 1
fi
echo "names: clean"
