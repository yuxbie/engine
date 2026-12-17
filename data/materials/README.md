# Material Texture Schema (`data/materials/textures/`)

`crates/sentez-render/build.rs` discovers every material texture in `data/materials/textures/` automatically from its file names. Adding or replacing a texture set that follows this schema requires **no Rust code changes**.

## 1. File names

For a Roblox `Enum.Material` item named `<MaterialName>` (matching `[material.<MaterialName>]` in `data/materials/materials.toml`):

| File | Required | Purpose | Supported PNG formats |
|---|---|---|---|
| `<MaterialName>.color.png` | **Yes** | Albedo map (sRGB) | `L` (1ch grayscale, preferred), `LA` (2ch), `RGB` (3ch), `RGBA` (4ch) |
| `<MaterialName>.normal.png` | Optional | Tangent-space normal map | `RGB` (3ch, preferred), `RGBA` (4ch), `LA` (2ch) — X=R, Y=G (Z is reconstructed) |
| `<MaterialName>.roughness.png` | Optional | Linear roughness map (`0..255` -> `0.0..1.0`) | `L` (1ch, preferred), `LA` (2ch), `RGB` (3ch), `RGBA` (4ch) |

If `<MaterialName>.normal.png` is omitted, a flat normal `(0, 0, 1)` is used.  
If `<MaterialName>.roughness.png` is omitted, a 4-channel `.color.png` alpha channel is used if present, otherwise a neutral roughness (`0.78`) scaled by `roughness_scale` is used.

## 2. Neutral grey albedo rule (`tint = "multiply"`)

Roblox parts are tinted by `Part.Color` at render time (`albedo = texture_linear * Part.Color_linear`).

* Author `.color.png` as **neutral grayscale (`R == G == B`)** with an sRGB mean around **`0.78` (~199/255)**.
  * Values near `0.78` leave headroom above `0.78` for highlights without clipping at `1.0`, while keeping white (`255, 255, 255`) and saturated `Part.Color` tints clean and bright instead of muddy or dark.
  * Avoid baked chromatic hue (e.g. yellow basalt, green grass) when `tint = "multiply"` is used, because multiplying coloured textures by a different `Part.Color` produces muddy/incorrect hues.
* For materials with intrinsic colour that should ignore or partially resist `Part.Color`, set `tint` in `data/materials/materials.toml`:
  * `tint = "multiply"` (default): `albedo = tex_linear * Part.Color_linear`.
  * `tint = "none"`: `albedo = tex_linear` (ignores `Part.Color`).
  * `tint = "mix"` (with `tint_strength = 0.0..1.0`, default `0.5`): `albedo = mix(tex_linear, tex_linear * Part.Color_linear, tint_strength)`.

## 3. Normal map orientation (OpenGL Y+)

All normal maps **must** use **OpenGL tangent space (+X right, +Y up, +Z out of surface)**:

* `+X` (`R > 128`): normal tilts toward the right edge of the image (`+U`).
* `+Y` (`G > 128`): normal tilts toward the **top** edge of the image (`-V`, OpenGL Y+).
* Do **not** use DirectX Y- normal maps (where `+Y` / green points downward) without flipping the green channel (`255 - G`).

## 4. Resolution, tiling, and embedding

* Recommended source size: **512 × 512** (power of two, seamlessly tileable horizontally and vertically, 8-bit PNG; 16-bit and indexed PNGs are also accepted and converted at build time).
* GPU texture arrays run at `512 × 512` with full mipmaps and anisotropic filtering (`anisotropy` in `data/config/render_quality.toml`).
* To keep the single-file executable compact, `materials.toml` may set `texture_size = 256` on isotropic fine-noise materials; `build.rs` downsamples to `256 × 256` and compresses all layers (BC4/BC5 + deflate), and `texture_pack.rs` upsamples back to the `512 × 512` array at load time.
* Per-material UV scale comes from `tile_studs` in `data/materials/materials.toml` (studs per texture repeat).

## 5. Regenerating the built-in procedural set

```sh
python3 tools/gen_textures.py data/materials/textures
```
