# Roadmap

Legend: ✅ done and tested · 🟡 partial · ⬜ planned. Measured with `sn parity` and `scripts/check.sh`.

| M | Milestone | Status | Notes |
|---|---|---|---|
| M0 | Foundations: types, reflection, DOM, undo, Luau core, project format, templates, exe packing, editor skeleton, player, CLI | ✅ | 37/3186 reflected functions implemented (`sn parity`, unchanged since M0) |
| UI | Editor chrome ported from the reference layout: menu bar, top row + tabs, ribbon, egui_dock panels (Explorer / Properties / Output), Tabler icons, Studio-dark palette, headless screenshots | 🟡 | see docs/UI-PARITY.md |
| M1 | wgpu renderer (depth buffer, PBR materials with CC0 pack, shadows, sky/atmosphere, MSAA, transparency, Neon/Glass), egui_wgpu viewport | ✅ | `sn_render::gpu`, see docs/RENDERER.md. Verified on lavapipe (headless + real window); not on a hardware GPU. Not in scope yet: clouds, water, light grid, HSR, occlusion |
| M2 | `.rbxl/.rbxm/.rbxlx` import, Rojo-style project folders, path-based Instance refs in `.snplace` | ⬜ | file formats only, no network |
| M3 | Physics (rapier3d): anchoring, collisions, `Touched`, joints/constraints, `Raycast`, spatial queries, collision groups | ✅ | `crates/sn-physics`, checklist below |
| M4 | Players, Character, Humanoid (own controller), Camera, UserInputService/ContextActionService, Animator/Motor6D, own R15/R6 default avatar | ⬜ | CC0 assets, not Roblox's |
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
