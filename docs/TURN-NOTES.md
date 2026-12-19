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

## Local project and runtime audit · baseline 2303aef

Reference a57bc23 (v0.10.4), read only. `src/start_page.rs` returns to templates and local history on Close; `src/project_ui.rs` separates parent folder and export options. `src/asset_manager/mod.rs` indexes DOM uses separately from browsing and import. `crates/rustudio-core/src/mech.rs` sets a 5 s respawn default; `docs/ENGINE-GAPS.md` distinguishes spawn placement from shield visuals. No `docs/MECHANICS.md` at this tag. No reference code or assets imported.

| Finding | Root cause / inspection | Remediation status |
|---|---|---|
| Launch silently opens a place | EditorSession::new always instantiates the first template | Home, folder validation, native picker and recent history implemented; native desktop interaction not tested |
| Stop restores the tree but not edit history | PlayState stores only model and runtime | Isolated edit state; Stop regression test |
| Default controls have no editable source instance | gameplay.rs evaluates seven sources directly | Explorer built-in sources and Play-only forks |
| Sky IDs have no effect on scene | API exposes six ContentId faces; scene.rs only reads orientation | Typed built-in IDs, eight GPU image layers, celestial controls and lavapipe pixel comparison |
| No project asset index | Studio session only stores place path | Docked offline catalog with image preview, import, usage selection and content picker |
| Placeholder file commands | menus.toml lists disabled actions | Pruned disabled commands and empty groups |

These are source findings, not claims of interactive reproduction. No unpushed local commits in the fresh clone.
Baseline check.sh passed including Clippy -D warnings. CLI hello-world 2 started one script and produced SpinningCube, Player1, Camera and Marker. Both runtime character tests passed. CLI reflection parity: 137/3186 functions.

### API identifier audit

The reference groups measurements in mech.rs. Here build-time names come from the versioned API dump, not the reference. On 8091179 vs this change, exact PascalCase class/property literals: 385 → 0 in the audit scope (Rust src, before the first cfg(test), excluding serde field annotations, raw strings and test files). CI enforces this metric. Other matches are review candidates, not eliminated: colors 8, keyboard 73, texture paths 8, dimensions 35. Luau API string references 53, key references 8, including embedded data. This is not a zero-hardcode claim.

### Session and editor comparison

Reference play.rs separates F8 server simulation from F5 Play. Run had incorrectly selected Play, and Pause was an inert top-row glyph. Run now omits client jobs, local player and render callbacks; Pause gates ticks; Stop restores edit state. StarterGui / StarterPack scripts previously ran against templates: they now start on PlayerGui / Backpack clones. ReplicatedStorage remains shared in one process, not a network replication boundary. Local executable export replaces remote Publish. Placeholder menu/ribbon actions and empty groups removed. Existing tests cover Explorer arrangement, property editing, undo, selection, drag and docking; they are not evidence of exhaustive manual parity. Output records pause/resume. Per-GUI ResetOnSpawn and true client isolation remain differences.
Performance: found full Explorer list copies and repeated property collection. Cached by project and revision; measured results including regressions in PERF.md.
Follow-up: legacy Open bypassed dirty-state confirmation. Use guarded native dialogs. Pause previously gated time only: release held inputs on pause, suppress client events until resumed, use editor camera in server Run. Tilted-pad regression verifies upright spawn and root clearance.

Release review: implementation and verification boundaries are in ROADMAP.md and GAPS.md §C/G. Publication is conditional on CI and verified release artifacts, not inferred from local tests.
