import json, re, textwrap, sys
OUT = sys.argv[1]
def fmt(x):
    n, alts = x['name'], x['alts']
    if x['oneof'] or (len(alts) > 6 and all(re.fullmatch(r"'[^' ]*'", a) for a in alts)):
        pad = ' ' * (len(n) + 5)
        body = []; cur = ''
        for k, a in enumerate(alts):
            piece = a + (' |' if k < len(alts) - 1 else '')
            if cur and len(pad) + len(cur) + 1 + len(piece) > 100: body.append(cur); cur = piece
            else: cur = (cur + ' ' + piece).strip()
        body.append(cur)
        return n + ' ::= ' + body[0] + ''.join('\n' + pad + l for l in body[1:])
    if not alts: return n + ' ::= /* empty */'
    s = n + ' ::= ' + alts[0]
    for a in alts[1:]: s += '\n' + ' ' * (len(n) + 1) + '| ' + a
    return s
def emit(rules, title, intro, secfmt, extra=None):
    o = ['# ' + title, '', intro, '']
    last = None
    for x in rules:
        if x['sec'] != last:
            if last is not None: o.append('```\n')
            last = x['sec']
            o.append('## ' + secfmt(x['sec']) + '\n\n```ebnf')
        o.append(fmt(x))
    o.append('```\n')
    if extra: o.append(extra)
    return '\n'.join(o)
# ---------- C
c = json.load(open('gen/c.json'))
for x in c:
    if x['name'] == 'keyword': x['alts'] = sorted(x['alts'], key=lambda a: a.strip("'_").lower())
cmd = emit(c, 'C23 grammar (BNF)',
 'Generated from Annex A "Language syntax summary" of the C23 working draft dated 2023-01-24 '
 '(`sys-research/c-standard-drafts` on GitHub). See [README.md](README.md) for the notation. '
 'The clause number of each rule in the standard is not repeated here; rule order follows the annex.',
 lambda s: f'{s[0]} {s[1]}' if s else 'Preamble')
open(OUT + '/c23.md', 'w').write(cmd)
# ---------- C++
cp = json.load(open('gen/cpp.json'))
kw = []
tex = open('cppdraft/lex.tex').read()
m = re.search(r'\\begin\{multicolfloattable\}\{Keywords\}\{lex.key\}(.*?)\\end\{multicolfloattable\}', tex, re.S)
kw = re.findall(r'\\keyword\{([^}]*)\}', m.group(1))
for x in cp:
    if x['name'] == 'keyword':
        x['alts'] = ['/* one of the reserved words below */', 'import-keyword', 'module-keyword', 'export-keyword']
# context-dependent preprocessing tokens the draft leaves implicit
extra_rules = [
 dict(file='lex', sec=('lex.key','Keywords'), name='reserved-word', oneof=True, alts=["'" + k + "'" for k in sorted(kw)]),
 dict(file='lex', sec=('lex.key','Keywords'), name='import-keyword', oneof=False, alts=["'import' /* context-dependent: first token of a line, see [cpp.import] */"]),
 dict(file='lex', sec=('lex.key','Keywords'), name='module-keyword', oneof=False, alts=["'module' /* context-dependent, see [cpp.module] */"]),
 dict(file='lex', sec=('lex.key','Keywords'), name='export-keyword', oneof=False, alts=["'export' /* context-dependent, see [cpp.module] */"]),
 dict(file='lex', sec=('lex.key','Keywords'), name='pp-token', oneof=False, alts=['preprocessing-token']),
]
i = next(i for i, x in enumerate(cp) if x['name'] == 'keyword')
cp[i+1:i+1] = extra_rules
for x in cp:
    if x['name'] == 'keyword': x['alts'][0] = '/* a reserved-word */ reserved-word'
cppmd = emit(cp, 'C++ grammar (BNF)',
 'Generated from the `bnf` blocks of the C++ working draft (`cplusplus/draft`, commit `250b53f`, 2026-12-28; '
 'sources `lex`, `basic`, `expr`, `stmt`, `dcl`, `module`, `class`, `over`, `temp`, `except`, `cpp`, plus the '
 'Annex "Grammar summary" additions). See [README.md](README.md) for the notation. '
 'As the draft says, this grammar accepts a superset of valid C++: disambiguation rules, access control and '
 'type rules weed out the rest.',
 lambda s: f'[{s[0]}] {s[1]}' if s else 'Preamble')
open(OUT + '/cpp.md', 'w').write(cppmd)
print(len(c), len(cp))
