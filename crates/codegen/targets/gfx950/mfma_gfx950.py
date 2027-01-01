"""The matrix instructions (`VOP3P_MFMA`: MFMA and the sparse SMFMAC), written from
AMD's instruction XML and checked against llvm-mc by `crates/emu/tests/gfx950_mfma.rs`.

    python3 mfma_gfx950.py <amdgpu_isa_cdna4.xml> 20-vector.ll 05-enums.ll

`gen_gfx950.py` cannot learn these from llvm-mc's disassembler (it crashes on much
of what that needs, and the operands are register tuples of up to 32 registers
that are `v` or `a` registers as one bit says), so they are made here from the
facts the XML gives: name, opcode, and the size of each operand.

The word (bit 63 first):

    blgp:3  acc1 acc0  src2:9  src1:9  src0:9  110100111  op:7  acc_cd  abid:4  cbsz:3  vdst:8

A source is a register of the 256 `v` or, with its `acc` bit, `a` registers (its
ninth bit is set: it is a VGPR, not a scalar); `acc_cd` says whether the
destination, and the accumulator input `src2`, are `a` registers: it belongs to neither
(each operand must give back its own value when decoded), so each instruction has an
entry for each (`.acc`). A source's value is `register | a << 8`.
Tuples of more than a register start at an even one. `src2` can also be the
constant 0 (an entry of its own); the sparse forms take a 32-bit index register.

Left out: the `F8F6F4` forms, whose tuples are shorter for the narrower formats
(`cbsz`, `blgp` choose), and the scaled `VOP3PX2` forms.

Running it again replaces what it wrote.
"""

import os
import re
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import gen_gfx950 as g  # noqa: E402

MARK = "mfma_"
SKIP = ("F8F6F4",)


def tuple_names(n, c):
    """Names of n-register tuples of `c` registers by first register."""
    return {r: (f"{c}{r}" if n == 1 else f"{c}[{r}:{r + n - 1}]") for r in range(0, 256 - n + 1, 1 if n == 1 else 2)}


def src_names(n):
    """A source's: register | a << 8, as it has an `a` bit of its own."""
    return {r | 256 * (c == "a"): v for c in "va" for r, v in tuple_names(n, c).items()}


def modifier(name, n):
    return {v: ("" if v == 0 else f" {name}:{v}") for v in range(1 << n)}


def node(name, names):
    parts = [f'!"{name}"']
    for v in sorted(names):
        parts += [f'!"{v}"', f'!"{g.pattern_escape(names[v])}"']
    return "!{" + ", ".join(parts) + "}"


def forms(xml):
    encs, fs = g.load(xml)
    g.ENCODINGS.update(encs)
    return [f for f in fs if f.enc.name == "VOP3P_MFMA" and not any(s in f.name for s in SKIP)]


