#!/usr/bin/env python3
"""Tables over the typeck todo list (tests/ui_typeck_todo.txt).

Usage: python3 -I tests/typeck_todo_table.py tests/ui_typeck_todo.txt [--list CLASS|CODE|FAMILY]

Prints: reason classes, directory families, missing/extra error codes, and the
top normalised 'type check:' / 'before ...' messages.  With --list, the test
paths of one class (e.g. `--list fp`), one code (`--list E0277`) or one family.
"""
import os, re, sys
from collections import Counter, defaultdict

def parse(path):
    for l in open(path):
        l = l.rstrip("\n")
        if l.startswith("#") or ": " not in l:
            continue
        p, r = l.split(": ", 1)
        yield p, r

def pairs(r):
    m = re.search(r"missing ([^;)]*)", r); e = re.search(r"extra ([^)]*)", r)
    f = lambda x: re.findall(r"(E\d+)@(\d+)", x.group(1)) if x else []
    return f(m), f(e)

def sub(r):
    """Finer class of a 'wrong' test: line-only (same codes, other lines), swap, or mixed."""
    m, e = pairs(r)
    if not m or not e: return ""
    if sorted(c for c, _ in m) == sorted(c for c, _ in e): return "line-only"
    if {c for c, _ in e} <= {c for c, _ in m}: return "extra-subset-of-missing"
    return "mixed"

def klass(r):
    if r.startswith("no diagnostics"): return "no diagnostics"
    if r.startswith("wrong diagnostics"):
        m = re.search(r"missing ([^;)]*)", r); e = re.search(r"extra ([^)]*)", r)
        return "wrong: only missing" if not (e and e.group(1).strip()) else ("wrong: only extra" if not (m and m.group(1).strip()) else "wrong: both")
    if r.startswith("before"): return "before typeck"
    if r.startswith("type check"): return "false positive (type check)"
    if r.startswith("crash"): return "crash"
    return "other"

def codes(r):
    miss, extra = [], []
    m = re.search(r"missing ([^;)]*)", r); e = re.search(r"extra ([^)]*)", r)
    if m: miss = re.findall(r"(E\d+)@", m.group(1))
    if e: extra = re.findall(r"(E\d+)@", e.group(1))
    return miss, extra

def norm(r):
    m = r.split(": ", 1)[1] if r.startswith("type check") else r
    m = re.sub(r"`[^`]*`", "`_`", m); m = re.sub(r"\d+", "N", m)
    return (r.split(":")[0] + ": " + m)[:150]

def fam(p):
    return p.split("/")[0]

UI = os.environ.get("EPITOME_RUST", "/home/amy/rust-lang") + "/tests/ui/"
RESOLVE = {"E0425", "E0423", "E0432", "E0433", "E0532", "E0401", "E0405", "E0412", "E0573", "E0574", "E0782", "E0404", "E0424", "E0428", "E0364", "E0365", "E0603", "E0616", "E0451"}
ITEMS = {"E0119", "E0204", "E0207", "E0046", "E0053", "E0049", "E0050", "E0117", "E0120", "E0184", "E0185", "E0186", "E0195", "E0201", "E0210", "E0592", "E0392", "E0121"}

def header(p):
    try:
        return open(UI + p.split("#")[0], errors="replace").read()
    except OSError:
        return ""

def batch(p, r):
    """The implementation batch of a test (the first rule that matches), so batches never overlap."""
    k = klass(r); ms, ex = codes(r); allc = set(ms) | set(ex); src = header(p)
    f = p.split("/")
    if k in ("before typeck", "other") or k == "crash": return "B0 expand/parse/resolve before typeck"
    if "E0080" in allc: return "B1 const evaluation (E0080)"
    if "next-solver" in p or "#next" in p or re.search(r"^//@ compile-flags:.*-Znext-solver", src, re.M): return "B2 next-solver specific"
    if "const_trait_impl" in src or "const-traits" in p: return "B3 const traits (~const, [const])"
    if f[0] in ("delegation",) or "fn_delegation" in src: return "B4 fn delegation (reuse)"
    if f[0] in ("const-generics", "consts") or re.search(r"generic_const_exprs|min_generic_const_args|adt_const_params|generic_const_items|macroless_generic_const_args", src): return "B5 const generics / const args"
    if k == "wrong: only extra": return "B6 cascade suppression (extra errors only)"
    if "E0658" in ms: return "B7 feature gates / stability (E0658)"
    if f[0] in ("impl-trait", "type-alias-impl-trait", "async-await", "coroutine", "async-closures") or re.search(r"type_alias_impl_trait|coroutines|impl_trait_in", src): return "B8 opaque types, async, coroutines"
    if allc & RESOLVE: return "B9 name-resolution error classification"
    if allc & ITEMS: return "B10 item checks (coherence, impl vs trait, params)"
    if "E0282" in allc: return "B11 inference ambiguity (E0282)"
    if allc & {"E0038", "E0599", "E0609", "E0369", "E0061", "E0107", "E0191", "E0220", "E0229", "E0223", "E0605", "E0606", "E0004", "E0005", "E0133"}: return "B12 methods, dyn compatibility, generics args, casts, patterns"
    if "E0277" in allc: return "B13 trait obligations (E0277 residue)"
    if "E0308" in allc: return "B14 type mismatch (E0308 residue)"
    return "B15 other"

def main():
    rows = list(parse(sys.argv[1]))
    if "--batches" in sys.argv:
        cnt = Counter(batch(p, r) for p, r in rows)
        for k in sorted(cnt, key=lambda x: int(x.split()[0][1:])): print(f"{cnt[k]:5} {k}")
        return
    if "--batch" in sys.argv:
        b = sys.argv[sys.argv.index("--batch") + 1]
        for p, r in rows:
            if batch(p, r).startswith(b + " "): print(f"{p}: {r}")
        return
    if "--list" in sys.argv:
        k = sys.argv[sys.argv.index("--list") + 1]
        for p, r in rows:
            ms, ex = codes(r)
            if klass(r).startswith(k) or fam(p) == k or k in ms or k in ex:
                print(f"{p}: {r}")
        return
    print(f"{len(rows)} tests\n\n== reason class")
    for k, n in Counter(klass(r) for _, r in rows).most_common(): print(f"{n:5} {k}")
    dup = [p for p, r in rows if len(pairs(r)[0]) != len(set(pairs(r)[0]))]
    print(f"\n== tests whose missing list repeats an entry (rustc emits two errors with one code on a line): {len(dup)}")
    print("\n== wrong (both) sub-class")
    for k, n in Counter(sub(r) for _, r in rows if klass(r) == "wrong: both").most_common(): print(f"{n:5} {k}")
    print("\n== family (top 40)")
    for k, n in Counter(fam(p) for p, _ in rows).most_common(40): print(f"{n:5} {k}")
    mc, ec, only = Counter(), Counter(), Counter()
    for _, r in rows:
        ms, ex = codes(r)
        mc.update(set(ms)); ec.update(set(ex))
        if ms and not ex: only.update(set(ms))
    print("\n== missing codes (tests) / only-missing tests")
    for k, n in mc.most_common(40): print(f"{n:5} {only[k]:5} {k}")
    print("\n== extra codes")
    for k, n in ec.most_common(25): print(f"{n:5} {k}")
    print("\n== top messages")
    for k, n in Counter(norm(r) for _, r in rows if r.startswith(("type check", "before", "crash"))).most_common(40): print(f"{n:5} {k}")
main()
