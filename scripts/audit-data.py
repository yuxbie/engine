"""Inventory exact reflected literals and review-only UI/gameplay candidates."""
from collections import Counter
import json
from pathlib import Path
import re
import sys

classes = json.loads(Path('data/api/api-dump.json').read_text(encoding='utf8'))['Classes']
keys = {c['Name'] for c in classes} | {m['Name'] for c in classes for m in c['Members'] if m['MemberType'] == 'Property'}
tokens = re.compile(r'\#\[serde\([^\]]*\)\]|//[^\n]*|/\*.*?\*/|r(\#*)".*?"\1|"((?:\\.|[^"\\])*)"', re.S)
counts = Counter()
for p in sorted(Path('crates').glob('*/src/**/*.rs')):
    if 'tests' in p.stem or 'tests' in p.parts:
        continue
    text = p.read_text(encoding='utf8')
    production, _, _ = text.partition('#[cfg(test)]')
    def visit(m):
        k = m[2]
        if k in keys and re.fullmatch('[A-Z][A-Za-z0-9_]*', k) and k != 'Self':
            counts['API literals'] += 1
            if '--list' in sys.argv:
                print(p, k)
            if '--rewrite' in sys.argv:
                return ('crate' if p.parts[1] == 'sentez-types' else 'sentez_types')+'::names::'+k
        return m[0]
    new = tokens.sub(visit, production)
    if new != production:
        p.write_text(new + text[len(production):], encoding='utf8')
    for kind, pattern in [('colors',r'Color32::from_rgb'),('shortcuts',r'Key::[A-Z]'),('texture paths',r'\.(?:png|r8|hdr)"'),('dimensions',r'(?:vec2|Vec2::new)\(\d')]:
        counts[kind] += len(re.findall(pattern,production))
for p in [*Path('crates').rglob('*.luau'),*Path('data').rglob('*.luau')]:
    text = p.read_text(encoding='utf8')
    counts['Luau API references'] += sum(s in keys for s in re.findall(r'''["'](\w+)["']''',text))
    counts['Luau keys'] += len(re.findall(r'KeyCode\.|\bK\.',text))
print(dict(counts))
if '--check' in sys.argv and counts['API literals']:
    sys.exit('Use API-derived names for reflected literals')
