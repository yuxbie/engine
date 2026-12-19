# Gaps against the reference (rustudio)

How this list was made: the reference's module tree (`src/**`, `crates/**`, 559k lines of Rust), its
`docs/` (UI-PARITY, ENGINE-GAPS, STUDIO-PANELS, DEVELOPING), its built-in place templates
(`src/start_page/builtin.rs`), ribbon / menu labels and its self-test list were compared with this
repository. It is a module-level survey, **not a line-by-line read of the reference**; items are
refined when work on them starts. Reference code is GPL-3.0 and is never copied: only behaviour,
layout and numeric constants are taken.

Status: **done** · **partial** · **open** · **n/a** (Roblox-bound, out of scope by rule).

Baseline: the pin in `docs/REFERENCE.md` (**rustudio v0.10.4**, `a57bc23a`). The original survey
below predates any recorded pin, so its exact commit is indeterminate; §F is today's scan.

## A. Roblox-bound (out of scope: Roblox dependency)

Account sign-in and avatar (`account_*`, `rustudio-account`), Open/Save/Publish to Roblox
(`save_to_roblox`, `cloud_ui`, `project_ui` publish parts), Team Create (`collaborate_ui`,
`rustudio-net`), Toolbox cloud catalogue (`toolbox/*` network parts), Plugin store / Marketplace
(`plugin_store`), Roblox-hosted AI assistant, `rbxassetid://` resolving, group icons, cloud MCP,
Roblox asset downloads for the template textures (Baseplate `Texture`, proprietary sky images, SpawnLocation decal image).

## B. Engine / data model

| Item | Status | Notes |
|---|---|---|
| `Workspace.Camera` instance, `CurrentCamera`, editor camera sync (CFrame, Focus), game camera in Play | **done** | `sentez-dom/virtual_props.rs`, `sentez-studio/viewport/camera_sync.rs`, tested. Edit-mode `FieldOfView` is the Studio default 70 and is not yet driven from the instance |
| `Workspace.Terrain` in every place; Studio's Baseplate / Classic Baseplate / Flat Terrain / Empty templates (sizes, colours, Lighting Sky/Atmosphere/SunRays/Bloom/DepthOfField) | **done** | `data/templates/*.toml`, tested. Flat Terrain has no voxels yet (terrain editor, M8); Baseplate texture omitted; Sky uses the offline CC0 panorama (CREDITS.md) |
| Remaining default services of a Studio place (Chat, TextChatService, TweenService, AvatarSettings, ProximityPromptService, VoiceChatService, MaterialService, ...) | open | classes exist in the API dump; add to `default_services.toml` as their features land |
| Path-based Instance references in saved places (`Attachment0`, `Part0`, `CurrentCamera` ...) | **done** | Like rustudio v0.10.4 document indices, file-local IDs avoid name collisions. Resolve after creating the whole tree; out-of-selection targets become nil. Round-trip tests cover camera, primary part, weld and rope endpoints. |
| Constraint simulation tests: BallSocket, Prismatic, Cylindrical, Spring, Rope, Rod | **done** | `sentez-physics/tests/constraints.rs`; Cylindrical was mapped to Prismatic and now has its own joint |
| `Massless` | **done** | `sentez-physics/src/massless.rs`, tested |
| Collision groups saved in `.snplace` and loaded into Play | **done** | `DataModel::metadata("collision_groups")`, tested |
| Physics frame-time benchmark | **done** | `cargo run --release -p sentez-physics --example bench`, numbers in ROADMAP |
| Roblox error text (`Script:LINE: msg`, no `runtime error:` / traceback, also inside `pcall`/`xpcall`) | **done** | `error_text.rs`, prelude `pcall`, tested. The Output "Stack Begin / Stack End" block is not produced |
| `%g` printing of Vector3 / Vector2 / CFrame (all 12 numbers) / Color3 / UDim | **done** | `number_format.rs`, tested. Script numbers use the Luau VM's own formatting |
| Mesh parts, unions, EditableMesh/EditableImage, SurfaceAppearance | open | renderer draws MeshPart as a block |
| Terrain (voxels, editor, generation, water), Sound/Audio, particles, Lighting effects, GUI | open | M6/M7/M8 |
| Streaming, client/server VMs, networking | open | M5 |
| Plugin host (Studio plugin API), Studio MCP, file sync (Rojo-like), project folders | open | M8/M2 |

