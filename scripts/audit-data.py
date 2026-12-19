"""Inventory exact reflected literals and review-only UI/gameplay candidates."""
from collections import Counter
import json
from pathlib import Path
import re
import sys
import subprocess

baseline = sys.argv[sys.argv.index('--baseline')+1] if '--baseline' in sys.argv else None
if baseline and ('--rewrite' in sys.argv or not re.fullmatch('[0-9a-f]{7,40}',baseline)):
    sys.exit('Provide a commit hash for a read-only comparison')

def read_source(path):
    if baseline:
        result=subprocess.run(['git','show',f'{baseline}:{path.as_posix()}'],stdout=subprocess.PIPE,stderr=subprocess.DEVNULL,check=False)
        return result.stdout.decode('utf8')
    return path.read_text(encoding='utf8')

classes = json.loads(Path('data/api/api-dump.json').read_text(encoding='utf8'))['Classes']
keys = {c['Name'] for c in classes} | {m['Name'] for c in classes for m in c['Members'] if m['MemberType'] == 'Property'}
tokens = re.compile(r'\#\[serde\([^\]]*\)\]|//[^\n]*|/\*.*?\*/|r(\#*)".*?"\1|"((?:\\.|[^"\\])*)"', re.S)
counts = Counter()
for p in sorted(Path('crates').glob('*/src/**/*.rs')):
    if 'tests' in p.stem or 'tests' in p.parts:
        continue
    text = read_source(p)
    # Exclude individual test items, not subsequent production items.
    production = re.sub(r'(?ms)^([ \t]*)#\[(?:cfg\(test\)|test)\]\s*(?:(?:pub )?use [^;]+;|(?:mod|fn) \w+[^\n]*\{.*?^\1\})','',text)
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
    if new != production and production != text:
        sys.exit(f"manual rewrite required for mixed test file: {p}")
    if new != production:
        p.write_text(new + text[len(production):], encoding='utf8')
    for kind, pattern in [('colors',r'Color32::from_rgb(?:a_\w+)?\(\s*\d'),('shortcuts',r'\bKey::[A-Z]'),('texture paths',r'"[^"\n]+\.(?:png|r8|hdr)"'),('dimensions',r'(?:vec2|Vec2::new)\(\s*-?\d')]:
        hits=re.findall(pattern,production)
        if hits and '--list' in sys.argv: print(p,kind,hits[:4])
        counts[kind] += len(hits)
for p in [*Path('crates').rglob('*.luau'),*Path('data').rglob('*.luau')]:
    text = read_source(p)
    counts['Luau API references'] += sum(s in keys for s in re.findall(r'''["'](\w+)["']''',text))
    counts['Luau keys'] += len(re.findall(r'Enum\.KeyCode\.|\bK\.',text))
print(dict(counts))
if '--check' in sys.argv and any(counts.values()):
    sys.exit('Move literals to data/config/ui_tokens.toml or data/gameplay/symbols.toml')
