# Roadmap

Legend: ✅ done and tested · 🟡 partial · ⬜ planned. Measured with `sn parity` and `scripts/check.sh`.

| M | Milestone | Status | Notes |
|---|---|---|---|
| M0 | Foundations: types, reflection, DOM, undo, Luau core, project format, templates, exe packing, editor skeleton, player, CLI | ✅ | 37/3186 reflected functions implemented (`sn parity`, unchanged since M0) |
| UI | Editor chrome ported from the reference layout: menu bar, top row + tabs, ribbon, egui_dock panels (Explorer / Properties / Output), Tabler icons, Studio-dark palette, headless screenshots | 🟡 | see docs/UI-PARITY.md |
| M1 | wgpu renderer (depth buffer, PBR materials with CC0 pack, shadows, sky/atmosphere, MSAA, transparency, Neon/Glass), egui_wgpu viewport | ✅ | `sn_render::gpu`, see docs/RENDERER.md. Verified on lavapipe (headless + real window); not on a hardware GPU. Not in scope yet: clouds, water, light grid, HSR, occlusion |
| M2 | `.rbxl/.rbxm/.rbxlx` import, Rojo-style project folders, path-based Instance refs in `.snplace` | ⬜ | file formats only, no network |
| M3 | Physics (rapier3d): anchoring, collisions, `Touched`, joints/constraints, `Raycast`, spatial queries, collision groups | ⬜ | |
| M4 | Players, Character, Humanoid (own controller), Camera, UserInputService/ContextActionService, Animator/Motor6D, own R15/R6 default avatar | ⬜ | CC0 assets, not Roblox's |
| M5 | Client/Server VMs, RemoteEvent/RemoteFunction, replication filtering; then UDP networking for dedicated servers | ⬜ | |
| M6 | GUI: ScreenGui/Frame/TextLabel/ImageLabel/Buttons, UILayouts, Billboard/SurfaceGui | ⬜ | |
| M7 | TweenService, audio (Sound/SoundService), local DataStores, HttpService, ParticleEmitter, Terrain, Lighting effects | ⬜ | |
| M8 | Editor parity: Move/Scale/Rotate gizmos (🟡 implemented and unit-tested, see UI-PARITY), egui_dock layout, Toolbox (local library), terrain editor, plugin API, luau-lsp | 🟡 | Explorer, Properties, Output, script editor, Move tool exist |
| M9 | Distribution: `.snpak` assets, Windows/Linux/macOS targets, Steamworks feature + `SteamService`, icons/metadata | 🟡 | single-file exe packing works |
| M10 | Fidelity tooling: screenshot diffs vs references, `MECHANICS.md`-style tables, benchmarks | ⬜ | |

## Known limitations today
* The Studio viewport uses the wgpu renderer (CPU reference renderer for headless shots): one directional light, no clouds/water, no point lights. Parts are Block/Ball/Cylinder/Wedge only (MeshPart/Union draw as blocks).
* No physics: unanchored parts do not fall. No Character/Humanoid. No GUI objects.
* `require` cannot yield at module top level. Server/client are one VM.
* Instance-reference properties (`Ref`) are not saved yet.
* Undo of Play-mode edits is not implemented. Docking is persistent with floating windows (UI-PARITY phase 1); the Explorer and script editor were rebuilt (phases 2 and 3). UI phase 4 and the wgpu renderer (phase 5) are still open. Milestones M1 (wgpu) onwards have not been started in this session.
