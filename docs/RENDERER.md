# Renderer (M1)

Two backends consume the same contract (`sentez_render::Scene` + `sentez_render::Camera`):

* `sentez_render::depth` — CPU reference renderer. Deterministic, used for headless editor screenshots and as the
  comparison baseline in tests.
* `sentez_render::gpu` (feature `gpu`) — the wgpu renderer used by the Studio viewport.

## Module map (`crates/sentez-render/src/gpu/`)

| File | Responsibility |
|---|---|
| `settings.rs` | quality levels, mesh detail, atmosphere constants from `data/config/render_quality.toml` |
| `material_table.rs` | per-material behaviour from `data/materials/materials.toml` (kind, roughness, metalness, tile size, emissive) |
| `texture_pack.rs` | embedded CC0 textures -> two texture arrays with CPU-built mip chains |
| `geometry.rs` | unit meshes (Block / Ball / Cylinder / Wedge) with normals |
| `instances.rs` | `Scene` -> instance buffer: opaque grouped by shape, transparent sorted far-to-near |
| `shadow_fit.rs` | camera-following orthographic sun matrix, texel snapped |
| `globals.rs` | per-frame uniform block, sky colours from sun elevation |
| `pipelines.rs`, `targets.rs`, `resources.rs` | layouts + pipelines, size-dependent targets, device-lifetime objects |
| `frame.rs` | pass recording |
| `renderer.rs` | `GpuRenderer`: owns everything, `render(scene, camera, w, h)` |
| `headless.rs` | window-less device + read-back (tests, screenshots) |
| `shaders/*.wgsl`, `shaders.rs` | WGSL building blocks and their concatenation |

## Pass order

1. **Sun shadow**: depth-only, 1024–4096 px map (quality), opaque casters plus transparent ones with alpha > 0.5 whose material
   `casts_shadow`. Skipped when the sun is below the horizon.
2. **Scene** (MSAA x4 where supported, reversed-Z `Depth32Float`, `Rgba16Float` HDR): opaque parts -> sky at the far plane
   (depth-tested, so it only fills uncovered pixels) -> transparent parts (premultiplied alpha, no depth write, far to near).
3. **Post**: 24-tap bloom over the HDR excess, exposure, Khronos PBR-Neutral tonemap, sRGB encode into an `Rgba8Unorm` texture.
4. egui shows that texture (`egui_wgpu::Renderer::register_native_texture`).

Bind group 0 (single group): globals, material table, shadow depth + comparison sampler, albedo array, normal array, material sampler.

## Materials and textures

* Material names are the Roblox `Material` enum items from the API dump; behaviour is data (`materials.toml`):
  `kind = standard | neon | glass | forcefield`, `roughness` / `roughness_scale`, `metalness`, `tile_studs`, `reflectance`,
  `emissive`, `casts_shadow`. Unlisted items fall back through `[alias]` to Plastic.
* 38 textured materials use ambientCG sets (CC0, ids in `data/materials/sources.toml`, credits in `CREDITS.md`). They are
  fetched and packed to 256 px by `scripts/fetch-materials.sh`: `<Name>.color.png` (RGB albedo, roughness in alpha) and
  `<Name>.normal.png` (x, y; z is rebuilt). `build.rs` embeds whatever is in `data/materials/textures/`, so adding a material is
  a data change plus a re-run of the script.
* Texture coordinates are projected from the face axis in object space, one tile per `tile_studs` studs, so a texel keeps its size
  when a part is scaled. The part colour tints the texture normalised by the texture's average colour.
* Neon: unlit `colour * emissive` (HDR, so it blooms). Glass: tinted body, Fresnel sky reflection, sun highlight not attenuated by
  alpha. ForceField: rim-weighted additive-looking glow. Transparency is `1 - alpha` for every kind.

## Quality levels

