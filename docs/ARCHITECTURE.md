# Architecture

## Crates

```
sn-types        Vector3, CFrame, Color3, UDim2, EnumValue, InstanceId, Variant        (no deps but glam/serde)
sn-reflection   ClassDb from data/api/api-dump.json + defaults: classes, members, enums, inheritance
sn-dom          DataModel: Instance tree, services, change events (DomEvent), undo History, virtual props
sn-luau         Real Luau VM (mlua): Instance userdata, signals, task scheduler, datatypes, Enum, API registry
sn-render       Scene extraction, Studio-style camera, picking, reference software renderer, egui painter
sn-project      .snplace format, templates (TOML), text property parser, exe packing (.exe export)
sn-runtime      Game = DataModel + Luau in Play mode, headless; used by player, CLI, tests
sn-studio       The editor (egui): session, panels, viewport, script editor, data-driven menus
sn-player       The executable that ships with a game (reads its embedded place)
sn-cli          `sn`: parity, new, run, stats, build — for humans, CI and AI agents
```

Dependency direction is strictly downward (see AGENTS.md rule 3).

## Data flow

```
 data/api/*.json ──► sn-reflection ──► sn-dom ◄── sn-project (.snplace, templates)
                                         │ DomEvent queue
                    ┌────────────────────┼────────────────────┐
                    ▼                    ▼                    ▼
                sn-luau (signals)    sn-render (Scene)    sn-studio panels
```

* **One source of truth**: `DataModel`. Luau, the editor and the renderer all read/write it.
* **Events, not callbacks**: mutations push `DomEvent`s; `sn-luau` turns them into
  `ChildAdded`, `Changed`, `AncestryChanged`… on `LuauRuntime::step`/`pump` (deferred, like Roblox's
  default signal behaviour).
* **Undo**: `begin_recording` / `end_recording` capture reversible ops (`SetProperty`, `SetParent`);
  the editor wraps edits in `EditorSession::edit`, with drag/typing merging.
* **Play mode**: the editor snapshots the DataModel (`Clone`), runs scripts on the live model and
  restores the snapshot on Stop — Studio's behaviour without a second process.

## Luau member resolution (`sn-luau/src/instance.rs`)
`inst.Key` → (1) Rust registry `api/*` → (2) Luau methods in `prelude.luau` → (3) reflected member
(property / event / unimplemented function) → (4) child named `Key` → error with Roblox's wording.
Writes go through `DataModel::set_property`, which type-checks against reflection.

## Networking (planned, M5)
Single-process Play simulates server+client in one VM today (`RunService:IsServer()` is true and
`IsClient()` is true). M5 splits them into two VMs with RemoteEvent/RemoteFunction over an in-process
channel, then the same protocol over UDP (own protocol; no Roblox servers) for dedicated servers.

## Rendering (M1 in progress)
`sn-render::Scene` + `Camera` are the contract. Backends:
* `sn-render::depth` (done): CPU reference renderer with a depth buffer, sun shadow map (PCF), sky, 2x2
  supersampling. Headless and deterministic; the editor viewport and `sn-studio --screenshot` use it.
* `sn-render::raster` + `egui_paint` (legacy): painter's-algorithm polygons, still used by `sn-player`.
* wgpu backend (planned): PBR materials with our own CC0 texture pack, hardware MSAA, atmosphere, egui_wgpu
  viewport. It will be compared against the `depth` images (M10).

## Distribution
`sn build` / File ▸ Export appends the place to `sn-player` as
`[exe][payload][len][SNPACK01]`. Steam: see `docs/PLAN.md` §9 (Steamworks as an optional crate feature
exposed to Luau as a Sentez Engine-specific `SteamService`).

## Editor UI (`sn-studio`)
```
config/    typed loaders for data/**            ui/        palette, fonts, Tabler icons
chrome/    menu bar, top row, ribbon            dock/      egui_dock layout built from layout.toml
panels/    Explorer, Properties, Output         actions/   action state, shortcuts, handlers
snapshot/  egui -> CPU rasterizer -> PNG        cli.rs     sn-studio flags
gizmo/     Move/Scale/Rotate maths + paint      ui/widgets shared controls (cell, checkbox, drop-down …)
viewport/  camera input, outline, transform tool
```
Menus and the ribbon are drawn from `menus.toml` / `ribbon.toml`; an item is greyed (`disabled = true`) until its
handler exists, and a test fails if an enabled item has no handler. `sn-studio --screenshot` renders the real UI
through egui without a window or GPU, so a change can be checked by looking at the PNG.
