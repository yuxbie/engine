"""Regenerates data/ui/menus.toml and data/theme/class_icons.toml from a rustudio checkout.

Usage: python3 scripts/import-rustudio-ui.py ../ref/rustudio
Only layout, wording and glyph names are taken; Roblox-bound entries are dropped.
"""
import re, sys, pathlib

ref = pathlib.Path(sys.argv[1])
root = pathlib.Path(__file__).resolve().parent.parent

DROP = {
    "open_roblox", "save_roblox", "save_roblox_as", "publish", "publish_as", "manage_audience",
    "import_model", "toolbox", "file_sync", "live_collaborators", "invite_collaborators", "team_test",
    "experience_settings", "avatar_settings", "developer_forum", "studio_tour", "activity_history",
    "asset_manager", "export_project", "project_settings", "restart", "open_folder",
}
DROP_SUBMENUS = {"Collaboration", "Avatar", "Recent"}
ENABLED = {
    "new", "open", "save", "save_as", "close_place", "exit", "about", "undo", "redo", "duplicate", "delete",
    "zoom_in", "zoom_out", "panel_properties", "panel_explorer", "panel_output",
    "reset_layout", "test", "test_here", "run", "stop", "export_game",
}


GLYPH_FIXES = {"rs-model": "triangle-square-circle", "rs-virtual-controller": "device-gamepad"}


def clean(text):
    return text.replace("rustudio", "Sentez Engine").replace("Roblox", "").replace("  ", " ").strip()


def parse(src):
    tok = re.compile(r'I\("([^"]*)",\s*"([^"]*)",\s*"([^"]*)"\)|Sub\("([^"]*)",\s*&\[|\bS\b,|\]\)')
    stack = [[]]
    names = []
    for m in tok.finditer(src):
        t = m.group(0)
        if t.startswith("I("):
            stack[-1].append({"label": m.group(1), "shortcut": m.group(2), "action": m.group(3)})
        elif t.startswith("Sub("):
            names.append(m.group(4))
            stack.append([])
        elif t == "])":
            items = stack.pop()
            stack[-1].append({"label": names.pop(), "items": items})
        else:
            stack[-1].append({"separator": True})
    return stack[0]


def filt(items):
    out = []
    for it in items:
        if it.get("separator"):
            out.append(it)
        elif "items" in it:
            if it["label"] in DROP_SUBMENUS:
                continue
            sub = filt(it["items"])
            if sub:
                out.append({"label": it["label"], "items": sub})
        elif it["action"] not in DROP:
            out.append(it)
    res = []
    for it in out:
        if it.get("separator") and (not res or res[-1].get("separator")):
            continue
        res.append(it)
    while res and res[-1].get("separator"):
        res.pop()
    return res


def q(s):
    return '"' + s.replace("\\", "\\\\").replace('"', '\\"') + '"'


def emit(items, ind):
    lines = []
    for it in items:
        if it.get("separator"):
            lines.append(f"{ind}{{ separator = true }},")
        elif "items" in it:
            inner = emit(it["items"], ind + "  ")
            lines.append(f"{ind}{{ label = {q(clean(it['label']))}, items = [\n" + "\n".join(inner) + f"\n{ind}] }},")
        else:
            planned = "" if it["action"] in ENABLED else ", planned = true"
            sc = f", shortcut = {q(it['shortcut'])}" if it["shortcut"] else ""
            lines.append(f"{ind}{{ label = {q(clean(it['label']))}, action = {q(it['action'])}{sc}{planned} }},")
    return lines


src = (ref / "src/studio_ui.rs").read_text()
out = ["# Menu bar, in Studio's order. `planned = true` renders greyed: listed but not implemented yet.", ""]
for name, const in [("File", "FILE"), ("Edit", "EDIT"), ("View", "VIEW"), ("Plugins", "PLUGINS"), ("Test", "TEST"), ("Window", "WINDOW"), ("Help", "HELP")]:
    body = re.search(r"pub const %s: &\[M\] = &\[(.*?)\n\];" % const, src, re.S).group(1)
    items = filt(parse(body))
    if name == "File":
        i = next(k for k, it in enumerate(items) if it.get("action") == "save_as")
        items.insert(i + 1, {"label": "Export as Standalone Game…", "shortcut": "", "action": "export_game"})
    out += ["[[menu]]", f'name = "{name}"', "items = ["] + emit(items, "  ") + ["]", ""]
(root / "data/ui/menus.toml").write_text("\n".join(out))

icons = (ref / "src/class_icons.rs").read_text()
consts = {m.group(1): tuple(map(int, m.groups()[1:])) for m in re.finditer(r"const (\w+): Color32 = Color32::from_rgb\((\d+), (\d+), (\d+)\)", icons)}
rows = []
for m in re.finditer(r'\("(\w+)",\s*"([\w-]+)",\s*(?:Color32::from_rgb\((\d+),\s*(\d+),\s*(\d+)\)|(\w+))\)', icons):
    cls, glyph = m.group(1), GLYPH_FIXES.get(m.group(2), m.group(2))
    col = (int(m.group(3)), int(m.group(4)), int(m.group(5))) if m.group(3) else consts.get(m.group(6))
    if col:
        rows.append((cls, glyph, col))
seen, lines = set(), ["# Explorer icons: first match walking up the class hierarchy wins. Glyph = Tabler icon name."]
for cls, glyph, col in rows:
    if cls in seen:
        continue
    seen.add(cls)
    lines += ["[[icon]]", f'class = "{cls}"', f'glyph = "{glyph}"', f"color = [{col[0]}, {col[1]}, {col[2]}]"]
lines += ["", "[fallback]", 'glyph = "box"', "color = [170, 175, 185]"]
(root / "data/theme/class_icons.toml").write_text("\n".join(lines) + "\n")
print("menus ok; icons:", len(seen))