`Low` (no MSAA, 1024 shadow map, no PCF, no bloom), `Medium`, `High` (default), `Ultra` (4096 map, 16x anisotropy). `SENTEZ_RENDER_QUALITY`
selects one in the Studio; Studio Settings changes it live. MSAA is 1 or 4 only: 2x is not guaranteed for `Rgba16Float` by WebGPU
(lavapipe rejects it), so requests are clamped to what `get_texture_format_features` reports.

## What was learned from the reference (behaviour, no code)

From `rustudio-render`: the viewport is an offscreen MSAA texture shown inside egui; a sun shadow map is rendered first, then
opaque -> sky -> transparent, and post effects last; materials come from a texture-pack table indexed per instance with colour /
normal / roughness maps in texture arrays; glass samples what is behind it and Neon relies on bloom; the quality profile is a
table of levels that switch MSAA, shadow tile size and post effects; the vendored egui-wgpu asks for Mailbox and falls back to Fifo.
Our design differs: one HDR target and a single post pass instead of multiple effect crates, analytic sky and environment
(no cubemap probe), our own WGSL and module layout. Not taken: clouds, water, light grid, HSR, occlusion culling, Roblox asset download.
Present mode is wgpu's `AutoVsync` (Fifo-class): the editor repaints on demand, so there is nothing to gain from Mailbox.

## GPU verification

| Attempt | Result |
|---|---|
| `apt-get install mesa-vulkan-drivers libvulkan1 vulkan-tools` (sudo works in the sandbox) + `VK_ICD_FILENAMES=.../lvp_icd.x86_64.json` | works: `vulkaninfo --summary` lists `llvmpipe (LLVM 15.0.6)`, Vulkan 1.3 |
| Headless wgpu on lavapipe (`Headless::new`) | works; `crates/sentez-render/tests/gpu_render.rs` renders PBR, shadow, transparency/Glass/Neon/ForceField, MSAA, night and resize/quality-switch scenes |
| Real eframe window (`sentez-studio`) under Xvfb with lavapipe | works; `shots/gpu-window-lavapipe.png` is the full editor with the wgpu viewport |
| Naga WGSL validation of all three shader modules | unit tests in `shaders.rs` |
| A real hardware GPU (NVIDIA / AMD / Intel / Apple) | **not available here, not verified**; the code uses only core WebGPU features |

Screenshots: `shots/gpu-*.png` (GPU) next to `shots/cpu-*.png` (CPU reference) for the same scenes. Regenerate with
`SENTEZ_SHOTS_DIR=shots cargo test -p sentez-render --features gpu --test gpu_render` (add `VK_ICD_FILENAMES` and `XDG_RUNTIME_DIR=/tmp`
on the sandbox).

## Phase 5 checklist

| Item | Status |
|---|---|
| wgpu backend + egui_wgpu viewport; viewport switched to it (CPU kept for headless) | done, verified on lavapipe (headless and real window) |
| GPU depth buffer (reversed-Z, 32-bit) | done, verified (occlusion in test scenes) |
| PBR materials (GGX, Smith, Schlick, env BRDF) | done, verified visually and by test |
| CC0 texture set mapped to the Roblox Material enum, data-driven, embedded in the exe | done (38 materials; `materials.toml`, `sources.toml`) |
| Sun shadows (PCF, normal offset, texel snapping) | done, verified |
| Sky / atmosphere (analytic sky, sun glow + disc, twilight, night, distance fog) | done, verified in day and night scenes |
| MSAA | done (x4, clamped to adapter support), verified by an edge-level test |
| Transparency | done, verified (colour tint through a translucent part) |
| Neon / Glass / ForceField behaviours | done, verified (Neon colour + bloom; glass in screenshot) |
| CPU backend kept for headless; same `Scene` / `Camera` contract | done |
| Single exe, no extra DLLs | done in code (wgpu loads Vulkan/GL/D3D12/Metal dynamically from the system); Windows build verified only through CI |
| Real hardware GPU frame time / feel | not verified (no hardware GPU in the sandbox) |
