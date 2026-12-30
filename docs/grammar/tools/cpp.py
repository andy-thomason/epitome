import re, sys, json
D = sys.argv[1]
FILES = ["lex","basic","expressions","statements","declarations","modules","classes","overloading","templates","exceptions","preprocessor","grammar"]
SEC = {}
def unesc(s):
    s = re.sub(r'\\textbackslash\s?', lambda m: '\\', s).replace(r'\caret', '^').replace(r'\dotsc', '...')
    s = re.sub(r'\\([{}~#%&_$^|<>])', r'\1', s)
    s = s.replace('{}', '').replace('$', '')
    return s
def parse_group(s, i):
    """s[i] == '{' ; return (content, next index)"""
    while s[i] in ' \n': i += 1
    assert i < len(s) and s[i] == '{', repr(s)
    d = 0; j = i
    while True:
        c = s[j]
        if c == '\\': j += 2; continue
        if c == '{': d += 1
        elif c == '}':
            d -= 1
            if d == 0: return s[i+1:j], j+1
        j += 1

def term_words(body):
    body = body.replace('\\caret{}', '^').replace('\\caret', '^')
    body = re.sub(r'\\rlap\{\\,?([^}]*)\}', r'\1', body)
    body = re.sub(r'\\keyword\{([^}]*)\}', r'\1', body)
    body = re.sub(r'\\xname\{([^}]*)\}', r'__\1', body)
    body = re.sub(r'\\mname\{([^}]*)\}', r'__\1__', body)
    body = re.sub(r'\\(?:textit|textrm|exposid)\{([^}]*)\}', r'\1', body)
    body = body.replace('\\ ', ' ').replace('\\,', '')
    return unesc(body).split()
def q(w): return "'" + w.replace('\\', '\\\\').replace("'", "\\'") + "'"
def prose(s):
    s = re.sub(r'\\terminal\{((?:\\.|[^}\\])*)\}', lambda m: ' '.join(q(w) for w in term_words(m.group(1))), s)
    s = re.sub(r'\\tref\{([^}]*)\}', r'\1', s)
    s = re.sub(r'\\(?:xname|mname)\{([^}]*)\}', r'\1', s)
    s = re.sub(r'\\unicode\{[0-9a-f]+\}\{([^}]*)\}', r'\1', s)
    s = re.sub(r'\\(?:grammarterm|placeholder|exposid|textnormal|tcode)\{([^}]*)\}', r'\1', s)
    return unesc(s).replace('*/', '* /').strip()
def conv(s):
    """convert an alternative's TeX to EBNF text"""
    out = []; i = 0
    while i < len(s):
        c = s[i]
        if c == '\\':
            m = re.match(r'\\([A-Za-z]+)', s[i:])
            if not m:
                out.append(unesc(s[i:i+2])); i += 2; continue
            name = m.group(1); i += 1 + len(name)
            if name in ('terminal','keyword'):
                body, i = parse_group(s, i)
                out.append(' '.join(q(w) for w in term_words(body)))
            elif name == 'opt':
                body, i = parse_group(s, i)
                inner = conv(body).strip()
                out.append(inner + '?' if re.fullmatch(r"\S+", inner) else '(' + inner + ')?')
            elif name in ('textnormal','descr'):
                body, i = parse_group(s, i)
                out.append('/* ' + prose(body) + ' */')
            elif name in ('exposid','placeholder','grammarterm','xname','mname','idxcode'):
                body, i = parse_group(s, i)
                out.append(('exposition:' if name=='exposid' else '') + body)
            elif name == 'unicode':
                a, i = parse_group(s, i); b, i = parse_group(s, i); out.append(b)
            elif name in ('bnfindent','quad','microtypesetup','itcorr'):
                pass
            elif name == 'rlap':
                body, i = parse_group(s, i)
            elif name in ('textbackslash','textbackslash'):
                out.append('\\')
            elif name == 'caret': out.append('^')
            elif name == 'textbackslash': out.append('\\')
            else:
                out.append(f'<?{name}?>')
        elif c in '{}': i += 1
        else:
            out.append(c); i += 1
    return re.sub(r'\s+', ' ', ''.join(out)).strip()

rules = []   # (file, section, name, oneof, [alts])
for f in FILES:
    tex = open(f'{D}/{f}.tex').read()
    sec = ''
    pos = 0
    pat = re.compile(r'\\rSec(\d)\[([^\]]*)\]\{([^}]*)\}|\\begin\{(bnf|ncbnf)\}(.*?)\\end\{\4\}', re.S)
    for m in pat.finditer(tex):
        if m.group(1) is not None:
            sec = (m.group(2), m.group(3)); continue
        kind, body = m.group(4), m.group(5)
        if kind == 'ncbnf' and f != 'grammar': continue
        body = re.sub(r'(?m)^\s*%.*$', '', body)
        body = re.sub(r'(?<!\\)%[^\n]*\n\s*', '', body)
        # split into rules on \nontermdef
        parts = re.split(r'\\nontermdef\{([^}]*)\}', body)
        for k in range(1, len(parts), 2):
            name = parts[k]; rest = parts[k+1]
            oneof = bool(re.match(r'\s*\\textnormal\{one of\}', rest))
            if oneof: rest = re.sub(r'^\s*\\textnormal\{one of\}', '', rest)
            lines = re.split(r'\\br\b', rest)
            alts = []
            for ln in lines:
                ln = ln.strip()
                if not ln: continue
                if ln.startswith(r'\bnfindent') and alts:
                    alts[-1] += ' ' + ln
                else:
                    alts.append(ln)
            rules.append((f, sec, name, oneof, alts))
out = []
for f, sec, name, oneof, alts in rules:
    res = []
    if oneof:
        for a in alts:
            for t in re.finditer(r'\\terminal\{((?:\\\w+\{[^}]*\}|\\.|[^}\\])*)\}', a):
                res += [q(w) for w in term_words(t.group(1))]
        if not res: res = [conv(a) for a in alts]
    else:
        res = [conv(a) for a in alts]
    out.append(dict(file=f, sec=sec, name=name, oneof=oneof, alts=res))
json.dump(out, open(sys.argv[2], 'w'), indent=1)
print(len(out), 'rules')
