# AGENTS.md — how to work on Sentez Engine

Read this first. It is short on purpose. Architecture: `docs/ARCHITECTURE.md`. Plan: `docs/PLAN.md`.

## Golden rules
1. **No hard-coded Roblox knowledge in Rust.** Classes, properties, enums, defaults come from
   `data/api/*.json` through `sentez-reflection`. Colours, menus, icons, templates, script containers,
   insertable objects live in `data/**` (TOML). If you type a class name in Rust, ask whether it
   belongs in a data file.
2. **Reflection says what exists, the registry says what is implemented.** A reflected function with
   no implementation must *fail loudly* (`X.Y is not implemented in Sentez Engine yet`). Never stub silently.
3. **Layering is one-way**: `sentez-types → sentez-reflection → sentez-dom → sentez-physics → sentez-luau / sentez-render → sentez-runtime →
   sentez-studio / sentez-player / sentez-cli`. A lower crate never imports a higher one. `sentez-dom` knows nothing
   about Luau, rendering or egui.
4. **Nothing talks to Roblox.** No Roblox URLs at runtime, no Roblox assets in the repo.
5. **Every change ships with a test.** Prefer a Luau script test in `crates/sentez-luau/tests/`.

## Verify
```sh
scripts/check.sh                                   # fmt + check + all tests
cargo run -p sentez-cli -- run examples/hello-world/game.snplace 2   # headless end-to-end
cargo run -p sentez-cli -- parity Instance             # per-class API coverage
scripts/shots.sh                                   # headless editor screenshots -> shots/*.png (look at them)
SENTEZ_SHOTS_DIR=shots cargo test -p sentez-render --features gpu --test gpu_render   # GPU scenes (needs an adapter; lavapipe works)
```

## Recipes
| I want to…                           | Edit                                                                             |
|--------------------------------------|----------------------------------------------------------------------------------|
| Implement a method (`Part:GetMass`)   | `crates/sentez-luau/src/api/<class>.rs`: write `fn(&Lua,&InstanceRef,MultiValue)`, add to `register` |
| …that must yield (`WaitForChild`)     | `crates/sentez-luau/src/luau/prelude.luau`, under `methods.<Class>.<Name>`           |
| Add a global (`TweenInfo.new`)        | `crates/sentez-luau/src/globals.rs` or a new `datatypes/*.rs` for userdata types     |
| Add a datatype (`Rect`, `Ray`)        | `sentez-types` struct + `Variant` arm → `sentez-luau/src/datatypes/` + `convert.rs`      |
| Computed property (`Position`↔CFrame) | `crates/sentez-dom/src/virtual_props.rs`                                             |
| Fire a script event from Rust         | `sentez_luau::signals::fire(lua, shared, owner_id, "EventName", args)`               |
| Change the menu bar                   | `data/config/menus.toml` (+ a handler arm in `sentez-studio/src/actions/dispatch.rs`) |
| Change the top row / ribbon buttons   | `data/config/ribbon.toml`; icon tints in `data/theme/icon_colors.toml`           |
| Verify a central script tab | `cargo run -p sentez-studio -- examples/hello-world/game.snplace --open-script ServerScriptService.Main --screenshot shots/ours-script.png`; navigation and snapshots in `dock/documents.rs` |
| Change the default dock layout        | `data/config/layout.toml`                                                         |
| Change an Explorer class icon         | `data/theme/class_icons.toml` (Tabler glyph name + colour)                        |
| Add an editor panel                   | file in `sentez-studio/src/panels/`, field + arm in `panels/mod.rs`, `[[panel]]` in `layout.toml` |
| Add a property editor type            | `sentez-studio/src/panels/properties/editors.rs` (+ `components.rs` for compound values) |
| Change Properties order / categories  | `data/config/properties.toml`                                                    |
| Change gizmo look, sizes, snap defaults | `data/config/gizmo.toml`; logic in `sentez-studio/src/gizmo/`                       |
| Change which classes the Insert Object popup offers where | `data/config/insertables.toml` (`restrict` / `only` / `category_rule`); logic in `sentez-studio/src/parenting.rs` |
| Change Explorer order / drag timings | `data/config/explorer.toml` |
| Script editor completion data the API dump lacks (libraries, globals, signatures) | `data/config/script_types.toml`; editor colours in `data/theme/luau_syntax.toml` |
| Change a material's look / behaviour | `data/materials/materials.toml`; textures: `data/materials/README.md` + `tools/gen_textures.py` |
| Update the offline sky | `data/skies/`, `CREDITS.md`, `docs/RENDERER.md`; run GPU test `panorama_times` with `SENTEZ_REQUIRE_GPU=1` |
| Change placement constraints | `gizmo/part_drag.rs`, `viewport/transform_tool.rs` |
| Change command input, key bindings, editor preferences or new-place flow | Studio `command_bar.rs`, `shortcuts.rs`, `studio_settings.rs`, `template_picker.rs` |
| Change render quality levels / atmosphere | `data/config/render_quality.toml`; shaders in `sentez-render/src/gpu/shaders/` |
| Tune physics, material density/friction, joint class mapping | `data/config/physics.toml`; engine in `crates/sentez-physics/` (world, joints, queries, groups) |
| Add a physics-facing Luau member | `sentez-luau/src/api/physics_world.rs` (WorldRoot / PhysicsService) or `physics_part.rs` (BasePart) |
| Fix a default the API dump omits | `data/api/default-overrides.json` |
| Add a shared control                  | `sentez-studio/src/ui/widgets/` (never hand-draw controls in a panel)                |
| Add a shortcut without a menu entry   | `data/config/shortcuts.toml`                                                     |
| Add a new-place template              | `data/templates/x.toml` + list it in `sentez-project/src/templates.rs`               |
| Change theme / viewport look          | `data/theme/*.toml` (palette and every UI metric live in `studio_dark.toml`)     |
| See what the editor looks like        | `sentez-studio [place] --screenshot out.png [--tool move|scale|rotate|transform] [--pivot local|world|selection] [--tab Model] [--click x,y] [--select Name] [--expand A,B] [--play s]` |
| Update to a newer Roblox API          | `scripts/update-api-dump.sh`                                                     |

