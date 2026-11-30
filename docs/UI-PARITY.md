# UI parity with the reference editor

Reference: `rustudio-org/rustudio` (egui + egui_dock, checked out outside the repo as `ref/rustudio`). Layout,
wording, order and shortcuts of the menus, the ribbon tabs and buttons, the default dock arrangement, the colour
palette and the Explorer/Properties row metrics were taken from its source and moved into `data/ui/`.
`scripts/import-rustudio-ui.py` regenerates the menu and Explorer-icon data from a rustudio checkout.

| Area | Status |
|---|---|
| Menu bar (File, Edit, View, Plugins, Test, Window, Help), items, order, shortcuts, check column | matched; Roblox-bound entries dropped; unimplemented entries greyed (`planned`) |
| Run controls (run type, Play, Pause, Stop), centred ribbon tabs | matched in layout; Pause is greyed |
| Ribbon: Home, Model, Avatar, UI, Script, Plugins, with groups and dividers | matched; most buttons are `planned` (greyed) |
| Dock: viewport centre, Explorer over Properties on the right, Output below | matched (24 % / 54 % / 24 %) |
| Explorer rows (20 px, caret, class glyph, selection colours), filter box | matched; drag-and-drop reparenting, rename and the quick-insert "+" are not built |
| Properties (category bands, two columns at 48 %) | matched in structure; editors are egui widgets, not Studio's custom cells |
| Icons | Tabler Icons (MIT), same set as the reference |
| Fonts | egui default font. The reference reads Roblox's Builder Sans from a Studio install, which this project must not do |
| Account, Publish, Toolbox, Collaborate | intentionally absent (Roblox services) |
| Pixel-for-pixel identity | **not verified**: no Studio capture is available here, only the reference's source |
