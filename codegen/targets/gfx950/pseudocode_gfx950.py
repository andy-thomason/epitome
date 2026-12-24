"""Reads the operational pseudocode of each instruction from AMD's CDNA4
instruction set architecture reference (the PDF, as text from `pdftotext
-layout`), for `sem_gfx950.py`.

    python3 pseudocode_gfx950.py cdna4.txt amdgpu_isa_cdna4.xml > pseudocode.json

An instruction's section is its name and opcode on a line, a paragraph of
prose, then the pseudocode indented by two spaces, then maybe "Notes". The
page headers and footers that fall inside a section are dropped.
"""

import json
import re
import sys
import xml.etree.ElementTree as ET

HEADING = re.compile(r"^([A-Z][A-Z0-9_]+)\s+(\d+)\s*$")
PAGE = re.compile(r"^\s*(\d+\.\d+\. .*\d+ of \d+|CDNA4 Instruction Set Architecture|\d+)\s*$")


def names(xml):
    root = ET.parse(xml).getroot()
    return {i.findtext("InstructionName") for i in root.findall(".//Instructions/Instruction")}


def extract(text, known):
    sections = {}
    cur = None
    for raw in text.replace("\f", "\n").split("\n"):
        m = HEADING.match(raw)
        if m and m.group(1) in known:
            cur = m.group(1)
            # (An instruction's name also heads the table of contents and the
            # index: the last section of a name is the one with code.)
            sections[cur] = {"opcode": int(m.group(2)), "lines": []}
            continue
        if cur is None or PAGE.match(raw):
            continue
        sections[cur]["lines"].append(raw)
    out = {}
    for name, s in sections.items():
        code, prose, in_code = [], [], False
        for l in s["lines"]:
            if not l.strip():
                continue
            if l.strip() == "Notes":
                break
            if l.startswith("  ") and (in_code or not prose or True):
                in_code = True
                code.append(l.strip())
            elif in_code:
                # Prose after code, still before "Notes": the section is over.
                break
            else:
                prose.append(l.strip())
        out[name] = {"opcode": s["opcode"], "prose": " ".join(prose), "code": code}
    return out


if __name__ == "__main__":
    text = open(sys.argv[1], encoding="utf-8", errors="replace").read()
    known = names(sys.argv[2])
    out = extract(text, known)
    json.dump(out, sys.stdout, indent=1)
    have = sum(1 for v in out.values() if v["code"])
    print(f"{len(known)} instructions in the XML, {len(out)} sections found, {have} with pseudocode", file=sys.stderr)
