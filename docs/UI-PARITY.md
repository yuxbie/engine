# Editor UI parity

Reference: github.com/rustudio-org/rustudio (`src/studio_ui.rs`, `studio_ribbon.rs`, `panels.rs`, `theme.rs`,
`class_icons.rs`). Roblox-bound parts (account, Toolbox, cloud, Team Create, publishing) are not ported.
Check with `scripts/shots.sh` and compare `shots/*.png` against the reference screenshot.

| Area | Status | Notes |
|---|---|---|
| Palette | done | values copied into `data/theme/studio_dark.toml` |
| Menu bar | done | same menus, order, shortcuts, 233 px minimum width, check column, greyed unbuilt items (`menus.toml`) |
| Top row | done | run-type drop-down, Play / Pause / Stop, six centred ribbon tabs |
| Ribbon | done | Home / Model / Avatar / UI / Script / Plugins, 24 px icons over 11.5 px labels, dividers, active highlight |
| Dock | done | Explorer above Properties on the right, Output under the viewport, centred title bars, close buttons |
| Explorer | partial | search, tree, class icons, selection, collapse; no drag and drop, no context menu, no "+" insert |
| Properties | partial | categories, filter, label/value columns; editors are egui widgets, vector fields are cramped |
| Output | partial | message filter, text filter, clear; no context filter |
| Icons | done | Tabler (MIT), 218 class icons from `class_icons.toml` |
| Fonts | different | Inter (OFL) instead of the reference's proprietary Builder Sans |
| Viewport content | partial | CPU depth renderer with shadows and sky (M1 reference backend); wgpu/PBR still open |
| Not built | open | Command Bar, Insert Object popup, Customize Shortcuts, undockable/floating panels, Studio Settings |