## C. Player, character, camera, input, animation

Quality update: Templates persist PlayerModule, Animate and six bootstrap modules as editable starter instances. Missing scripts are restored in Play; Animate publishes locomotion state only. Server Run has no LocalPlayer. Character spawning uses root clearance and upright rotation. Tests cover tilted pads, context controls, edit-state restoration and same-name overrides. Real mouse/keyboard feel is unverified.

M4 first part is implemented in the embedded `data/gameplay/*.luau` modules and `sentez-runtime`; CI runs every test on each commit. Live keyboard and mouse feel is unverified (headless input only).

| Item | Status | Evidence / note |
|---|---|---|
| `Players`, `LocalPlayer`, PlayerAdded/Removing, CharacterAdded/Removing, `LoadCharacter`, `SpawnLocation` (Neutral, TeamColor, Duration, ForceField), `RespawnTime`, `CharacterAutoLoads` | **done** | `data/gameplay/players.luau`, `sentez-runtime/tests/character.rs` |
| Original default avatar from data, StarterPlayer / StarterCharacter script cloning | **done** | `data/gameplay/avatar.luau`: 15 visible block parts, no remote appearance; CharacterAppearance beyond basics open |
| `Humanoid` controller on Rapier (WalkSpeed, JumpHeight/JumpPower, Health, states, `StateChanged`, `Died`, `MoveTo`, `TakeDamage`, `Sit`, `PlatformStand`, `AutoRotate`) | **done** | `data/gameplay/humanoid.luau`, `movement.luau`; tests in `sentez-luau/tests/runtime.rs`. Kinematic model pivots, not full dynamic joint response. Climbing and Swimming are explicit states only, no automatic ladder or water detection |
| Camera (`CameraType`, follow camera, zoom, obstruction, `CameraSubject`, `FieldOfView`, projection helpers) | **done** | `data/gameplay/camera.luau`; Edit-mode FOV not driven from the instance |
| `UserInputService`, `ContextActionService`, `Mouse`, `ClickDetector`, `ProximityPrompt` | **partial** | Prompts support immediate interaction only (no hold duration UI); no touch or gamepad |
| Default controls replaceable from StarterPlayerScripts | **done** | `data/gameplay/controls.luau` |
| Obby example and headless end-to-end test | **done** | `examples/obby`, `shots/m4-obby.png`, `character.rs` |
| Explorer / Properties for new classes | **done** | read-access filtering, icon coverage test over eleven gameplay classes |
| Animator / AnimationTrack / Animate, own animation set | open | next turn; the avatar is unanimated |
| Animation Editor (`anim_editor/*`), Rig Builder (`char_builder.rs`) | open | |
| 3D import (glTF/OBJ/FBX, `asset_manager/*`, skinned meshes) | open | |
| Example game templates, customisation guide | open | |

## D. Editor UI

| Item | Status |
|---|---|
| Shared chrome widgets, Output context filters and Properties editors | done (4.1–4.2) |
| Move/Scale soft snap, free drag, swept collision | done (4.3); oriented boxes, not mesh contacts; exact handle meshes open |
| Command Bar, Customize Shortcuts, Studio Settings | done for local controls (4.4); see UI-PARITY for supported settings and tests |
| New from template | done; local catalogue only |
| Start page | open (not required by the task) |
| A — central documents | implemented and headless-tested; duplicate full paths, pointer feel and GPU timings remain verification limits |
| G — frames | partial: constrained egui Float, not a detached OS window; real focus and resize unverified |
| B — editor scan | measured ribbon, panels, status and property changes; local-only catalogues and font substitution documented in UI-PARITY |
| Side-by-side screenshot scan against the reference | four Sentez captures; reference build blocked by missing pkg-config for ALSA |

## E. Panels and tools (Phase 3 in the task)

Asset Manager, Collision Groups editor, Game Settings (`game_settings_ui.rs`), Script Analysis /
Script Performance, Find All / Replace All, Selection Sets / Tags editor, Attributes editor, Align tool,
Constraint tool, Terrain editor, Material picker, Pivot editor, Style editor, Device Simulator / Controller
Emulator, MicroProfiler, Activity History, Object Browser, Task Scheduler: all **open**.

## F. Scan against rustudio v0.10.4 (2026-12-10)

