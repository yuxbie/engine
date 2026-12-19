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
| Explorer | done | search, selection, drag/drop, context menu and insertion (Phase 2) |
| Properties | done | multi-selection, components and Phase 4.2 editors |
| Output | done | severity, text and context filters; clickable errors |
| Icons | done | Tabler (MIT), 218 class icons from `class_icons.toml` |
| Fonts | different | Inter (OFL) instead of the reference's proprietary Builder Sans |
| Viewport content | done | wgpu renderer (docs/RENDERER.md): PBR materials, shadows, sky, MSAA, transparency, Neon/Glass |
| Gizmos | partial | Move, Scale, Rotate, Transform and 4.3 placement tools. Exact handle geometry and live comparison remain open |
| Widgets | done | shared controls and editor chrome (4.1) |
| Docking | done (see checklist) | egui_dock tabs/splits/floating windows, custom drop overlays, per-user saved layout (`dock/`) |
| Not built | open | exact reference handle meshes and full side-by-side verification |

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

## Phase 4 — implementation and verification

- [x] 4.1 Done: menu bar, ribbon, tabs, status bar, Output, dock tabs and context menus share `ui/widgets`.
- [x] 4.2 Done: reference picker, sliders, per-row reset, BrickColor, Font, NumberRange, NumberSequence, ColorSequence, Rect, Ray, Faces and Axes editors. Output combines context, severity and text filters.
- [x] 4.3 Done: neighbour face attraction on Move/Scale; oriented-box sweeps for visible collidable targets. Unit tests cover through-motion, sliding and snap distance.
- [x] 4.3 Implemented, live feel unverified: free dragging, group support on hit faces, last-plane extension and Shift bypass. Grab-offset math tested; exact handle meshes remain different.
- [x] 4.4 Done: resizable Command Bar with multiline Luau, session history and session bookmarks. Edit commands record undo; Play uses the live VM. Undo tested.
- [x] 4.4 Done: Keyboard and Mouse searches action IDs and keys; clear, reset, conflict detection and JSON persistence. Duplicate/unbind tested.
- [x] 4.4 Done: Studio Settings searches Studio, Selection, Diagnostics and Rendering controls; apply, cancel and reset. Preference round trip tested. Not the full reference settings catalogue.
- [x] 4.4 Done: New from template searches four local places, asks before discarding dirty changes and creates a fresh session. All four creation paths tested.
- [ ] Live interaction and pixel verification: compare menus, ribbon states and Explorer popups at the reference's 1280 × 891 window size. Headless GPU sky tests are not a desktop comparison.

### 4.3 interaction notes
Reference v0.10.4 part_drag: Move/Scale face stops, orientation-preserving placement, Shift bypass and last-plane extension. Sentez uses a six-pixel approach band and swept oriented boxes against visible collidable neighbours; not triangle-level contact. One drag merges into one undo record.

### 4.4 reference observations
v0.10.4 places a resizable 36 px command strip immediately above status with saved commands; Keyboard and Mouse searches, rebinds and clears actions. Settings groups searchable properties with reset. Template cards open a new place; Sentez uses only embedded templates, not the online catalogue.

## A — Document strip (v0.10.4, panels and engine theme)

Viewport stays on the main surface. Scripts join its leaf; explicit pop-out is supported. The strip is 24 px high with 2 px spacing, transparent inactive tabs, active RGB 51/52/58 and hover 44/45/51. Reference capture blocked at alsa-sys (missing pkg-config and ALSA); these are source observations, not pixel validation.

Sentez: Explorer Open Script and double-click request the document even if already open. The dock handles drag ordering, middle close and explicit Float. Use + for the document list, Ctrl+Tab to cycle and Ctrl+W to close a script. A named place restores the last saved layout by path and full instance name (ambiguous duplicate names resolve to the first match). Headless keyboard and layout tests cover switching, deletion, focus, caret and scroll. Native drag feel is not measured.

## G — Frames (reference lib, panels and engine theme)

Native main frame, minimum 900×560. Detached OS windows have a 160×100 minimum. 1 px divider outline, no popup shadow, zero style animation. Tab upper corners 4 px, lower square. Desktop splitters 2 px, divider/accent/selection; target tint 40% accent. Sentez Float uses an egui surface, not the separate native window of reference Pop Out.

## B — Source and screenshot audit, 1280 × 891

