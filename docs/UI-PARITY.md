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
| Docking | done (see checklist) | egui_dock tabs/splits/floating windows, custom drop overlays, per-user saved layout (`dock/`) |
| Not built | open | Command Bar, Insert Object popup, Customize Shortcuts, undockable/floating panels, Studio Settings |

## Phase 1 checklist: Docking

| Item | Status |
|---|---|
| Drag a panel by its title to move it | done (egui_dock tab drag) |
| Merge panels as tabs | done (drop on the centre of another panel) |
| Dock to an edge / centre, with drop-target overlays on hover | done (`OverlayType::Widgets`, colours from `studio_dark.toml`) |
| Convert a panel to a floating window | done: drag a tab out of the dock, or tab context menu "Float" (unit-tested: `floating_a_panel_moves_it_to_a_window...`) |
| Float window back into the dock | done: "Dock" in the tab context menu (unit-tested) |
| Resize panels and floating windows | done (separators, window edges) |
| Close panel + reopen from the Window menu | done (unit-tested, including closing a floating panel) |
| Save / restore the layout, persistent | done: auto-saved on change to `<config dir>/sentez-engine/layout.json` (`SN_STUDIO_CONFIG_DIR` overrides), Window > Save Layout / Restore Saved Layout / Reset Layout; corrupt or viewport-less files are rejected (unit-tested) |
| Real-window drag feel, overlay hit-testing | done in code, **not verified in a real window** (headless sandbox) |

## Phase 2 checklist: Explorer (`panels/explorer/`)

| Item | Status |
|---|---|
| Hover "+" (Insert Object) on every row, right of the name | done (headless screenshot of the plain panel checked; hover state not captured) |
| Class popup with search box, live filtering, categories, class icons | done (`insert_popup.rs`, filter unit-tested) |
| Only classes that may go under that parent; list from api-dump + `insertables.toml` rules, no class names in Rust | done (`parenting.rs`, rules in `data/config/insertables.toml`, unit-tested) |
| Drag-and-drop reparenting (into / next to a row), auto-expand on hover, auto-scroll, cycle/service/rule checks | done in code, drop validity unit-tested; **pointer feel not verified in a real window** |
| Multi-select: Ctrl toggle, Shift range, Ctrl+Shift extend | done (unit-tested) |
| Rename: F2 and double-click (double-click opens scripts) | done (session rename unit-tested; text editing UI not driven headlessly) |
| Context menu: Cut / Copy / Paste Into / Duplicate / Delete / Group / Group as Folder / Ungroup / Insert Object / Rename / Save as... | done; Edit-menu Cut/Copy/Paste/Paste Into/Group/Ungroup are now enabled with their shortcuts |
| Save as... writes a `.snmodel` file of the selection (`sn_project::place::selection_to_json`) | done (round-trip unit-tested) |
| Search box with clear button, ancestors of matches kept | done (unit-tested) |
| Row icons, open/close arrows, selection and hover colours, name-sorted siblings, services in Studio order | done (data in `explorer.toml` / theme) |
| Keyboard: Up/Down/Left/Right/Home/End, Shift extend, F2 | done (navigation unit-tested) |
| Undo/redo for insert, paste, cut, group, ungroup, reparent, rename | done (unit-tested through `EditorSession::undo`) |
