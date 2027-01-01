# llvm-mc crashes found while generating the gfx950 description

`gen_gfx950.py` disassembles millions of operand-value probes with
`llvm-mc -triple=amdgcn-amd-amdhsa -mcpu=gfx950 -disassemble -show-encoding`.
It found that **llvm-mc segfaults on some inputs**, deterministically. This
directory is the evidence, written by the generator itself (`crashes.log`, one
JSON record per crash, and for each a runnable `NNNN.sh` and its `NNNN.in`).

| | |
|---|---|
| llvm-mc | Ubuntu LLVM 20.1.2 (and 18.1.3: same input crashes, with `-mcpu=gfx942`) |
| crashed batches | 630 (of the full 33-encoding run) |
| distinct inputs that crash alone | 58; two shapes checked by hand, a VOP1 word followed by a 32-bit literal, and a VOP3 word (each crashes on its own) |
| status | -11 (SIGSEGV) in all 58 |
| crashes again on re-run | 58 of 58, both times (not flaky) |
| hangs | 0 |

Smallest reproducer (one 8-byte instruction, a VOP1 with a 32-bit literal):

    echo '0xff,0xa4,0xd4,0x7e,0x78,0x56,0x34,0x12' | \
      llvm-mc -triple=amdgcn-amd-amdhsa -mcpu=gfx950 -disassemble -show-encoding

The first four bytes alone are only "invalid instruction encoding"; with the
literal after them the disassembler dies inside `libLLVM.so` (stack dump on
stderr; `crashes.log` keeps the head of it). Not reported upstream yet.

## Why it mattered

The generator used to read "no answer" as "invalid". A batch that crashed
answered nothing for every word after the crash, so unrelated words, scalar ones
included, were taken to be invalid operand values: in the first full run
`S_ADD_U32` excluded `s1`, `s20`, `s56` ... (12 exclusions), and could not be
assembled. The generator now splits a crashed batch until each crashing line is
alone, logs it here, and answers every other line from its own run. With that,
the same entry has no such exclusions.

Regenerate this evidence with a full run: `GFX_CRASH_DIR=dir python3
gen_gfx950.py amdgpu_isa_cdna4.xml` (about 16 minutes).
