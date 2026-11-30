# Roadmap

Legend: ✅ done and tested · 🟡 partial · ⬜ planned. Measured with `sn parity` and `scripts/check.sh`.

| M | Milestone | Status | Notes |
|---|---|---|---|
| M0 | Foundations: types, reflection, DOM, undo, Luau core, project format, templates, exe packing, editor skeleton, player, CLI | ✅ | 37/3186 reflected functions implemented |
| M1 | wgpu renderer (depth buffer, PBR materials with CC0 pack, shadows, sky/atmosphere, MSAA), egui_wgpu viewport | ⬜ | replaces the software polygon backend |
| M2 | `.rbxl/.rbxm/.rbxlx` import, Rojo-style project folders, path-based Instance refs in `.snplace` | ⬜ | file formats only, no network |
| M3 | Physics (rapier3d): anchoring, collisions, `Touched`, joints/constraints, `Raycast`, spatial queries, collision groups | ⬜ | |
| M4 | Players, Character, Humanoid (own controller), Camera, UserInputService/ContextActionService, Animator/Motor6D, own R15/R6 default avatar | ⬜ | CC0 assets, not Roblox's |
| M5 | Client/Server VMs, RemoteEvent/RemoteFunction, replication filtering; then UDP networking for dedicated servers | ⬜ | |
| M6 | GUI: ScreenGui/Frame/TextLabel/ImageLabel/Buttons, UILayouts, Billboard/SurfaceGui | ⬜ | |
| M7 | TweenService, audio (Sound/SoundService), local DataStores, HttpService, ParticleEmitter, Terrain, Lighting effects | ⬜ | |
| UI | Studio-style editor chrome: menu bar, run controls, ribbon tabs, egui_dock layout, Explorer, Properties, Output; data-driven; headless PNG screenshots | 🟡 | see `docs/UI-PARITY.md` for what is and is not matched |
| M8 | Editor parity: Move/Scale/Rotate gizmos (Move 🟡), egui_dock layout, Toolbox (local library), terrain editor, plugin API, luau-lsp | 🟡 | Explorer, Properties, Output, script editor, Move tool exist |
| M9 | Distribution: `.snpak` assets, Windows/Linux/macOS targets, Steamworks feature + `SteamService`, icons/metadata | 🟡 | single-file exe packing works |
| M10 | Fidelity tooling: screenshot diffs vs references, `MECHANICS.md`-style tables, benchmarks | ⬜ | |

## Known limitations today (M0)
* Viewport uses a painter's-algorithm software renderer → incorrect for interpenetrating geometry; no textures,
  shadows or materials. Parts are Block/Ball/Cylinder/Wedge only (MeshPart/Union draw as blocks).
* No physics: unanchored parts do not fall. No Character/Humanoid. No GUI objects.
* `require` cannot yield at module top level. Server/client are one VM.
* Instance-reference properties (`Ref`) are not saved yet.
* Scale/Rotate tools, docking, undo of Play-mode edits are not implemented.