| Surface | Reference evidence (v0.10.4) | Sentez observation before adjustments |
|---|---|---|
| Menu and context | UI-PARITY: 233 px minimum, aligned shortcut column | main menu shared metrics; Explorer uses 190 |
| Ribbon / toolbar | studio_ribbon: centred six tabs with trailing plus; 24 px glyphs, 11.5 pt labels | plus missing, glyph and label sizes match |
| Explorer / Properties | reference UI-PARITY: right dock 298 px; 48% split, 21 px rows + rule, 25 px categories and indent | ~306 px right dock; row height 21 |
| Theme, scroll, transition | engine theme: solid scrollbar, 6×4 spacing, 6×2 padding, zero animation | same; Inter replaces non-redistributable Builder Sans; Tabler instead of proprietary art |
| Workspace children and property slider | ExplorerOrder precedes names; 65 px numeric box | Added data ranks for Camera, Terrain and SpawnLocation; reserved numeric space to prevent right clipping. Other classes retain name ordering until full metadata is available. |
| Document screenshot | Viewport leaf owns the document strip | The first capture exposed duplicate document menus on side panels and an uninitialized part count. The list now belongs only to the viewport leaf; scene metrics are hidden while editing scripts. |
| Output | output_panel: severity + context + filter, 13 px mono, 15 px rows | Adjusted 12 px output to 13/15. Full stack formatting is an engine gap, not changed here. |
| Command Bar | resizable strip above status, 36 px | Height now theme-driven. Saved commands still session-only. |
| Status | app status_bar: accent tool, selected count, parts, camera, snap | Added these readings; Sentez keeps pivot. View-only readings suppressed when the document is a script. |
| Insert Object and Explorer | hover plus, class search, grouped recommendations | Search, categories and row plus present; full recommendation metadata unavailable in the embedded API dump. Context menu width aligned; cloud actions excluded. |
| New Template, Settings, Shortcuts | local place cards, searchable groups and keyboard actions | Centring, screen constraints, Esc/cancel and title close. Four local templates, no online catalogue. Settings and bindings expose only implemented actions. |
| Tooltip / enabled and disabled states | studio_ribbon: tint and label dimming, hover fill, stronger active background | Shared palette, 54 px dropdown minimum with icon shifted 8 px; tooltip timing and disabled rendering not compared live. |
| Window title | native decoration, active place | Sentez name with current place and dirty marker. Native minimise, handles, z-order and focus remain window-manager dependent. |

### Result and evidence

A: central activation verified in the app frame and [script capture](../shots/ours-script.png). The integration test checks shared surface and leaf. The 24 px document bar uses egui_dock's own item spacing and glyphs rather than a pixel-identical reference strip. The + menu lists documents. Layout document restoration needs the same named place; unsaved place contents are not serialized. Real pointer gestures and GPU timings unverified.

G: bounded Float and redock, collapse control, main frame limits, popup constraints, modal shortcut suppression, title close/Esc, divider stroke and overlay tint implemented. Bounds tested. Independent native Pop Out is not provided by the current single-viewport host; its Float surfaces cannot be dragged outside the main window. Native frame parity is partial.

B: [Baseplate](../shots/ours-baseplate.png), [File](../shots/ours-menu.png), [Properties](../shots/ours-properties.png). Right column ~298 px at 1280 width. Name fraction 0.42 → 0.48; categories 23 → 25; row 21 plus divider. Ctrl+Shift+P focuses the visible property filter. Ribbon plus is disabled, as in the pinned UI survey. No copied reference assets.

These findings supersede broad earlier “done” labels. A matching reference PNG was not produced: `cargo run --locked --bin rustudio -- --window 1280x891 --ui-shots ...` stopped during alsa-sys because `pkg-config` was absent. No side-by-side pixel verdict. Reproduce the script capture with `cargo run -p sentez-studio -- examples/hello-world/game.snplace --open-script ServerScriptService.Main --size 1280x891 --screenshot shots/ours-script.png`.

## Home
Rustudio v0.10.4 start_page.rs separates template cards, previews and history. Local navigation replaces its online experiences. Sentez uses original illustrative thumbnails from data/templates; Flat Terrain is a template icon, not evidence of terrain voxels. Use --home --size WxH --screenshot path for the native egui layout.

## Modeling commands
Compared with rustudio studio_ui.rs and studio_ribbon.rs: Edit owns selection, flag tools and formatting; View controls zoom/fullscreen and grid (2/4/16 studs). Model includes Weld, Rope Constraint, Attachment, align-to-first by axis, material and color. Group/ungroup and flag selection already had handlers. Escape exits a flag tool. OBJ and self-contained glTF export transformed triangles (selection or whole scene), not scripts, textures or rigs. File import uses the validated project asset path. We omit account-dependent package, cloud and online publishing entries because Sentez is offline.

### Camera and capture
Studio reads accumulated device motion through eframe/egui, not a per-frame drag velocity. RMB looks, Shift+RMB or MMB pans, WASD/QE flies, F fits visible descendants. Tune `data/config/camera.toml`.
Windows typically supports confinement rather than Locked; X11 also uses confinement and warps back when absolute motion leaks through. This fallback can only correct position on frame boundaries. macOS normally supports relative lock. Wayland requires compositor relative-pointer and pointer-constraints support; global warps/restoring absolute coordinates are not guaranteed. eframe does not report OS grab errors. Focus loss (including Alt-Tab), button release and switching away from the viewport cancel capture. Play uses the same controller for LockCenter and LockCurrentPosition.

Xvfb/XTest: `scripts/window-profile.py` observed (610,500) before, at all 24 settled samples while held, and after release. This does not prove sub-frame immobility or native hardware behavior.

### Selection
`data/theme/viewport.toml` sets the 2.5-point outline (25,153,255), rear-edge, hover and group alpha and subtle premultiplied fill. Boxes are drawn in screen space under gizmos. A selected model shares one world bound; selected parts retain oriented bounds. Only extracted visible parts participate. `gpu-selection-off.png` and `gpu-selection-on.png` isolate the GPU fill, not the egui lines: 1,943 changed pixels at 480×300 on Mesa lavapipe (LLVM 15.0.6). Reproduce with `SENTEZ_REQUIRE_GPU=1 SENTEZ_SHOTS_DIR=$PWD/shots cargo test -p sentez-render --features gpu --test gpu_render selection_pair -- --nocapture`.

### Frame diagnostics
F9 toggles the rolling update-time line in the viewport. It does not force idle rendering. `data/config/frame_graph.toml` controls history, scale, threshold and appearance. Graph text and detailed Stats use wrapped layout. The native X11 sample confirms the toggle, not macOS/Windows input feel. See PERF.md for the external pixel timing method.
