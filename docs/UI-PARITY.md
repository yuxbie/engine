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
| Properties | partial | Studio category order + collapsible categories (`properties.toml`), draggable name/value splitter, typed editors (checkbox with mixed state, scrub-able numbers, text, enum drop-down, Color3 swatch + picker, Vector2/3, UDim/UDim2, CFrame as expandable component rows), multi-selection (shared properties, blank when values differ), clear-filter button; no Instance-reference picker (shows the id), no slider rows, no per-row reset |
| Output | partial | message filter, text filter, clear; no context filter |
| Icons | done | Tabler (MIT), 218 class icons from `class_icons.toml` |
| Fonts | different | Inter (OFL) instead of the reference's proprietary Builder Sans |
| Viewport content | partial | CPU depth renderer with shadows and sky (M1 reference backend); wgpu/PBR still open |
| Gizmos | partial | Move / Scale / Rotate / Transform tools with both-ended handles, axis colours, hover colour, ring rotate, pivot dot, white guide + distance readout while moving, Local / World / Selection pivot, move / rotate / scale snap (`gizmo.toml`, `gizmo/`); unit-tested math. **Not verified against the original side by side** (no GPU/window in the sandbox; only headless PNGs). Missing: soft snap to neighbouring parts, free part drag, collision-aware drag, Studio's exact handle meshes |
| Widgets | partial | shared `ui/widgets`: cell (click-to-edit + scrub), checkbox, drop-down, swatch picker, section header, column splitter, icon button. Explorer, Output, menus and dock tabs still use their own drawing code |
| Docking | not done | still `egui_dock` defaults: tabs can be dragged and split, close buttons work; no floating windows, no saved layout, no View-menu re-open check, no custom drop overlays |
| Not built | open | Command Bar, Insert Object popup, Customize Shortcuts, undockable/floating panels, Studio Settings |
