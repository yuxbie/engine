#!/usr/bin/env bash
# Lists reference (rustudio) commits newer than the commit pinned in docs/REFERENCE.md, grouped by area.
# Usage: scripts/ref-diff.sh [--repo DIR] > ref-diff.md      (or set OUT=file.md)
# Exit: 0 = compared (see "new commits" count), 2 = pin/repo problem, 3 = no pin found.
set -euo pipefail
cd "$(dirname "$0")/.."
root=$(pwd)
repo="${REF_REPO:-$root/../ref/rustudio}"
out="${OUT:-}"

while [ $# -gt 0 ]; do
  case "$1" in
    --repo) repo="$2"; shift 2 ;;
    --out) out="$2"; shift 2 ;;
    -h|--help) sed -n '2,6p' "$0"; exit 0 ;;
    *) echo "unknown argument: $1" >&2; exit 2 ;;
  esac
done

fail() { echo "ref-diff: $*" >&2; exit 2; }

pin=$(grep -oE '\*\*`[0-9a-f]{40}`\*\*' docs/REFERENCE.md | grep -oE '[0-9a-f]{40}' | head -n1 || true)
[ -n "$pin" ] || { echo "ref-diff: no 40-char commit pin in docs/REFERENCE.md" >&2; exit 3; }
version=$(grep -oE '\*\*v[0-9]+\.[0-9]+\.[0-9]+\*\*' docs/REFERENCE.md | head -n1 | tr -d '*' || true)

[ -d "$repo/.git" ] || fail "no reference clone at $repo (git clone https://github.com/rustudio-org/rustudio $repo)"
git -C "$repo" cat-file -e "$pin^{commit}" 2>/dev/null || fail "pinned commit $pin is not in $repo (git fetch --tags)"
git -C "$repo" rev-parse --verify --quiet origin/main >/dev/null || fail "$repo has no origin/main"

head=$(git -C "$repo" rev-parse origin/main)
count=$(git -C "$repo" rev-list --count "$pin..$head")

area_of() {
  case "$1" in
    */gizmo*|*/handles*|*/tools/*) echo "gizmo & tools" ;;
    */properties*) echo "properties" ;;
    */explorer*) echo "explorer" ;;
    */script_editor/*|*/editor/*|*/lsp*|*/analysis/*) echo "script editor" ;;
    */render*|*/shader*|*/wgsl*) echo "render" ;;
    */physics*|*/collision*|*/rapier*) echo "physics" ;;
    */ui/*|*/ribbon*|*/menu*|*/dock*|*/theme*|*/panels/*) echo "ui" ;;
    */engine/*|*/runtime/*|*/luau/*|*/dom/*|*/vm/*) echo "engine" ;;
    */mobile*|*/android*|*/ios*|*/wasm*|*/web/*) echo "platform (skip)" ;;
    *) echo "other" ;;
  esac
}

emit() { if [ -n "$out" ]; then printf '%s\n' "$1" >>"$out"; else printf '%s\n' "$1"; fi; }
if [ -n "$out" ]; then : >"$out"; fi

emit "# Reference diff"
emit ""
emit "- pinned: \`$pin\`${version:+ ($version)}"
emit "- reference main: \`$head\` ($(git -C "$repo" log -1 --format='%cs %h %s' "$head"))"
emit "- new commits: **$count**"
emit "- generated: $(date -u +%Y-%m-%dT%H:%M:%SZ)"
emit ""
if [ "$count" -eq 0 ]; then
  emit "Pinned commit is current; nothing to classify."
  exit 0
fi

emit "## Releases crossed"
emit ""
crossed=0
while read -r t; do
  [ -n "$t" ] || continue
  n=$(git -C "$repo" rev-list --count "$pin..$t")
  [ "$n" -gt 0 ] || continue
  crossed=1
  emit "- \`$t\` — $(git -C "$repo" log -1 --format='%cs' "$t") — $n commits"
done < <(git -C "$repo" tag --contains "$pin" --sort=v:refname 2>/dev/null || true)
[ "$crossed" = 1 ] || emit "- no release tag yet: main is ahead of the pinned tag"
emit ""

tmp=$(mktemp -d); trap 'rm -rf "$tmp"' EXIT
git -C "$repo" log --format='%H%x1f%cs%x1f%s' --name-only "$pin..$head" |
  awk -v dir="$tmp" 'BEGIN{RS="\n"; FS="\x1f"} /^$/{next} {
    if (NF==3) {
      if (file != "") close(file);
      c++; f=sprintf("%s/%04d", dir, c);
      print $0 > (f ".meta"); close(f ".meta");
      file=f ".files"
    }
    else if (file != "") { print >> file }
  } END { if (file != "") close(file) }'
declare -A groups=()
for meta in "$tmp"/*.meta; do
  [ -e "$meta" ] || continue
  IFS=$'\x1f' read -r sha date subject <"$meta"
  files=$(cat "${meta%.meta}.files" 2>/dev/null || true)
  main_area="other"
  while read -r f; do
    [ -n "$f" ] || continue
    a=$(area_of "$f")
    if [ "$main_area" = "other" ] && [ "$a" != "other" ] && [ "$a" != "platform (skip)" ]; then main_area="$a"; fi
  done <<<"$files"
  n=$(printf '%s\n' "$files" | grep -c . || true)
  if [ "$n" -eq 0 ]; then areas="merge"; else areas=$(printf '%s\n' "$files" | while read -r f; do [ -n "$f" ] && echo "$(area_of "$f")"; done | sort -u | paste -sd, - | sed 's/,/, /g'); fi
  entry="- \`${sha:0:8}\` $date — $subject _(${n:-0} files: ${areas:-merge})_"
  groups["$main_area"]+="$entry"$'\n'
done

order=("ui" "gizmo & tools" "properties" "explorer" "script editor" "render" "physics" "engine" "platform (skip)" "other")
for area in "${order[@]}"; do
  [ -n "${groups[$area]:-}" ] || continue
  emit "## $area"
  emit ""
  emit "$(printf '%s' "${groups[$area]}")"
  emit ""
done
exit 0
