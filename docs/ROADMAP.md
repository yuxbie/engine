# Roadmap

Legend: ✅ done and tested · 🟡 partial · ⬜ planned. Measured with `sentez parity` and `scripts/check.sh`.

| M | Milestone | Status | Notes |
|---|---|---|---|
| M0 | Foundations: types, reflection, DOM, undo, Luau core, project format, templates, exe packing, editor skeleton, player, CLI | ✅ | 37/3186 reflected functions implemented (`sentez parity`, unchanged since M0) |
| UI | Editor chrome ported from the reference layout: menu bar, top row + tabs, ribbon, egui_dock panels (Explorer / Properties / Output), Tabler icons, Studio-dark palette, headless screenshots | 🟡 | see docs/UI-PARITY.md |
| UI-A | Viewport and script navigation, open document layout, caret and scroll | ✅ | keyboard, layout and headless shared-leaf tests; live drag unverified |
| UI-G | Floating bounds, dialog dismissal, title and dock appearance | 🟡 | native separate-window Pop Out differs |
| UI-B | Ribbon and panel alignment, property filters and status metrics | 🟡 | reference capture requires pkg-config and ALSA; see UI-PARITY for gaps |
| M1 | wgpu renderer (depth buffer, PBR materials with CC0 pack, shadows, sky/atmosphere, MSAA, transparency, Neon/Glass), egui_wgpu viewport | ✅ | `sentez_render::gpu`, see docs/RENDERER.md. Verified on lavapipe (headless + real window); not on a hardware GPU. Not in scope yet: clouds, water, light grid, HSR, occlusion |
| M2 | `.rbxl/.rbxm/.rbxlx` import, Rojo-style project folders, path-based Instance refs in `.snplace` | ⬜ | file formats only, no network |
| M3 | Physics (rapier3d): anchoring, collisions, `Touched`, joints/constraints, `Raycast`, spatial queries, collision groups | ✅ | `crates/sentez-physics`, checklist below |
| M4 | Players, Character, Humanoid (own controller), Camera, UserInputService/ContextActionService, Animator/Motor6D, own R15/R6 default avatar | 🟡 | Players, avatar, Humanoid, camera, input, default controls and obby done (GAPS §C, CHARACTER.md); Animator/AnimationTrack/Animate still open |
| M5 | Client/Server VMs, RemoteEvent/RemoteFunction, replication filtering; then UDP networking for dedicated servers | ⬜ | |
| M6 | GUI: ScreenGui/Frame/TextLabel/ImageLabel/Buttons, UILayouts, Billboard/SurfaceGui | ⬜ | |
| M7 | TweenService, audio (Sound/SoundService), local DataStores, HttpService, ParticleEmitter, Terrain, Lighting effects | ⬜ | |
| M8 | Editor parity: Move/Scale/Rotate gizmos (🟡 implemented and unit-tested, see UI-PARITY), egui_dock layout, Toolbox (local library), terrain editor, plugin API, luau-lsp | 🟡 | Explorer, Properties, Output, script editor, Move tool exist |
| M9 | Distribution: `.snpak` assets, Windows/Linux/macOS targets, Steamworks feature + `SteamService`, icons/metadata | 🟡 | single-file exe packing works |
| M10 | Fidelity tooling: screenshot diffs vs references, `MECHANICS.md`-style tables, benchmarks | ⬜ | |

## Known limitations today
* The Studio viewport uses the wgpu renderer (CPU reference renderer for headless shots): one directional light, no clouds/water, no point lights. Parts are Block/Ball/Cylinder/Wedge only (MeshPart/Union draw as blocks).
* Physics runs only in Play (the editor never simulates; Stop restores the snapshot). No Character/Humanoid. No GUI objects.
* `require` cannot yield at module top level. Server/client are one VM.
* Instance-reference properties (`Ref`) are not saved yet.
* Undo of Play-mode edits is not implemented. Docking is persistent with floating windows (UI-PARITY phase 1); the Explorer and script editor were rebuilt (phases 2 and 3). UI phase 4 and the wgpu renderer (phase 5) are still open. Milestones M1 (wgpu) onwards have not been started in this session.

## Phase A (feedback)

| Item | Status |
|---|---|
| Feedback list | The "GERİ BİLDİRİM" section of the task was still the placeholder `<BURAYA yazacağım...>`; there were no items to fix. Nothing was invented. |

## Phase C checklist: Physics (M3)

