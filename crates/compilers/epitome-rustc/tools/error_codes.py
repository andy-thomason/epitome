#!/usr/bin/env python3
"""Writes src/error_codes.rs: rustc's error codes, from `rustc --explain`.

Every code the installed rustc explains becomes a variant of `Code`, with the
first sentence of its explanation as its doc comment. Those the explanation
says are no longer emitted are kept, and say so: the UI tests still expect
some of them.

    python3 tools/error_codes.py            # rewrite src/error_codes.rs
    python3 tools/error_codes.py --check    # fail if it is out of date

Only rustc's own output is read (its documentation, as the tool prints it),
never its source.
"""

import os
import re
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.join(HERE, "..", "src", "error_codes.rs")
LAST = 999


def explain(code):
    r = subprocess.run(["rustc", "--explain", code], capture_output=True, text=True)
    return r.stdout if r.returncode == 0 else None


def summary(text):
    """The first sentence of the first paragraph that is not a heading."""
    para = []
    for line in text.splitlines():
        if line.startswith("#"):
            continue
        if not line.strip():
            if para:
                break
            continue
        para.append(line.strip())
    s = " ".join(para)
    m = re.match(r"(.+?[.:])(\s|$)", s)
    s = m.group(1) if m else s
    if s.endswith(":"):
        s = s[:-1] + "."
    return s


def main():
    version = subprocess.run(["rustc", "--version"], capture_output=True, text=True).stdout.strip()
    codes = []
    for i in range(1, LAST + 1):
        code = f"E{i:04}"
        text = explain(code)
        if text is None:
            continue
        doc = summary(text)
        if "no longer emitted" in text:
            doc = "(No longer emitted, rustc says.) " + doc
        codes.append((code, doc))

    out = []
    out.append(f"//! rustc's error codes: written by `tools/error_codes.py` from")
    out.append(f"//! `rustc --explain` ({version}). Do not edit.")
    out.append("")
    out.append("/// An error code that rustc explains.")
    out.append("#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Debug)]")
    out.append("pub enum Code {")
    for code, doc in codes:
        out.append(f"    /// {doc}")
        out.append(f"    {code},")
    out.append("}")
    out.append("")
    out.append("impl Code {")
    out.append("    /// Every code, in order.")
    out.append("    pub const ALL: &[Code] = &[")
    for code, _ in codes:
        out.append(f"        Code::{code},")
    out.append("    ];")
    out.append("")
    out.append("    /// `\"E0597\"`.")
    out.append("    pub fn as_str(self) -> &'static str {")
    out.append("        match self {")
    for code, _ in codes:
        out.append(f'            Code::{code} => "{code}",')
    out.append("        }")
    out.append("    }")
    out.append("}")
    text = "\n".join(out) + "\n"

    if "--check" in sys.argv:
        with open(OUT) as f:
            if f.read() != text:
                sys.exit(f"{OUT} is out of date: run tools/error_codes.py")
        print(f"{len(codes)} codes, up to date")
        return
    with open(OUT, "w") as f:
        f.write(text)
    print(f"wrote {len(codes)} codes to {os.path.normpath(OUT)}")


if __name__ == "__main__":
    main()