def entries(fs, widths):
    """The text of each entry; the widths of tuples it uses are added to `widths`.
    The destination and `src2` are `v` or `a` registers together (one bit,
    `acc_cd`, which belongs to neither): an entry for each."""
    out = []
    for f in fs:
        size = {o.field: o.size // 32 for o in f.operands}
        sparse = "SMFMAC" in f.name
        asm = f.name.lower()
        widths.update(size[k] for k in ("VDST", "SRC0", "SRC1") + (() if sparse else ("SRC2",)))
        mods = [f'i32 "enum"="{MARK}cbsz" %cbsz', f'i32 "enum"="{MARK}abid" %abid', f'i32 "enum"="{MARK}blgp" %blgp']
        # (The sparse forms have no `blgp`: those bits are zero. The double-precision
        # ones negate their sources with them: `neg:[a,b,c]`.)
        last = "neg" if "F64" in f.name else "blgp"
        head = ("000" if sparse else f"{last}_61:3={last}") + " a1_60:1=(src1>>8)&1 a0_59:1=(src0>>8)&1"
        if sparse:
            mods = mods[:2]
        elif last == "neg":
            mods[2] = f'i32 "enum"="{MARK}neg" %neg'
        blgp = "" if sparse else "{" + last + "}"
        for acc in (0, 1):
            c = "a" if acc else "v"
            ops = [
                f'i32 "enum"="{MARK}{c}{size["VDST"]}" %vdst',
                f'i32 "enum"="{MARK}t{size["SRC0"]}" %src0',
                f'i32 "enum"="{MARK}t{size["SRC1"]}" %src1',
            ]
            tail = (
                f"1 src1_41:8=src1&255 1 src0_32:8=src0&255 110100111 {f.opcode:07b} "
                f"{acc} abid_11:4=abid cbsz_8:3=cbsz vdst_0:8=vdst"
            )
            # src2: a register of the tuple's width (or the index: always a `v`), or the constant 0.
            if sparse:
                variants = [(f'i32 "enum"="{MARK}v1" %src2', "1 src2_50:8=src2", "{src2}", "")]
            else:
                variants = [
                    (f'i32 "enum"="{MARK}{c}{size["SRC2"]}" %src2', "1 src2_50:8=src2", "{src2}", ""),
                    (None, "010000000", "0", ".zero"),
                ]
            for op2, enc2, text2, suffix in variants:
                params = ops + ([op2] if op2 else []) + mods
                name = f"{f.name}.VOP3P_MFMA" + (".acc" if acc else "") + suffix
                out.append(
                    f'define void @{name}({", ".join(params)}) "enc"="{head} {enc2} {tail}" '
                    f'"asm"="{asm} {{vdst}}, {{src0}}, {{src1}}, {text2}{{cbsz}}{{abid}}{blgp}" "asmonly" {{\n  ret void\n}}'
                )
    return out


def apply(xml, vec_path, enum_path):
    fs = forms(xml)
    widths = set()
    ents = entries(fs, widths)
    tables = {f"{MARK}t{n}": src_names(n) for n in widths}
    tables.update({f"{MARK}{c}{n}": tuple_names(n, c) for n in widths for c in "va"})
    tables[f"{MARK}v1"] = tuple_names(1, "v")
    tables[f"{MARK}cbsz"] = modifier("cbsz", 3)
    tables[f"{MARK}abid"] = modifier("abid", 4)
    tables[f"{MARK}blgp"] = modifier("blgp", 3)
    tables[f"{MARK}neg"] = {v: ("" if v == 0 else f" neg:[{v & 1},{v >> 1 & 1},{v >> 2 & 1}]") for v in range(8)}

    # The enums: drop earlier nodes of ours, then add these.
    lines = open(enum_path).read().rstrip("\n").split("\n")
    ours = {m.group(1) for l in lines for m in [re.match(rf'!(\d+) = !\{{!"{MARK}', l)] if m}
    lines = [l for l in lines if not re.match(rf'!(\d+) = !\{{!"{MARK}', l)]
    ids = [int(m.group(1)) for l in lines for m in [re.match(r"!(\d+) = ", l)] if m]
    first = max(ids) + 1
    new = [f"!{first + k} = {node(n, tables[n])}" for k, n in enumerate(sorted(tables))]
    for i, l in enumerate(lines):
        if l.startswith("!target.enums"):
            kept = [x for x in re.findall(r"!(\d+)", l.split("=", 1)[1]) if x not in ours]
            lines[i] = "!target.enums = !{" + ", ".join(f"!{x}" for x in kept + [str(first + k) for k in range(len(new))]) + "}"
    open(enum_path, "w").write("\n".join(lines + new) + "\n")

    # The entries: drop earlier ones of ours.
    text = open(vec_path).read()
    text = re.sub(r"define void @V_S?MFMAC?_\w*\.VOP3P_MFMA[^\n]*\{\n  ret void\n\}\n?", "", text)
    open(vec_path, "w").write(text.rstrip("\n") + "\n" + "\n".join(ents) + "\n")
    print(f"{len(ents)} entries for {len(fs)} instructions; {len(tables)} enums")


if __name__ == "__main__":
    apply(*sys.argv[1:4])
