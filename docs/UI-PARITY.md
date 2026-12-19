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
| Viewport content | done | wgpu renderer (docs/RENDERER.md): PBR materials, shadows, sky, MSAA, transparency, Neon/Glass |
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
| Save / restore the layout, persistent | done: auto-saved on change to `<config dir>/sentez-engine/layout.json` (`SENTEZ_STUDIO_CONFIG_DIR` overrides), Window > Save Layout / Restore Saved Layout / Reset Layout; corrupt or viewport-less files are rejected (unit-tested) |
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
| Save as... writes a `.snmodel` file of the selection (`sentez_project::place::selection_to_json`) | done (round-trip unit-tested) |
| Search box with clear button, ancestors of matches kept | done (unit-tested) |
| Row icons, open/close arrows, selection and hover colours, name-sorted siblings, services in Studio order | done (data in `explorer.toml` / theme) |
| Keyboard: Up/Down/Left/Right/Home/End, Shift extend, F2 | done (navigation unit-tested) |
| Undo/redo for insert, paste, cut, group, ungroup, reparent, rename | done (unit-tested through `EditorSession::undo`) |

## Phase 3 checklist: Script editor (`script_editor/`)

| Item | Status |
|---|---|
| Luau syntax highlighting from `data/theme/luau_syntax.toml` (keywords, builtins, strings, numbers, comments, call names, members) | done (lexer unit-tested) |
| Line numbers, current-line highlight | done |
| Multiple tabs | done: each open script is a dock tab; Explorer double-click opens it; Output error lines open it |
| Find / replace (Ctrl+F / Ctrl+H, case toggle, next / previous, replace, replace all, match highlights) | done (search logic unit-tested; bar UI drawn in the headless smoke test only) |
| Code folding (gutter arrows, Ctrl+Shift+[ / ]) for blocks, tables, long comments | done (fold ranges unit-tested) |
| Bracket matching, auto-close and over-type for `()[]{}` and quotes | done (buffer unit-tested; highlight painted, not inspected visually) |
| Auto-indent after `then/do/else/repeat/function(...)/{`, Enter between pairs, Tab / Shift+Tab, smart backspace | done (unit-tested) |
| Toggle comment (Ctrl+/) | done (unit-tested) |
| Multiple cursors / selections (Alt+click, Ctrl+D next occurrence, edits apply to all) | done (unit-tested); Alt+Up/Down moves a line |
| Scrollbar markers (errors, warnings, find matches, cursors) | done in code, not visually verified |
| Autocomplete from the API dump: classes' properties / methods / events, enums and enum items, services in `GetService("...")`, creatable classes in `Instance.new("...")`, locals and local functions in scope, keywords, globals, libraries | done (unit-tested per context) |
| Signature help (API methods, local functions, library functions, active parameter) | done (unit-tested) |
| Hover documentation / type info (members, locals, globals, classes) | done (unit-tested). The API dump carries types and parameters but no prose docs, so hover shows signatures and types only |
| Own lightweight analyser (scopes, locals, receiver type inference through `local x = ...` chains) | done; it is not a full Luau type checker |
| Diagnostics: Luau parse errors (real Luau front end, `sentez_luau::check_syntax`) as red squiggles + gutter dot; Luau-style warnings "Unknown global 'x'" and "Variable 'x' is never used; prefix with '_' to silence" | done (unit-tested) |
| Clickable Output error lines (`Path.Script:12: ...`) open the script at that line | done (parser + open unit-tested; the click itself not driven) |
| Edits reach the instance immediately and are undoable (Ctrl+Z / Ctrl+Y inside the editor use the session history) | done (unit-tested: typing -> Source -> undo; typing runs within 600 ms merge into one undo step) |
| Real-window typing feel, IME, mouse selection feel | done in code, **not verified in a real window** |

## Phase 5 (wgpu renderer)

Done. Checklist, GPU verification and reference notes: `docs/RENDERER.md`.

## Phase 4 (remaining UI) - status

Not started in this round. Still open, unchanged from the table above: shared widgets for menu bar / ribbon / tabs / status bar / Output / dock tabs / context menus, Output context filter, Properties reference picker / slider rows / per-row reset / BrickColor, Font, NumberRange, Rect, Ray editors, gizmo soft-snap / free drag / collision-aware drag, Command Bar, Customize Shortcuts, Studio Settings, and the side-by-side screenshot scan. Rows marked partial / not built above are therefore still partial / not built.

## Session update (Phase 1 status)

Phase 1 was **not started** in this session; every row marked partial / open above is still partial / open
(shared widgets for menus, ribbon and tabs; Output context filter; Properties reference picker, sliders,
per-row reset and the extra editors; gizmo soft snap and free drag; Command Bar; Customize Shortcuts;
Studio Settings; side-by-side screenshot scan). The reference's own UI notes (`docs/UI-PARITY.md`,
`docs/STUDIO-PANELS.md`) were read for this: it additionally has a start page, a template picker, panel
pop-out buttons and a status bar kept on purpose; the open items are tracked in `docs/GAPS.md` section D.
Done this session on the viewport side: the Camera instance follows the editor camera (and the reverse),
and Play draws through the Camera instance.

### 4.3 interaction notes
Reference v0.10.4 part_drag: Move/Scale face stops, orientation-preserving placement, Shift bypass and last-plane extension. Sentez uses a six-pixel approach band and swept oriented boxes against visible collidable neighbours; not triangle-level contact. One drag merges into one undo record.

### 4.4 reference observations
v0.10.4 places a resizable 36 px command strip immediately above status with saved commands; Keyboard and Mouse searches, rebinds and clears actions. Settings groups searchable properties with reset. Template cards open a new place; Sentez uses only embedded templates, not the online catalogue.
