# AGENTS.md — how to work on Sentez Engine

Read this first. It is short on purpose. Architecture: `docs/ARCHITECTURE.md`. Plan: `docs/PLAN.md`.

## Golden rules
1. **No hard-coded Roblox knowledge in Rust.** Classes, properties, enums, defaults come from
   `data/api/*.json` through `sn-reflection`. Colours, menus, icons, templates, script containers,
   insertable objects live in `data/**` (TOML). If you type a class name in Rust, ask whether it
   belongs in a data file.
2. **Reflection says what exists, the registry says what is implemented.** A reflected function with
   no implementation must *fail loudly* (`X.Y is not implemented in Sentez Engine yet`). Never stub silently.
3. **Layering is one-way**: `sn-types → sn-reflection → sn-dom → sn-physics → sn-luau / sn-render → sn-runtime →
   sn-studio / sn-player / sn-cli`. A lower crate never imports a higher one. `sn-dom` knows nothing
   about Luau, rendering or egui.
4. **Nothing talks to Roblox.** No Roblox URLs at runtime, no Roblox assets in the repo.
5. **Every change ships with a test.** Prefer a Luau script test in `crates/sn-luau/tests/`.

## Verify
```sh
scripts/check.sh                                   # fmt + check + all tests
cargo run -p sn-cli -- run examples/hello-world/game.snplace 2   # headless end-to-end
cargo run -p sn-cli -- parity Instance             # per-class API coverage
scripts/shots.sh                                   # headless editor screenshots -> shots/*.png (look at them)
SN_SHOTS_DIR=shots cargo test -p sn-render --features gpu --test gpu_render   # GPU scenes (needs an adapter; lavapipe works)
```

## Recipes
| I want to…                           | Edit                                                                             |
|--------------------------------------|----------------------------------------------------------------------------------|
| Implement a method (`Part:GetMass`)   | `crates/sn-luau/src/api/<class>.rs`: write `fn(&Lua,&InstanceRef,MultiValue)`, add to `register` |
| …that must yield (`WaitForChild`)     | `crates/sn-luau/src/luau/prelude.luau`, under `methods.<Class>.<Name>`           |
| Add a global (`TweenInfo.new`)        | `crates/sn-luau/src/globals.rs` or a new `datatypes/*.rs` for userdata types     |
| Add a datatype (`Rect`, `Ray`)        | `sn-types` struct + `Variant` arm → `sn-luau/src/datatypes/` + `convert.rs`      |
| Computed property (`Position`↔CFrame) | `crates/sn-dom/src/virtual_props.rs`                                             |
| Fire a script event from Rust         | `sn_luau::signals::fire(lua, shared, owner_id, "EventName", args)`               |
| Change the menu bar                   | `data/config/menus.toml` (+ a handler arm in `sn-studio/src/actions/dispatch.rs`) |
| Change the top row / ribbon buttons   | `data/config/ribbon.toml`; icon tints in `data/theme/icon_colors.toml`           |
| Change the default dock layout        | `data/config/layout.toml`                                                         |
| Change an Explorer class icon         | `data/theme/class_icons.toml` (Tabler glyph name + colour)                        |
| Add an editor panel                   | file in `sn-studio/src/panels/`, field + arm in `panels/mod.rs`, `[[panel]]` in `layout.toml` |
| Add a property editor type            | `sn-studio/src/panels/properties/editors.rs` (+ `components.rs` for compound values) |
| Change Properties order / categories  | `data/config/properties.toml`                                                    |
| Change gizmo look, sizes, snap defaults | `data/config/gizmo.toml`; logic in `sn-studio/src/gizmo/`                       |
| Change which classes the Insert Object popup offers where | `data/config/insertables.toml` (`restrict` / `only` / `category_rule`); logic in `sn-studio/src/parenting.rs` |
| Change Explorer order / drag timings | `data/config/explorer.toml` |
| Script editor completion data the API dump lacks (libraries, globals, signatures) | `data/config/script_types.toml`; editor colours in `data/theme/luau_syntax.toml` |
| Change a material's look / behaviour | `data/materials/materials.toml`; textures: `data/materials/sources.toml` + `scripts/fetch-materials.sh` |
| Change render quality levels / atmosphere | `data/config/render_quality.toml`; shaders in `sn-render/src/gpu/shaders/` |
| Tune physics, material density/friction, joint class mapping | `data/config/physics.toml`; engine in `crates/sn-physics/` (world, joints, queries, groups) |
| Add a physics-facing Luau member | `sn-luau/src/api/physics_world.rs` (WorldRoot / PhysicsService) or `physics_part.rs` (BasePart) |
| Fix a default the API dump omits | `data/api/default-overrides.json` |
| Add a shared control                  | `sn-studio/src/ui/widgets/` (never hand-draw controls in a panel)                |
| Add a shortcut without a menu entry   | `data/config/shortcuts.toml`                                                     |
| Add a new-place template              | `data/templates/x.toml` + list it in `sn-project/src/templates.rs`               |
| Change theme / viewport look          | `data/theme/*.toml` (palette and every UI metric live in `studio_dark.toml`)     |
| See what the editor looks like        | `sn-studio [place] --screenshot out.png [--tool move|scale|rotate|transform] [--pivot local|world|selection] [--tab Model] [--click x,y] [--select Name] [--expand A,B] [--play s]` |
| Update to a newer Roblox API          | `scripts/update-api-dump.sh`                                                     |

## Conventions
* No needless comments. When one is needed it is short, professional English and explains *why*.
  Public items get a one-line doc if non-obvious.
* Errors shown to scripts mimic Roblox's wording (users search for those strings).
* **One responsibility per file.** There is no line limit, but a file that starts doing several
  independent jobs is split: one file per service, class and panel. No `utils`/`helpers` dumping grounds.
* Layout, colours, icons and menus are data (`data/**`); Rust only interprets them.
* Single-threaded Luau (`Rc<RefCell>`), like Roblox's script thread. Don't add `Arc<Mutex>` there.
