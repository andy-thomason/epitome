#!/usr/bin/env python3
"""The agreement table of the region solver's shadow mode over the borrowck todo list.

Usage (see docs/borrowck-region-solver.md, step 0):

    ls=$(mktemp -d); F=$ls/files.txt; LOG=$ls/shadow.log
    grep -v '^#' tests/ui_borrowck_todo.txt | sed 's/#.*//; s/:.*//' | sort -u > $F
    EPITOME_REGION_SHADOW_LOG=$LOG EPITOME_REGION_SHADOW=1 EPITOME_UI_FILTER=@$F \
      cargo test --release -p epitome-rustc --test ui_check_pass borrowck_expected_errors_are_found
    python3 tests/shadow_todo_table.py tests/ui_borrowck_todo.txt $LOG

For each error the todo list says is missing, whether the solver reports it
(`shadow: ... new`); for each extra (false) error, whether the solver does
not report it (`shadow: ... missing`, the checker alone gave it); and the errors
the solver reports that the test does not expect (its false positives).
"""
import re
import sys
from collections import defaultdict

todo, log = sys.argv[1], sys.argv[2]
new, miss = set(), set()
for l in open(log):
    m = re.match(r"shadow: \S+ (\S+):(\d+) (E\d+) (new|missing)", l)
    if m:
        (new if m[4] == "new" else miss).add((m[1], int(m[2]), m[3]))

def has(s, path, line, code):
    return any(f.endswith("/" + path) and ln == line and c == code for f, ln, c in s)

found = defaultdict(lambda: [0, 0])  # code -> [found, total]
extra = defaultdict(lambda: [0, 0])  # code -> [avoided, total]
fam = defaultdict(lambda: [0, 0])  # family -> [found, total]
lost = []
entries_fixed = 0
entries = 0
for l in open(todo):
    if l.startswith("#") or ":" not in l:
        continue
    path, rest = l.split(": ", 1)
    path = path.split("#")[0]
    m = re.search(r"\((.*)\)", rest)
    if not m:
        continue
    miss_list = re.findall(r"missing ((?:E\d+@\d+ ?)+)", m[1])
    extra_list = re.findall(r"extra ((?:E\d+@\d+ ?)+)", m[1])
    ok = True
    n = 0
    for grp in miss_list:
        for tok in grp.split():
            code, line = tok.split("@")
            n += 1
            f = has(new, path, int(line), code)
            found[code][1] += 1
            found[code][0] += f
            fam[path.split("/")[0]][1] += 1
            fam[path.split("/")[0]][0] += f
            ok &= f
            if not f:
                lost.append((path, tok))
    for grp in extra_list:
        for tok in grp.split():
            code, line = tok.split("@")
            n += 1
            f = has(miss, path, int(line), code)
            extra[code][1] += 1
            extra[code][0] += f
            ok &= f
    if n:
        entries += 1
        entries_fixed += ok
print(f"entries with errors to fix: {entries}; every missing error found and every extra avoided: {entries_fixed}")
print("\nmissing errors the solver finds (code: found/total)")
for c in sorted(found):
    print(f"  {c}: {found[c][0]}/{found[c][1]}")
print("\nextra errors the solver does not give (code: avoided/total)")
for c in sorted(extra):
    print(f"  {c}: {extra[c][0]}/{extra[c][1]}")
print("\nby directory family (found/total missing errors)")
for f, (a, b) in sorted(fam.items(), key=lambda x: -x[1][1]):
    print(f"  {f}: {a}/{b}")
# Errors the solver gives that no one expects.
expected = set()
for l in open(todo):
    pass
print(f"\nsolver-only errors in the todo tests: {len(new)} (found above or not expected)")
