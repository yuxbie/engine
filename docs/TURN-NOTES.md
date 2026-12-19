# Viewport pass — build 14 baseline 3f944de

Behavior reference: rustudio v0.10.4 a57bc23, read only. No external code, shaders or assets imported.

| Item | Status | Evidence |
|---|---|---|
| Camera and capture (65531d5, runtime integration refined in 10856f4) | Implemented; native device feel unverified | Integration and lifecycle tests; Xvfb before, 24 settled samples and after all (610,500). No claim of sub-frame stability or native Windows, macOS or Wayland testing. |
| Selection (85b0747) | Implemented; GPU fill verified in software | Model, multi-part, hidden part, changed secondary ID and mixed mesh tests. Identical-camera pair in shots/gpu-selection-{off,on}.png: 1,943 different pixels. |
| Frame pacing and graph (10856f4) | Verified on Xvfb/Mesa only | PERF.md: 77.40 → 58.56 ms mean frame interval; 87.07 → 74.53 ms mean isolated input delay. F9 toggle, stationary CPU sample, shadow reuse and unchanged upload tests. |
| Hardware GPU, physical keyboard/mouse and native cursor lock | Code written, not verified | Virtual X11 input and software Vulkan cannot establish hardware behavior. |
| Publication | Check Actions against the exact main SHA | CI and release are external to this commit. Do not infer a successful release from local checks. |

## Previous audit

# Sentez audit — build 13 baseline ebf66b3

Read-only behavior reference: rustudio v0.10.4 a57bc23. No assets or source imported.

| Finding | Root cause | Change / evidence |
|---|---|---|
| Avatar shrinks during rotation | Repeated transpose-as-inverse on non-unit axes amplifies rounding; Size did not change | Rigid pivot and normalized interpolation. Baseplate WASD: LowerTorso axis 0.9381 at frame 40, RightFoot axis zero by frame 9999 before fix. Test checks local offsets, sizes and finite axes. |
| Reported desktop crash | No independent native panic in the headless reproduction; the captured backtrace was the rigidity assertion | Studio panic hook writes a forced trace under Sentez/logs in the user state directory and displays the location. Native dialog not manually exercised. |
| Earlier: script completion and reference persistence | Editor and serializer gaps | Script editor and place round-trip tests |
| Earlier: character lifecycle, input, camera | Player lifecycle and input routing | Gameplay modules, runtime obby/tilted spawn tests; physical keyboard feel unverified |
| Earlier: Pause and Run behaved as Play | Shared client event path | Server-only Run and held-key release on pause |
| Earlier: slow large scenes | Repeated tree and property collection | Revision caches; see PERF.md |
| Crowded Home form | One column mixed recent files and templates | New/Open/Recent rail, responsive cards and empty state |
| Flat asset catalog | Only a selected item decoded, no drag payload | Folder filters, cached thumbnails, details, usage links and Content drops |
| Missing modeling actions | Placeholder pruning removed menu entries | Model commands, grid and flag tools, formatter, local import and geometry export |
| Launch silently opens a place | EditorSession::new always instantiates the first template | Home, folder validation, native picker and recent history implemented; native desktop interaction not tested |
| Stop restores the tree but not edit history | PlayState stores only model and runtime | Isolated edit state; Stop regression test |
| Default controls have no editable source instance | gameplay.rs evaluates seven sources directly | Template instances, visible Play fallback, same-name precedence and restore action |
| Sky IDs have no effect on scene | API exposes six ContentId faces; scene.rs only reads orientation | Typed built-in IDs, eight GPU image layers, celestial controls and lavapipe pixel comparison |
| No project asset index | Studio session only stores place path | Docked offline catalog with image preview, import, usage selection and content picker |
| Placeholder file commands | menus.toml lists disabled actions | Pruned disabled commands and empty groups |


Historical API audit: 385 → 0 reflected production Rust literals within scripts/audit-data.py scope. See GAPS.md for platform differences. Release requires remote CI and artifacts.

## Reproduction index
The reference ENGINE-GAPS distinguishes measured control-place behavior from unsupported features. We use a local Baseplate instead. `scripts/shots.sh` reproduces `rigid-play.png`, `starter-instances.png`, `home-{720x560,1100x720,1600x900}.png`, `assets-{900x580,1400x800}.png`, and `model-actions.png`. During verification the initial asset pane inherited a horizontal layout and panicked on folder indentation; forcing vertical child layouts fixed it. `render_populated_browser` now exercises grid and list. The reference was read only, not executed. The captures are Sentez egui software rasterizations; GPU regression checks use a separate renderer harness.

Local Linux validation: `scripts/check.sh` (including warnings-as-errors Clippy) passed. The variable-step test checks every one of 10,000 frames, including pairwise axis orthogonality and actual movement, turn and jump. `SENTEZ_REQUIRE_GPU=1` with the lavapipe ICD passed 10/10 GPU tests, including sky-property capture and resize. This is not a physical mouse, keyboard or native dialog test.
