# Gaps against the reference (rustudio)

How this list was made: the reference's module tree (`src/**`, `crates/**`, 559k lines of Rust), its
`docs/` (UI-PARITY, ENGINE-GAPS, STUDIO-PANELS, DEVELOPING), its built-in place templates
(`src/start_page/builtin.rs`), ribbon / menu labels and its self-test list were compared with this
repository. It is a module-level survey, **not a line-by-line read of the reference**; items are
refined when work on them starts. Reference code is GPL-3.0 and is never copied: only behaviour,
layout and numeric constants are taken.

Status: **done** · **partial** · **open** · **n/a** (Roblox-bound, out of scope by rule).

## A. Roblox-bound (out of scope: Roblox dependency)

Account sign-in and avatar (`account_*`, `rustudio-account`), Open/Save/Publish to Roblox
(`save_to_roblox`, `cloud_ui`, `project_ui` publish parts), Team Create (`collaborate_ui`,
`rustudio-net`), Toolbox cloud catalogue (`toolbox/*` network parts), Plugin store / Marketplace
(`plugin_store`), Roblox-hosted AI assistant, `rbxassetid://` resolving, group icons, cloud MCP,
Roblox asset downloads for the template textures (Baseplate `Texture`, Sky boxes, SpawnLocation decal image).

## B. Engine / data model

| Item | Status | Notes |
|---|---|---|
| `Workspace.Camera` instance, `CurrentCamera`, editor camera sync (CFrame, Focus), game camera in Play | **done** | `sentez-dom/virtual_props.rs`, `sentez-studio/viewport/camera_sync.rs`, tested. Edit-mode `FieldOfView` is the Studio default 70 and is not yet driven from the instance |
| `Workspace.Terrain` in every place; Studio's Baseplate / Classic Baseplate / Flat Terrain / Empty templates (sizes, colours, Lighting Sky/Atmosphere/SunRays/Bloom/DepthOfField) | **done** | `data/templates/*.toml`, tested. Flat Terrain has no voxels yet (terrain editor, M8); Baseplate texture and Sky textures are Roblox assets |
| Remaining default services of a Studio place (Chat, TextChatService, TweenService, AvatarSettings, ProximityPromptService, VoiceChatService, MaterialService, ...) | open | classes exist in the API dump; add to `default_services.toml` as their features land |
| Path-based Instance references in saved places (`Attachment0`, `Part0`, `CurrentCamera` ...) | **open** | `Ref` properties are skipped by `place.rs`; constraints/welds do not survive Save/Open. M2 |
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

## C. Player, character, camera, input, animation (Phase 2 in the task)

All **open**. Nothing of M4 exists yet: `Players.LocalPlayer`, Character loading, `Humanoid` controller,
`PlayerModule`/`Animate` default scripts, `StarterPlayer` behaviour, CameraType modes, `UserInputService`,
`ContextActionService`, `Mouse`, ProximityPrompt/ClickDetector, Animator/AnimationTrack/Motor6D animation,
Animation Editor (`anim_editor/*`, 30 files in the reference), Rig Builder (`char_builder.rs`),
3D import (glTF/OBJ/FBX, `asset_manager/*`, skinned meshes), example game templates, customisation guide.

## D. Editor UI

| Item | Status |
|---|---|
| Menu bar, ribbon, tabs, status bar, Output, dock tabs, context menus on the shared `ui/widgets` layer | open (Explorer/Properties/Output/menus still draw themselves) |
| Output: context filter (Server/Client/Studio) and other filters | open |
| Properties: Instance reference picker, slider rows, per-row reset, BrickColor/Font/NumberRange/NumberSequence/ColorSequence/Rect/Ray/Faces/Axes editors | open |
| Gizmos: soft snap to neighbours, free part drag (`part_drag.rs`), collision-aware drag, Studio handle meshes | open |
| Command Bar (`command_bar.rs`), Customize Shortcuts (`shortcuts.rs`), Studio Settings (`studio_settings.rs`) | open |
| "New from template" picker (File > New always opens the first template) | open |
| Start page | open (not required by the task) |
| Side-by-side screenshot scan against the reference | open |

## E. Panels and tools (Phase 3 in the task)

Asset Manager, Collision Groups editor, Game Settings (`game_settings_ui.rs`), Script Analysis /
Script Performance, Find All / Replace All, Selection Sets / Tags editor, Attributes editor, Align tool,
Constraint tool, Terrain editor, Material picker, Pivot editor, Style editor, Device Simulator / Controller
Emulator, MicroProfiler, Activity History, Object Browser, Task Scheduler: all **open**.
