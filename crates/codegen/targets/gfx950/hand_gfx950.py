"""Entries `gen_gfx950.py` cannot learn from llvm-mc's disassembler, written from
the ones it can (and checked against llvm-mc by `tests/gfx950.rs`'s peers).

    python3 hand_gfx950.py 10-scalar.ll

* The immediate-offset form of scalar memory instructions (`s_load_dwordx2 s[0:1],
  s[4:5], 0x10`): SMEM's one bit says whether the second dword is a register
  (SOFFSET) or a 21-bit signed byte offset. The generator learns the register
  form (and takes its offset operand for a register); this is the other.
* `s_waitcnt`, whose operand llvm-mc writes as `vmcnt(0) lgkmcnt(0)`: here a
  number. (The assembler needs `s_waitcnt 112` for `vmcnt(0) lgkmcnt(0)`: counters
  not named are at their largest.)

Running it again changes nothing.
"""

import re
import sys

LOAD = re.compile(
    r'^define void @(?P<name>S_LOAD_DWORD\w*)\.SMEM\((?P<params>[^)]*)\) "enc"="(?P<enc>.*?)" "asm"="(?P<asm>[^"]*)" "asmonly" \{\n  ret void\n\}\n',
    re.M,
)


def imm_form(m):
    enc, asm = m.group("enc"), m.group("asm")
    if not asm.endswith(", s0{cpol}"):
        return None
    # The second dword (32 zero bits: SOFFSET = s0) becomes 11 zero bits and a signed
    # 21-bit offset; and the IMM bit (17, the last of the 15 bits after them) is set.
    enc, n = re.subn(r"0{32}(110000[01]{8})0( glc_16)", r"00000000000 offset_32:s21=offset \g<1>1\2", enc)
    if n != 1:
        return None
    asm = asm[: -len(", s0{cpol}")] + ", {offset}{cpol}"
    params = m.group("params") + ', i64 "imm" %offset'
    return f'define void @{m.group("name")}.SMEM.imm({params}) "enc"="{enc}" "asm"="{asm}" "asmonly" {{\n  ret void\n}}\n'


WAITCNT = (
    'define void @S_WAITCNT.SOPP(i64 "imm" %simm16) "enc"="1011111110001100 simm16_0:16=simm16" '
    '"asm"="s_waitcnt {simm16}" "asmonly" {\n  ret void\n}\n'
)


def apply(text):
    out = []
    for m in LOAD.finditer(text):
        name = m.group("name") + ".SMEM.imm"
        if f"@{name}(" not in text:
            e = imm_form(m)
            if e:
                out.append(e)
    if "@S_WAITCNT.SOPP(" not in text:
        out.append(WAITCNT)
    # (Before the pure bodies `sem_gfx950.py` appends, so that it can read them: it
    # strips and rewrites those, and finds these entries wherever they are.)
    return text.rstrip("\n") + "\n" + "".join(out)


if __name__ == "__main__":
    for path in sys.argv[1:]:
        text = open(path).read()
        new = apply(text)
        open(path, "w").write(new)
        print(f"{path}: {new.count(chr(10)) - text.count(chr(10))} lines added")
