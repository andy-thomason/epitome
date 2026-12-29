import re, json
lines = [l.rstrip('\n') for l in open('c23/annexA.txt')]
# join: stop at A.4
end = next(i for i,l in enumerate(lines) if re.match(r'\s*A\.4 ', l))
lines = lines[:end]
hdr = re.compile(r'^\s*(?:\((\d[\d.]*)\)\s*)?([A-Za-z_][\w-]*):( one of)?\s*$')
sec = re.compile(r'^\s*(A\.\d+(?:\.\d+)?) (.+)$')
rules = []; cur = None; secs = []; csec = ''
for l in lines:
    if re.match(r'^\s*\[-?\d+ex\]\s*$', l) or re.match(r'^1\s+NOTE', l): continue
    m = sec.match(l)
    if m and not hdr.match(l): csec = (m.group(1), m.group(2)); continue
    m = hdr.match(l)
    if m:
        cur = dict(sec=csec, clause=m.group(1) or '', name=m.group(2), oneof=bool(m.group(3)), raw=[]); rules.append(cur); continue
    if cur is not None and l.strip(): cur['raw'].append((len(l) - len(l.lstrip()), l.strip()))
names = {r['name'] for r in rules}
def tok(w):
    if w.endswith('opt') and (w[:-3] in names or w[:-3] in ("’", "'")):
        b = w[:-3]
        return ("'\\''" if b in ("’","'") else b) + '?'
    if w in names: return w
    w = w.replace('’', "'")
    return "'" + w.replace('\\', '\\\\').replace("'", "\\'") + "'"
PROSE = ('any ', 'each ', 'a ( character', 'the new-line')
out = []
for r in rules:
    alts = []
    if r['oneof']:
        for _, t in r['raw']:
            alts += [tok(w) for w in t.split()]
    else:
        base = r['raw'][0][0] if r['raw'] else 0
        for ind, t in r['raw']:
            if alts and ind > base + 12: alts[-1] += ' ' + t; continue
            if alts and alts[-1].startswith('/*') and not t.startswith(PROSE) and ind > base: alts[-1] += ' ' + t; continue
            alts.append(t)
        fixed = []
        for a in alts:
            if a.startswith(PROSE) or a.startswith('/*'):
                a = a.replace('’', "'")
                fixed.append('/* ' + a.strip('/* ').replace('*/','* /') + ' */' if not a.startswith('/*') else a)
            else:
                fixed.append(' '.join(tok(w) for w in a.split()))
        alts = fixed
    out.append(dict(sec=r['sec'], clause=r['clause'], name=r['name'], oneof=r['oneof'], alts=alts))
json.dump(out, open('gen/c.json','w'), indent=1)
print(len(out), 'rules')
