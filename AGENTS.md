# AGENTS.md — how to work on BrickForge

Read this first. It is short on purpose. Architecture: `docs/ARCHITECTURE.md`. Plan: `docs/PLAN.md`.

## Golden rules
1. **No hard-coded Roblox knowledge in Rust.** Classes, properties, enums, defaults come from
   `data/api/*.json` through `bf-reflection`. Colours, menus, icons, templates, script containers,
   insertable objects live in `data/**` (TOML). If you type a class name in Rust, ask whether it
   belongs in a data file.
2. **Reflection says what exists, the registry says what is implemented.** A reflected function with
   no implementation must *fail loudly* (`X.Y is not implemented in BrickForge yet`). Never stub silently.
3. **Layering is one-way**: `bf-types → bf-reflection → bf-dom → bf-luau / bf-render → bf-runtime →
   bf-studio / bf-player / bf-cli`. A lower crate never imports a higher one. `bf-dom` knows nothing
   about Luau, rendering or egui.
4. **Nothing talks to Roblox.** No Roblox URLs at runtime, no Roblox assets in the repo.
5. **Every change ships with a test.** Prefer a Luau script test in `crates/bf-luau/tests/`.

## Verify
```sh
scripts/check.sh                                   # fmt + check + all tests
cargo run -p bf-cli -- run examples/hello-world/game.bfplace 2   # headless end-to-end
cargo run -p bf-cli -- parity Instance             # per-class API coverage
```

## Recipes
| I want to…                           | Edit                                                                             |
|--------------------------------------|----------------------------------------------------------------------------------|
| Implement a method (`Part:GetMass`)   | `crates/bf-luau/src/api/<class>.rs`: write `fn(&Lua,&InstanceRef,MultiValue)`, add to `register` |
| …that must yield (`WaitForChild`)     | `crates/bf-luau/src/luau/prelude.luau`, under `methods.<Class>.<Name>`           |
| Add a global (`TweenInfo.new`)        | `crates/bf-luau/src/globals.rs` or a new `datatypes/*.rs` for userdata types     |
| Add a datatype (`Rect`, `Ray`)        | `bf-types` struct + `Variant` arm → `bf-luau/src/datatypes/` + `convert.rs`      |
| Computed property (`Position`↔CFrame) | `crates/bf-dom/src/virtual_props.rs`                                             |
| Fire a script event from Rust         | `bf_luau::signals::fire(lua, shared, owner_id, "EventName", args)`               |
| Change what the editor menus show     | `data/config/ribbon.toml` (+ `run_action` in `bf-studio/src/app.rs`)             |
| Add an editor panel                   | impl `Panel` in `bf-studio/src/panels/`, register in `panels/mod.rs`             |
| Add a property editor type            | `bf-studio/src/panels/properties.rs` (`editor`)                                  |
| Add a new-place template              | `data/templates/x.toml` + list it in `bf-project/src/templates.rs`               |
| Change theme / viewport look          | `data/theme/*.toml`                                                              |
| Update to a newer Roblox API          | `scripts/update-api-dump.sh`                                                     |

## Conventions
* Comments explain *why*, never *what*. Public items get a one-line doc if non-obvious.
* Errors shown to scripts mimic Roblox's wording (users search for those strings).
* Files stay under ~300 lines; split by service/class, not by "utils".
* Single-threaded Luau (`Rc<RefCell>`), like Roblox's script thread. Don't add `Arc<Mutex>` there.
