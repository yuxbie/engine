# M4 turn notes — character, camera and input

Status: done = code and tests on main with green CI; unverified = needs real keyboard, mouse or GPU hardware.
The sandbox had no cargo; verification is the CI run (`scripts/check.sh`) on every commit.

| # | Item | Status | Evidence |
|---|---|---|---|
| 0 | Script completion Tab/Enter acceptance, one undo step, caret, no stale popup | done | `script_editor/tests.rs` (18 tests), docs/SCRIPT-EDITOR.md; real typing feel unverified |
| 1 | Instance references in `.snplace` | done | `sentez-project/src/place.rs`, round-trip tests (camera, primary part, weld, rope) |
| 2 | Players, spawn selection, character lifecycle | done | `data/gameplay/players.luau`, `runtime/tests/character.rs` |
| 3 | Original avatar and StarterPlayer defaults from data | done | `data/gameplay/avatar.luau` |
| 4 | Humanoid controller on Rapier | done | `humanoid.luau`, `movement.luau`, `sentez-luau/tests/runtime.rs`; Climbing and Swimming are states only |
| 5 | Camera modes, follow camera, obstruction, projection | done | `camera.luau` |
| 6 | Input services | done | `input.luau`; live mouse and keyboard feel unverified |
| 7 | Replaceable default controls | done | `controls.luau` |
| 8 | Baseplate and obby end-to-end | done | `character.rs`, `examples/obby`, `shots/m4-obby.png` |
| 9 | Explorer and Properties parity | done | raw dump test over eleven gameplay classes |
| 10 | Docs | done | ROADMAP M4, GAPS §C, CHARACTER.md |
| 11 | Release | see git tags | triggered after the docs commit |

Next: Animator, AnimationTrack, Animate and an own animation set; then GUI (M6) and services (M7).