| Item | Status |
|---|---|
| rapier3d world mirrored from Workspace (`PhysicsWorld::sync/step`), fixed 240 Hz steps, accumulator capped by `max_substeps_per_frame` | done (unit + Luau tests) |
| Anchored / unanchored bodies, gravity from `Workspace.Gravity` + `GravityDirection`, `FallenPartsDestroyHeight` | done (tests: fall + rest on floor, zero gravity, anchored stays) |
| Shapes: Block, Ball, Cylinder (X axis), Wedge (convex hull), MeshPart/Union as blocks (renderer does the same) | done |
| Collision: `CanCollide` (false = sensor, still touches), `CanTouch`, `CanQuery`, `Massless` flag read | done (`Massless` is read but does not change mass yet) |
| `Touched` / `TouchEnded` fired in Luau, `GetTouchingParts` | done (`physics_raycast_touched_and_gravity`) |
| Welds: `Weld`, `ManualWeld`, `Motor6D`, `Motor`, `Snap` (fixed joint at `C0`/`C1`, Part1 snapped on start), `WeldConstraint` | done (weld test); Motor6D `Transform` animation is Phase D |
| Constraints: `HingeConstraint` (limits, motor, servo), `BallSocketConstraint` (twist limits), `PrismaticConstraint`/`CylindricalConstraint` (limits, motor, servo), `SpringConstraint`, `RopeConstraint`, `RodConstraint`, `NoCollisionConstraint` | done (hinge swing + no-collision tested; the others are built through the same path, **not individually simulated in tests**; `Ball` cone `UpperAngle` limit is not applied) |
| `Workspace:Raycast` / `Blockcast` / `Spherecast` / `Shapecast` / `GetPartBoundsInBox` / `GetPartBoundsInRadius` / `GetPartsInPart` / `ArePartsTouchingOthers` / `BulkMoveTo` / `StepPhysics` | done (Rust + Luau tests) |
| `RaycastParams`, `OverlapParams`, `RaycastResult`, `PhysicalProperties` datatypes (filter lists with descendants, Include/Exclude, `CollisionGroup`, `RespectCanCollide`, `MaxParts`) | done; `IgnoreWater` is stored, water does not exist yet |
| Collision groups: `PhysicsService` / `WorldRoot` Register/Unregister/Rename/SetCollidable/AreCollidable/IsRegistered/GetRegistered/GetMax, 32-group limit | done (tests); groups are runtime-only, not saved in the place yet |
| `AssemblyLinearVelocity` / `AssemblyAngularVelocity` read and write, `CFrame` writes teleport | done (test) |
| `CustomPhysicalProperties` + material density/friction/elasticity table (`data/config/physics.toml`) | done |
| `BasePart`: `GetMass`, `ApplyImpulse`, `ApplyImpulseAtPosition`, `ApplyAngularImpulse`, `GetConnectedParts`, `GetJoints`, `GetNoCollisionConstraints`, `CanCollideWith`, `GetVelocityAtPosition`, `IsGrounded`, network-ownership methods (bookkeeping only), `Resize`, `GetClosestPointOnSurface`; `PVInstance:GetPivot/PivotTo` | done (Luau tests for several; `Resize`, `GetClosestPointOnSurface`, `GetJoints` are not covered by a test) |
| `Workspace:CalculateJump*`, `GetNumAwakeParts`, `GetServerTimeNow` | done |
| Sleeping + determinism | done: rapier sleeping, `enhanced-determinism`, fixed-step test compares two runs bit-for-bit |
| Play simulates, editor does not, Stop restores | done (`play_simulates_physics_and_stop_restores_the_scene`) |
| Frame time | not measured in a real window; 6 bodies at 240 Hz step in well under 1 ms in tests (no benchmark harness yet) |

## Phase I (API parity) so far

