#!/usr/bin/env bash
# Regenerates the editor screenshots in shots/ with the headless renderer (no window, no GPU).
set -euo pipefail
cd "$(dirname "$0")/.."
cargo build -q -p sentez-studio
studio=target/debug/sentez-studio
place=examples/hello-world/game.snplace
mkdir -p shots
$studio $place --screenshot shots/01-editor-home.png --play 2 --expand Workspace --select SpinningCube
$studio $place --screenshot shots/02-file-menu.png --click 14,8 --expand Workspace
$studio $place --screenshot shots/03-model-tab.png --tab Model --expand Workspace
$studio $place --screenshot shots/04-script-tab.png --tab Script --select Baseplate --expand Workspace