## Conventions
* No needless comments. When one is needed it is short, professional English and explains *why*.
  Public items get a one-line doc if non-obvious.
* Errors shown to scripts mimic Roblox's wording (users search for those strings).
* **One responsibility per file.** There is no line limit, but a file that starts doing several
  independent jobs is split: one file per service, class and panel. No `utils`/`helpers` dumping grounds.
* Layout, colours, icons and menus are data (`data/**`); Rust only interprets them.
* Single-threaded Luau (`Rc<RefCell>`), like Roblox's script thread. Don't add `Arc<Mutex>` there.

## Local workflow verification

- Use `StudioApp::launch` for native Home; `StudioApp::new` deliberately supplies a fixture for snapshots. Folder format: `docs/PROJECT.md`.
- The Studio asset browser and Content picker share `panels/assets/files.rs`. Embedded inventory is generated by `sentez-render/build.rs`; update `docs/ASSETS.md` and provenance for new files.
- Use `sentez_types::names` for API keys in Rust. `python3 scripts/audit-data.py --check` inventories other candidates as well. Generated names come from the pinned API, not from the GPL reference.
- Run `SENTEZ_REQUIRE_GPU=1 cargo test -p sentez-render --features gpu --test gpu_render -- --test-threads=1` and the manual profile in `docs/PERF.md`. Never include generated benchmark or roundtrip image churn in unrelated commits.

## Regression review
- Starter sources live in `data/gameplay`, registered in `sentez-dom/src/starters.rs`. Never auto-run user bootstrap sources in Edit. Check template persistence and live fallback with `cargo test -p sentez-runtime --test character`.
- Use `scripts/shots.sh` for Home, Asset Manager, Model and Play. The `--home` flag exercises launch rather than the test editor session. `--assets` isolates the panel; also run `render_populated_browser` in debug to detect invalid egui nesting.
- Geometry exports consume the renderer's unit meshes. Verify topology and undoable modeling in `actions/geometry.rs` and `actions/model.rs`.

## Viewport regression checklist
- Tune `data/config/camera.toml` for navigation and `data/theme/viewport.toml` for selection. Raw device travel is not a velocity. Keep Play and Edit capture cleanup together, including focus loss and hidden tabs.
- Configure graph history in `data/config/frame_graph.toml`, pacing in `render_quality.toml`. Test both render backends with GlobalShadows on and off. Static panels must not trigger camera draft scale.
- For native X11 measurements build `CARGO_PROFILE_DEV_DEBUG=0 cargo build -p sentez-studio`, then `xvfb-run -a /usr/bin/python3 scripts/window-profile.py` (XTest, Python Xlib, Vulkan). Compare frame and isolated input distributions separately, never as hardware numbers. See `docs/PERF.md`.
- Use `SENTEZ_REQUIRE_GPU=1 SENTEZ_SHOTS_DIR=$PWD/shots cargo test -p sentez-render --features gpu --test gpu_render selection_pair -- --nocapture`. Compare identical views and count pixels, not file bytes. Also check Studio overlay lines separately.