`sentez parity` now reports the percentage (`Roblox API functions implemented: N/3186 (x%)`). Added in this round, each with a Luau test:
`Instance` (FindFirstDescendant, GetDebugId, GetActor, IsPropertyModified, ResetPropertyToDefault), `Model` (GetBoundingBox, GetExtentsSize, MoveTo, TranslateBy), `HttpService` (JSONEncode/Decode (+Async), UrlEncode, GenerateGUID, GetHttpEnabled; requests fail with Roblox's "Http requests are not enabled" or `HttpError: ConnectFail`, never touching a network), `RunService` (BindToRenderStep, UnbindFromRenderStep, GetPhysicsStepId, IsResimulating, IsRunMode, IsTeamTest), and the physics members listed under Phase C.

| Item | Status |
|---|---|
| Parity percentage in the report | done |
| Each implemented member has a Luau test | done for the groups above |
| Parity toward 100 % (3186 reflected functions) | **not done**: well under 5 %; the remaining long tail (Players, Humanoid, UserInputService, TweenService, Terrain, ...) is open |
| Errors reaching scripts carry mlua's `runtime error:` prefix and a traceback inside `pcall` | **open** (known fidelity gap; Roblox shows the bare message) |
| `Vector3` / `CFrame` components print with f32 noise (`0.10000000149`) where Roblox prints `0.1` | **open** |

## Phase status

Next: physics and render behaviour checks, then side-by-side editor captures and M4 character/Humanoid/input. M1 now uses a 2 MiB offline Sky panorama alongside analytic atmosphere (RENDERER.md).

| Phase | Status |
|---|---|
| B UI 4.1–4.4 | implemented; desktop comparison pending |
| D  Players / Humanoid / Camera / input / Animator / default avatar | not started |
| E  GUI classes and rendering | not started |
| F  Toolbox, terrain editor, plugin API, type analysis | not started |
| G  rbxl/rbxm/rbxlx import, Rojo folders, saved Ref properties, TweenService, Sound, DataStore, particles, Lighting effects | not started |
| H  Client/Server VMs, UDP networking, `.snpak`, Steamworks, screenshot diffs, benchmarks | not started |

## Phase 0 checklist (scan and debts)

| Item | Status |
|---|---|
| 0a Reference scan written to `docs/GAPS.md` (Roblox-bound items separated) | done as a module-level survey, not a line-by-line read of 559k lines; GAPS.md says so |
| 0a Every non-Roblox gap implemented | **not done**: only the items marked done in GAPS.md (this session ran out of its tool budget; the rest is listed as open there) |
| 0b `Workspace.Camera` in Explorer / Properties, `workspace.CurrentCamera` returns it | done (unit-tested) |
| 0b Edit mode: editor camera <-> Camera CFrame/Focus both ways; Play: viewport follows the Camera instance | done (unit-tested; Play viewport not looked at in a real window) |
| 0b `FieldOfView` drives the editor view | not done (editor camera uses the style constant 70 = Studio default) |
| 0b Templates Baseplate / Classic Baseplate / Flat Terrain / Empty with Camera, Terrain, Lighting children as Studio | done (tested). Flat Terrain has no voxels (no terrain yet); Roblox-hosted textures omitted |
| 0b File > New template picker | done; tested with all four built-ins |
| 0c Simulation tests for BallSocket, Prismatic, Cylindrical, Spring, Rope, Rod | done |
| 0c `Massless` affects mass | done (tested) |
| 0c Collision groups saved/loaded in `.snplace` | done (tested, incl. Luau `PhysicsService` after load) |
| 0c Physics benchmark | done, below |
| 0d Roblox error text incl. `pcall` / `xpcall` | done (tested); stack block not emitted |
| 0d `%g` output of Vector3 / Vector2 / CFrame / Color3 / UDim | done (tested) |

### Physics benchmark (`cargo run --release -p sentez-physics --example bench`)

2 vCPU sandbox, boxes of 2 studs dropped as a grid on a floor, 300 frames of 1/60 s (four 240 Hz sub-steps per frame):

| boxes | mean ms | p95 ms | max ms |
|---|---|---|---|
| 100 | 1.14 | 2.00 | 2.23 |
| 500 | 9.71 | 13.73 | 15.39 |
| 1000 | 22.03 | 28.15 | 38.31 |
| 2000 | 45.81 | 56.33 | 64.51 |

Up to about 500 simultaneously awake dynamic parts the step fits a 60 fps frame on this machine; 1000 does not. Nothing has been optimised yet (no island-level sleeping tuning, no stepping-rate scaling).

## Phase 1 (UI), Phase 2 (M4 player/character/camera) and Phase 3

UI 4.1–4.4 implemented; live input feel and the reference screenshot sweep remain unverified. See `UI-PARITY.md` for the tested scope and `GAPS.md` C–E for future work. M4 status: see GAPS §C.

## Local editor quality pass after build-12

| Area | Verified implementation | Verification boundary |
|---|---|---|
| Projects | Home, native dialogs, templates, local folders, recent files, validation and legacy conversion | Folder round trips and unsaved guard tested; native desktop dialogs need interactive verification |
| Character | Forkable default sources, placement, Play isolation and camera tracking | Headless Play, obby, tilted pad, override and Stop tests; physical input feel unverified |
| Sky | Data-defined IDs and GPU layers | Reflected rows and Mesa pixel comparison; CPU path differs |
| Assets | Local catalog, preview, usage, copy/import and picker | Round trip tested for images; mesh/audio inventory is not playback |
| Data audit | Generated identifiers and CI check | Limited to documented scanner scope |
| Editor | Server Run, Pause, cloned GUI and pack, command pruning | Single VM, not complete Studio parity |
| Performance | Cached rows and merged properties | See PERF.md; no hardware GPU measurement |

Next milestones remain original animation, GUI, service coverage and code editor parity. Do not infer a published release from this document; verify the workflow's actual artifacts.