Baseline: pin in `docs/REFERENCE.md` (`a57bc23a`, tag **v0.10.4**). The earlier survey above had no
recorded commit, so its baseline is **indeterminate**; this section is the "last scan" as of today.
Sources read: `docs/ENGINE-GAPS.md` (rounds 12–19, measured against Studio 0.749 with a fidelity
corpus), `docs/MECHANICS.md`, `docs/PROFILING.md`, `docs/STUDIO-PANELS.md`, `docs/UI-PARITY.md`,
plus `git log` from the pin and the 40 commits now on the reference `main` (v0.10.5-in-progress).

New items found (engine-side, non-Roblox). Nothing here is implemented yet.

| Item | Status | Notes / why it matters |
|---|---|---|
| `Content` datatype (`Content.none/fromUri/fromAssetId/fromObject`, `SourceType`) and every `*Content` property reading as one | open | Real games pass `Content` where we expect a string; reference is ahead here |
| `EditableMesh` / `EditableImage` (vertices, UVs, triangles, `ReadPixelsBuffer`) behaving instead of returning empty | open | Replaces our MeshPart/Union-as-block path for procedurally built meshes |
| Terrain voxels: `FillBlock`/`FillBall`/`FillCylinder`/`FillWedge`/`FillRegion`/`Clear`/`ReplaceMaterial`, `SetMaterialColor`/`GetMaterialColor`, `WriteVoxels`/`ReadVoxels` | open | Terrain is still visual-only; reference has editable, collidable voxels |
| Raycasts against terrain (material + normal on hit) | open | `WorldRoot:Raycast` ignores terrain today |
| `CFrame` lowercase aliases (`toAxisAngle`, `lerp`, `toEulerAngles*`, `toOrientation`), `Color3.lerp` | open | Roblox's real method list; cheap parity win |
| `UserSettings():IsUserFeatureEnabled` answering Studio's values | open | Every PlayerModule variant queries it; wrong answers change camera/controller behaviour |
| Attachment under `Bone`: `Bone.TransformedWorldCFrame`, attachment parenting parity | open | Needed once skinned meshes exist (M4-adjacent) |
| `Workspace.AuthorityMode` + `RunService:BindToSimulation` / `BindToAnimation`, fixed 60 Hz simulation | open | Only relevant with M5 server authority; recorded, not scheduled |
| `DataModel:BindToClose` | open | Cheap; reference added it this week |
| Input: `InputBinding.UIButton`, `TouchTap` on GuiObjects, `UserInputService` device flags under Test > Device Simulator | open | M4/M6 dependent; the device-table idea is worth copying as data |
| Mesh/union BVH and convex-hull rolling contact | open | We draw unions as blocks; physics uses blocks |
| Streaming binary `PropTemplate` / copy-on-write `PropMap` for instance property storage | open | A DOM-level performance idea; measure before adopting |
| Signal map / queue key interning, LIFO signal dispatch, parent-lock checks | open | Luau hot-path work; ours is unoptimised |
| `Ema`-free GPU frame budget: three-cascade light cells, "Wayland refresh pacing" | open | Overlaps Phase 2 of this task (idle CPU/GPU, vsync) |
| Studio panels still missing here that the reference has: Object Browser, MicroProfiler, Activity History, Script Analysis, Find All/Replace All, Tag/Attribute editors, Collision Groups editor, Device Simulator, Animation Editor, Rig Builder | open | Same list as §E; reference confirms the order of value |
| In-app theme customiser + colour picker addon pattern | open | Nice-to-have; the reference ships it as data-driven addons |
| Mode-dependent rendering quality auto-selection (mobile/low-power GPU caps, graphics slider) | open | We have static quality levels; the reference caps per device budget |

Roblox-bound commits in the same 40 (account, cloud, Team Create, Android/iOS/web shells, Roblox
asset caching, plugin marketplace, MCP bridges) stay out of scope per §A.

## G. Local editor quality follow-up

This section supersedes the older scan for changed features. Project folders and history are implemented without cloud services. The file picker is native; desktop interaction is unverified. Asset Manager supports PNG/JPEG, simple OBJ and WAV inventory. Non-image formats are not rendered or played by the catalog. Project image IDs resolve in the Studio GPU sky; the software reference painter and standalone pack are not equivalent. The generated Rust identifier gate is not an exhaustive scan for all tuning constants. The menu intentionally omits unsupported actions instead of promising publishing or multi-client emulation. Starter service copies are single-process and do not emulate every respawn flag. PERF.md shows measurements rather than a frame-rate guarantee.
