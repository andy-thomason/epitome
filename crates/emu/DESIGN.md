# epitome-emu: emulators generated from machine descriptions

## Status

Built: `Memory`, `Cpu`, the generator (`src/generate.rs`, run by
`cargo run --release -p epitome-emu --bin epitome-emu-gen`), and generated
executors for every target in `src/generated/`. Tested by assembling with
`epitome-as` and running (`tests/riscv64.rs`, `tests/other_cpus.rs`).

What the first generator does differently from the plan below: it generates
the **executors** only (way 2). Decoding still uses the description's own
decoder (`epitome_codegen::mir::decode`), with a preference for entries that
have an executor; a generated decoder comes later.

How much of each description can be executed, measured by the generator
(instructions with a body the generator can translate, of all instructions;
the rest is `asm_only`, entries written for the assembler and disassembler):

| Target | Instructions | Assembly only | With a body | Generated |
|---|---|---|---|---|
| riscv64 | 3,091 | 2,792 | 299 | 135 |
| aarch64 | 15,665 | 11,242 | 4,423 | 270 |
| x86_64 | 34,793 | 32,773 | 2,020 | 189 |
| gfx1151 | 16,342 | 16,342 | 0 | 0 |
| gfx950 | 3,408 | 2,263 | 650 | 1,104 |
| r600 | 766 | 766 | 0 | 0 |

What stops the rest, by count: vector values (aarch64 3,048, x86 1,591),
atomics (`AtomicRmw`, `cmpxchg`, LL/SC), floating point, `call`s to
`llvm.epitome.*` intrinsics (SME, atomics), and symbol operands.

Findings that shape the design:

- **The GPU descriptions have no semantics.** gfx1151 (RDNA 3.5), gfx950
  (CDNA4) and r600 are `asm_only` throughout: they say how instructions are
  written and encoded, and nothing about what they do. A GPU emulator needs
  bodies written first (from AMD's ISA documents), which is also what an AMD
  code generator needs.
- **x86's executable entries are not its decodable ones.** The 2,020 x86
  entries with bodies are instruction-selection entries marked `nodecode`;
  the disassembler reads XED's entries, which have none. `Cpu` therefore also
  tries the executable entries' own encodings. Where two such entries have
  the same bits this picks the first; the right fix is to give the selection
  entries decodable encodings or link them to XED's.
- **Register 31 on AArch64 is two registers.** `xzr` and `sp` share a number
  and differ by class; the stack pointer lives in the zero register's slot
  and non-`sp` classes read it as zero (`rt::State`).
- **`"zext"=N` on an instruction overrides the machine's rule** for how a
  narrow result sits in a register (RISC-V's `lbu` is zero-extended, `addw`
  sign-extended).

## The idea

A machine description (`crates/codegen/targets/<machine>/*.ll`) already says three
things about every instruction:

```llvm
define i64 @ADD(i64 "reg"="x" %n, i64 "reg"="x" %m)
    "enc"="0000000 m:5 n:5 000 d:5 0110011" "asm"="add {d}, {n}, {m}" {
  %r = add i64 %n, %m
  ret i64 %r
}
```

- `"enc"`: its bits. The assembler and the disassembler read this.
- `"asm"`: its text. The assembler and the disassembler read this.
- the body: **what it does**. Instruction selection reads this, as a pattern
  to match. Nothing executes it.

epitome-emu executes it. From one description Epitome then has a code
generator, an assembler, a disassembler *and* an emulator, and they cannot
disagree about what an instruction does, because they are one text.

The emulator is **generated, not hand-written**. For each target we build,
from its description:

1. a **decoder**, from the `"enc"` strings: bytes to (instruction, operand
   values);
2. an **executor** per instruction, from its body: (machine state, operand
   values) to new state and next program counter.

Nobody writes `fn add(...)`. Adding an instruction to a description adds it to
the emulator. Fixing an instruction's body fixes it in selection and in the
emulator together.

## What the description provides

Everything below is already parsed by `epitome-codegen` (`target.rs`,
`machine.rs`, `mir.rs`), and is reused, not re-read:

| Need | Where it comes from |
|---|---|
| Instruction bits and operand fields | `Instr::enc`, `Target::decode_candidates`, `mir::decode` |
| Operand kinds: register (and class), immediate, label, symbol, condition, enum | `Instr::operands`, `Kind` |
| Register files, widths, the zero register, the stack pointer | `Machine::{classes, files, zero, sp}` |
| How a 32-bit result sits in a 64-bit register | `Machine::narrow` (`Zero` or `Sign`) |
| Semantics | `Instr::func`, a `Function` in `Target::module` |
| Whether it touches memory | `Instr::memory` |
| Instruction length and alignment | `Machine::unit`, `Encoding` |

A **branch** is written as a conditional `br` to a block that does
`indirectbr ptr %dest`; the taken path is "the program counter becomes
`%dest`". A **label operand** decodes to a pc-relative offset
(`mir::disassemble` adds it to `pc`), so the executor binds it as `pc + offset`.
A **result** is the value returned, written to operand `d`. A **tied** operand
is read from `d`'s field.

## Three ways to run a description

They share the front end (decode, operand binding) and differ in how a body
becomes behaviour. We build them in this order, because each checks the next.

### 1. Interpreter (the reference)

Walk the body's IR with a small evaluator: integer `add/sub/mul/shl/...`,
`icmp`, `select`, `zext/sext/trunc`, `getelementptr`, `load`, `store`, `br`,
`indirectbr`, `ret`. Values are `u64` with a width taken from the IR type.
Slow (a hash lookup per operand, a block walk per instruction), but small,
obviously correct, and the oracle for the other two. It also tells us fast
which description bodies are not executable (see [Gaps](#gaps)).

### 2. Generated Rust (the product)

A generator (`epitome-emu-gen`, or a `build.rs`) reads a description and
writes a Rust module:

```rust
// generated from targets/riscv64: do not edit
pub fn decode(w: u32) -> Option<Inst> { /* decision tree on literal bits */ }

pub fn step(s: &mut State, m: &mut impl Mem) -> Result<(), Trap> {
    let w = m.fetch32(s.pc)?;
    match decode(w) {
        Some(Inst::ADD { d, n, m: rm }) => {
            let v = s.x[n].wrapping_add(s.x[rm]);
            s.set_x(d, v);
            s.pc += 4;
        }
        Some(Inst::BEQ { n, m: rm, dest }) => {
            s.pc = if s.x[n] == s.x[rm] { s.pc.wrapping_add(dest as u64) } else { s.pc + 4 };
        }
        ...
    }
}
```

Each IR instruction maps to one Rust expression (`add` to `wrapping_add`,
`icmp slt` to a signed compare, `load` to `m.read::<u64>(addr)?`). A body is
straight-line apart from its terminator, so it becomes straight-line Rust and
the Rust compiler does the register allocation and optimisation.

*Decoder.* Fields come from the `"enc"` text (`m:5 n:5 000 d:5 0110011`). The
literal bits give each instruction a mask and a value. The generator builds a
decision tree, splitting on the bit positions that separate the most
instructions (RISC-V: the major opcode, then `funct3`, then `funct7`),
rather than testing each mask in turn. Variable-length targets (x86, RISC-V
with C) decode a prefix first and then the length; `Target::decode_candidates`
already orders candidates by literal-bit count and is the model for this.

*Why generate Rust, not just IR for our own backend:* it works today, it is
debuggable, and the output is reviewable in a diff. Epitome compiling its own
emulator is attractive (see 3), but it should not be the first thing that
can break.

### 3. Block translation (later)

Translate a guest basic block to Epitome IR by *inlining the instruction
bodies* (they are already IR), run the optimiser, and compile it with
`epitome-codegen` for the host. This is dynamic binary translation with the
description as the translator's only input, and it is the one place where
Epitome's optimiser and code generator pay off inside the emulator: constant
operands fold, the zero register disappears, and flags dead at the block's
end are not computed. It needs a stable IR for guest state (a struct passed by
pointer) and a block cache. Only worth building once 1 and 2 agree on a large
program.

## Machine state

```text
State {
    pc:      u64,
    regs:    one array per register file (Machine::files), width from the class,
    zero:    Machine::zero    reads 0, writes dropped
    narrow:  Machine::narrow  a 32-bit result is sign- or zero-extended
    flags:   only for targets whose bodies say so (see Gaps)
}
Memory: sparse little-endian pages; a trait so a test can use a flat buffer
        and a system can add devices and an MMU.
```

Writes follow the description: a result of IR type `i32` into a 64-bit
register class is extended as `Machine::narrow` says (`Sign` on RV64: `ADDW`
sign-extends), not as the emulator likes.

## Where IR semantics and hardware differ

The body is IR, whose rules are not the hardware's. Each is decided once, in
the generator, and tested:

- **Shifts.** `shl i64 %n, %m` is poison for `%m >= 64`. RISC-V and
  AArch64 mask the amount. Poison permits any result, so the emulator masks
  to `bits - 1`; this is always a valid refinement of the IR.
- **Division.** `udiv`/`sdiv` by zero (and `INT_MIN / -1`) are undefined in
  IR but defined by the CPU (RISC-V: all ones, the dividend). We do not
  guess: a body that relies on it must say so (a `select` on the divisor, or
  an intrinsic); otherwise the emulator stops with `Error::DivideByZero`.
- **Flags and `undef`/`poison`.** An `undef` read is a choice; we pick zero
  deterministically, so runs repeat.
- **Alignment and traps.** Bodies say nothing; the memory trait does (strict
  or permissive), per target.

## Gaps

What the description cannot say, the emulator cannot do, and **says so**
(`Error::Unsupported { instr, what }`) rather than guess. We expect:

- Instructions with no body (`asm_only`: written from the architecture
  manual for the assembler only).
- Bodies that call intrinsics we have not implemented (`llvm.smax`,
  `llvm.ctpop`, floating point with rounding modes and NaN payloads, atomics).
- System state: CSRs, privilege levels, interrupts, page tables (`85-sysregs.ll`,
  `86-system.ll` on AArch64). Needs a system layer beside the user-mode one.
- Condition flags, where a description models them as implicit effects
  (`clobbers_flags`, `sets`) rather than values in a body. x86 needs the most
  here.
- Vector and scalable (SVE, RVV) state.

Counting the instructions of each target whose body the interpreter can run is
the first deliverable: it gives a measured list of description work, and it
improves the descriptions for selection too.

## Verification

Three checks, strongest last:

1. **Round trip:** assemble with `epitome-as`, run, compare registers with a
   hand-computed expectation. Cheap, per instruction.
2. **Interpreter vs generated:** run the same random programs on both and
   compare full state after each step (catches generator bugs).
3. **Against a reference machine, as a program:** run a test binary under
   `qemu-riscv64` (or hardware, via a native runner) and compare final state
   and memory. This catches errors in the descriptions themselves, which 1
   and 2 cannot, since both read the same bodies. Fair to use under the clean
   room rule: it is the behaviour of a tool as a program, not its source.

Also: run the epitome-compiled `core` and `std` test suites on the emulated
target, which exercises the code generator and the emulator against each
other.

## GPUs (`gfx1151`, later gfx950)

Same front end, different machine. A wave (32 lanes on RDNA3.5, 64 on CDNA)
has one program counter and scalar state (SGPRs, `SCC`, `VCC`, `EXEC`), and
per-lane vector state (VGPRs). A vector instruction's body describes one lane;
the executor wraps it in a loop over lanes whose `EXEC` bit is set. Divergence
is `EXEC` manipulation, as in the hardware. Memory splits into global, LDS,
and scratch with lane-wise addresses. Matrix instructions (WMMA on gfx11,
MFMA on CDNA, including the scaled MXFP4 forms) are bodies over vectors; where
a description gives only a name, the emulator needs them added to the
description first, which is also what a code generator needs.

An emulated GPU lets us run and check kernels the code generator produces
without the hardware, which is the reason to want this for the AMD work.

## Milestones

1. `Memory`, `Error`, interpreter for RV64I (`ADD`...`SD`, branches, `JAL`),
   test: assemble and run a loop (sum, fibonacci). Report unsupported
   instruction counts for riscv64, aarch64, x86_64.
2. Generator for RV64I's decoder and executors; interpreter-vs-generated
   differential test; `M`, `A`, `Zbb`, `F/D`.
3. Run `epitome-rustc` output for a small `no_std` program on emulated RV64.
4. AArch64 and x86-64 (flags, variable length).
5. gfx1151: scalar and vector ALU, memory, `EXEC`; run a trivial kernel.
6. Block translation through Epitome's own backend.

## Open questions

- Generator output: one big `match` (simple, huge compile time for x86's tens
  of thousands of entries) or a table of function pointers by decoded index.
  Probably the second for x86.
- Where flags live for x86 and AArch64: derive from bodies that return them,
  or add explicit flag semantics to the descriptions.
- Whether `Memory` is a trait with an inlined fast path for the common flat
  case, since every load and store goes through it.
- Determinism for `undef`/`poison`: zero always, or a seeded choice to find
  descriptions that depend on it.


## MI355X (gfx950): bodies from AMD's pseudocode

Phase 1 of giving the gfx950 description bodies is done for the scalar
encodings: SOP1, SOP2, SOPC, SOPK and SOPP.

**Where the semantics come from.** `amdgpu_isa_cdna4.xml` has only a line of
prose per instruction. AMD's CDNA4 ISA reference (the PDF) has operational
pseudocode for 1,185 of the 1,240 instructions. `pseudocode_gfx950.py` reads it
from `pdftotext -layout` output; `sem_gfx950.py` parses it (sized literals
`1'0U`, casts `64'U(x)`, `.u32` reinterpretation, bit slices, `if`/`for`/`break`)
and writes a **pure function** per instruction, in the style of the CPU
descriptions: operands arrive as values, fetched beforehand, and the body returns
what it computes.

```llvm
define { i32, i1 } @S_ADD_U32.sem(i32 %S0_u32, i32 %S1_u32) {   ; returns D0, SCC
  %t1 = zext i32 %S0_u32 to i64  ...  ret { i32, i1 } %r
}
define void @S_ADD_U32.SOP2(i32 "enum"="e0" %sdst, ...) "enc"=... "asm"=... "asmonly"
    "sem"="S_ADD_U32.sem" "in"="ssrc0 ssrc1" "out"="sdst scc" { ret void }
```

The entry says where each parameter is fetched from (`"in"`, in order: an operand
field, `lit` for a literal, or a state: `scc pc exec vcc m0`) and where each result
goes (`"out"`). One body serves every form of an instruction (the register and
literal variants differ only in `"in"`). A parameter's name says how it extends:
`S0_u32`, `S0_i64` (inline constants and literals are sign-extended to a signed
64-bit operand, zero-extended to an unsigned one, as the ISA says). Straight-line
code and `if`/`else` (if-converted to `select`) are plain SSA; only `for` loops
use allocas.

The entries stay `"asmonly"`: the loader reads an entry with a register class
result as a selection pattern, and these operands are enum-named fields. The pure
bodies are what a selector would build patterns from, once the s and v register
classes exist.

**Emulation.** `epitome-emu-gen` (`Flavor::Gfx`, `instr_sem`) turns an entry with a
`"sem"` into a Rust executor: it fetches the `in` values (`Wave::ssrc32/64`, the
wave's state, the literal), runs the body, and writes the returned struct to the
`out` destinations (`sdst32/64`, `setsreg`). The generated `lookup` is by
instruction index, so a hash of the instruction names is checked when a `Gpu` is
made. Tests assemble programs with the gfx950 description and run them
(`tests/gfx950_scalar.rs`): a loop, `s_and_saveexec_b64` / `s_getpc_b64` /
`s_cbranch_execz`, 32- and 64-bit ALU, carry and overflow in SCC.

369 of the 515 scalar entries (137 instructions) have bodies. Left out, with reasons: SMEM
(the generated entries encode the offset as a constant and 69 failed to
generate), hardware registers (`WAVE_MODE`, `HW_REGISTERS`: `s_getreg`,
`s_setreg`), fork stacks (`s_cbranch_*_fork`), `s_nop`/`s_sleep`-style
no-ops, and the 13 `.label` forms, which exist only for the assembler.

### The kernel runs

`tests/gfx950_hello.rs` takes `kernels/hello` (Rust) through nightly rustc to gfx950
assembly, assembles it with Epitome and the gfx950 description (byte for byte what
`llvm-mc` makes), disassembles it, and **runs it** on a generated 64-lane wave: 12
instructions, and the output buffer holds `Hello, world!\n`. What it needed:

- **Lane-wise bodies.** A vector instruction's `@NAME.sem` is the function of one lane's
  values; the entry says `"lanes"="1"` and the executor runs it for each lane EXEC has
  on. A compare returns one bit (`D0.u64[laneId] = ...`), and the executor gathers the bits
  into the mask it writes to VCC (or a field's SGPR pair). VGPR operands (`vsrc1`, `vdst`,
  `addr`, `data`) are fetched and written per lane; `src0` is the 9-bit source that is a
  scalar operand or a VGPR.
- **Address modes are fetched, not computed in the body.** `CalcGlobalAddr(...)` is the
  parameter `ADDR_u64`; the entry's `"in"` says `gaddr`, which the executor makes from the
  entry's operands (a 64-bit VGPR pair, or an SGPR pair plus a 32-bit VGPR, plus the signed
  offset). Scalar loads likewise (`smem_addr`). A load or store in the body is a plain `load`
  or `store` through that address.
- **Wave state:** 256 VGPRs of 64 lanes, `halted` (`s_endpgm`'s result is the state `halt`),
  `Gpu::launch` (EXEC for the lanes, v0 = lane id, the kernel-argument pointer in `s[4:5]`).
- **Entries the generator cannot learn** (`hand_gfx950.py`): the immediate-offset form of
  scalar loads (SMEM's IMM bit selects a register or a 21-bit offset; the generator only
  learns the register form), and `s_waitcnt` as a number.
- The test does what a linker does: it resolves the two `symbol@rel32@lo/hi` literals of
  the address computation to numbers, and writes `s_waitcnt vmcnt(0) lgkmcnt(0)` as 112.
  The description does not take a relocation as an operand.

The pipeline is: `gen_gfx950.py` (from the XML and llvm-mc) -> `hand_gfx950.py` ->
`sem_gfx950.py` (from the PDF) -> `epitome-emu-gen` (Rust). Each step can be run again.

### llvm-mc crashes

The generator disassembles millions of probes. **llvm-mc segfaults on some of them**,
deterministically: 58 distinct inputs in a full run (LLVM 20.1.2; 18.1.3 too), shapes
including a VOP1 word followed by a 32-bit literal, and a VOP3 word. The evidence is
kept in `crates/codegen/targets/gfx950/llvm-mc-crashes/` (reproducers, the command, the
version, the stack-dump head, and whether it crashed again: 58 of 58).

It mattered: the generator read a crash as "invalid", so a crashed batch made every
word after it look invalid, including unrelated scalar operand values. The first full run
excluded `s1`, `s20` ... from `S_ADD_U32`. The generator now splits a crashed batch down to
the line, logs the line, and answers the others from their own runs; the same entry has
no such exclusions. (The first guess, that the machine was loaded, was wrong.)

### Still open

- **Not generated:** scaled MFMA (`VOP3PX2`), the `F8F6F4` MFMAs (their tuples are shorter for
  the narrower formats), DPP and SDWA.
- **Matrix instructions are described, not translated:** see "The matrix unit" below. The sparse
  SMFMAC forms and `v_mfma_f64_4x4x4_4b_f64` assemble, disassemble and decode, but do not run;
  `cbsz`, `abid` and `blgp` other than 0 are refused.
- **Bodies not translated:** floating point, 16-bit results into VGPRs, values wider
  than 64 bits (x3 and x4 loads), cross-lane operations (`laneId`), and the hardware
  registers. Counted by reason by `sem_gfx950.py` and `epitome-emu-gen`.
- **The description is not for selection yet** (no register classes for s and v, no ABI):
  see the selection notes; the pure bodies are what its patterns would come from.

### The matrix unit

`mfma_gfx950.py` writes 200 entries for 64 instructions: each in a `v` and an `a` register form (the
one bit, `acc_cd`, belongs to neither the destination nor `src2`, so the assembler's round trip
needs separate entries), and the dense ones also with the constant 0 as the accumulator. It does
not learn them from llvm-mc as the other generator does: that took five minutes and made 8 entries
(llvm-mc crashes on much of what it was given: 2,080 batches). They come from the XML (name, opcode,
operand sizes) and `crates/emu/tests/gfx950_mfma.rs` checks every one against llvm-mc: bytes, and the
disassembly back.

Running them is `crates/emu/src/mfma.rs`, by shape from the instruction's name, not from a pure body: a
matrix multiply across 64 lanes is not a function of one lane's values. It states the register
layout (which lane and register holds which element of A, B and C/D), the number formats (f16, bf16,
f32, f64, i8, OCP fp8 and bf8), and does the arithmetic in `f64` rounded once. `epitome-emu-gen` emits a
call per entry. `crates/emu/tests/gfx950_mfma_run.rs` runs 20 shapes in four forms each against a plain
matrix multiply, with values whose sums are exact.

**What this does not establish:** the layout tables are AMD's as I know them, and the test restates
them: it checks the arithmetic, formats and plumbing, not the layout against hardware. The
summation order (and so the last bit of a long inexact sum) may differ from silicon.

### Kernels in a host program

`epitome-rustc` can put code for two machines in one program: a function marked
`#[epitome::target("gfx950")]` is a kernel for the MI355X, and the host (x86-64, say) calls it like
any function. The kernel is an `asm!` (no operands yet): the compiler assembles its text with the
gfx950 description (`device::gfx950_image`) into an image the host carries, and the call becomes
`__epitome_launch`, which for this machine forwards to `epitome_launch_gfx950` in
`libepitome_emu_launch` (the `emu-launch` crate, a shared library built from `epitome-emu`, with
the description built in: `Target::gfx950()`). A launch loads the image, puts the arguments in the
kernel argument segment (a word each, three for a slice: its address in the machine's memory, its
length, its element size; slices are copied in, and a `&mut` one back), runs one wave of 64 lanes
(`v0` the lane's number, `s[4:5]` the argument segment) to its `s_endpgm`, and returns.

`tests/kernels/gfx950_kernels.rs` is a host program with three kernels: one writes `lane² + 1`, one
`lane·k + 7` for the lanes below `n`, and one multiplies 16×16 half-float matrices with
`v_mfma_f32_16x16x16_f16`; the host checks the product against its own loops (exactly) and prints.

The `asm!` binds a kernel's parameters as operands: `in(sgpr64) p.as_mut_ptr()` (a slice's address
in the machine's memory), `in(sgpr32) p.len()`, `in(sgpr32) n` (a number), and `const`; the compiler
loads each from the argument segment into scalar registers from `s16` up, in a prologue it writes,
and the template names them `{name}`, `{0}` or `{}`. The launch's own values are `{block_id_x}`
(`_y`, `_z`; registers `s6` to `s8`), `{grid_dim_x}` (the grid's size in blocks) and `{block_dim_x}`
(a block's, in threads), each loaded into a register of its own. `s0` to `s3` and `s9` to `s15` are the
kernel's own; `s[4:5]` is the argument segment's address; `v0` is the work-item's id in its block,
packed as gfx90a and later have it (x in bits 0 to 9, y in 10 to 19, z in 20 to 29).

#### Launching

`epitome_gpu::launch!(kernel(args..), grid = G, block = B)` calls the kernel on a grid of `G` blocks
of `B` threads (a number, or two or three in a tuple or array), as HIP's `kernel<<<G, B>>>(args..)`
does; a plain call is one block of 64 threads. `epitome_gpu` is the launch runtime the compiler adds
to a program with gfx950 kernels (`runtime/gfx950.rs`): `launch!` sets the shape through
`epitome_gpu_set_config` in `libepitome_emu_launch`, which the next kernel call takes (and forgets).
The emulator plays the command processor: for each block, in order, `ceil(threads / 64)` waves of 64
lanes (the last partial: EXEC), each to its `s_endpgm` before the next. A wave starts as the
hardware's does (`s[4:5]` the argument segment, `s6` to `s8` the block's id, `v0` the packed
work-item id), and the segment holds, after the arguments' words, six more: the grid's size in blocks
and the block's size in threads. The call returns when every wave has run.

What this is not: the waves of a block do not run together, so `s_barrier` and LDS (`ds_*`) are not
emulated (a kernel that uses them stops with an error), nor is dynamic shared memory
(`shared = n`); there is one stream, and a launch is synchronous. Each launch copies its slices into
the machine's memory and back; for data that should stay, there are device buffers (below).

Not done: Rust in a gfx950 kernel (that needs instruction selection from Epitome IR, and the
description has no register classes or ABI for it); `out` operands and vector-register operands; one
wave at a time (no LDS or barriers); kernels with a result; gfx950 and riscv64
kernels in one program (one launch runtime per program).

#### Device buffers

`epitome_gpu::DeviceBuf<T>` is a buffer in the emulated machine's memory that stays there from one
launch to the next (`new(len)` zeroed, `from_slice`, `upload`, `download`, `addr`). A kernel takes the
address as a `u64` parameter and `in(sgpr64)` of it; the machine's memory is kept between launches (the
image is rewritten, and the decoded instructions forgotten, only when it changes), so weights are
uploaded once. They come from `epitome_gpu_alloc`, `epitome_gpu_write` and `epitome_gpu_read` of
`libepitome_emu_launch`, a bump allocator from 4 GiB up; buffers are never freed.

#### The vector float unit (`valu.rs`)

AMD's pseudocode for `v_add_f32`, `v_exp_f32`, `v_fma_f32` and the like is floating point, which
`sem_gfx950.py` does not read, so these entries had encodings and no meaning. `valu.rs` gives them one
by name, as `mfma.rs` does for the matrix unit: `generate::instr_valu` finds from the entry's operands
(`vdst`, `src0`, `src1` or `vsrc1`, `src2`, a literal, `mods`) where each value is and writes an executor
that calls `valu::run`. About 120 entries: add, sub, mul, max, min, fma, fmac, fmaak, fmamk, med3,
cndmask, exp, log, rcp, rsq, sqrt, floor, ceil, trunc, fract, rndne, the integer conversions, the sixteen
`v_cmp_*_f32` conditions, and some integer ops (`v_bfi_b32`, `v_mad_u32_u24`, `v_mul_lo_u32`,
`v_lshl_add_u32`, `v_add3_u32`, `v_lshl_or_b32`), in the short and the VOP3 forms (source modifiers
`-` and `||`, `clamp`, `mul:`/`div:` are done). `crates/emu/tests/gfx950_valu.rs` checks them against Rust's
arithmetic. Also: the memory is kept in pages copied whole, the decoded instructions can be cached
(`Gpu::cache_decoding`: a kernel's loop is decoded once), and `v_mfma_f32_16x16x4_f32` has a fast path.

#### The vector unit on 64-bit values (`valu64.rs`)

The same for 64-bit values, 234 entries: double-precision arithmetic, rounding, conversions, `ldexp`
and `frexp`, the helpers of a division and `v_trig_preop_f64`; the comparisons of doubles and integers,
with the `v_cmpx_*` that write EXEC, and `v_cmp_class_f64`; shifts, `v_lshl_add_u64`, `v_mad_u64_u32` and
`v_mad_i64_i32`; and the operations on two singles (`v_pk_fma_f32`, ..). `mul:` and `div:` do nothing on a
double, as the hardware has it where denormals are kept (`valu.rs` does apply them to singles).

AMD's pseudocode was checked for each, and is followed but for the division helpers, where it cannot be
right as printed: `v_div_scale_f64` scales a divisor near the largest number up by 2^128, which makes it
an infinity; `v_div_fmas_f64` scales back by 2^64, which undoes no scaling; and the overflow case of
`v_div_fixup_f64` has a condition that cannot hold. `crates/emu/tests/gfx950_valu64.rs` runs the sequence
llc writes for a division and wants the nearest quotient for 64,000 pairs, of all exponents.

#### Gaps in the gfx950 description met on the way (not fixed)

Each is a place where the description or the assembler does not take what AMD's tools do:

- `v_readlane_b32`, `v_readfirstlane_b32`, `v_writelane_b32` (and other VGPR-only sources): the
  source enum lists each VGPR twice (as 0..255 and as 256..511) and the entry's guard wants the
  second, so no spelling assembles; and they have no body. Reductions across lanes therefore go
  through memory (`crates/distilbert-gpu/gen_kernels.py`).
- `s_waitcnt vmcnt(0) lgkmcnt(0)` is not accepted (the number is: `s_waitcnt 0`).
- `v_cndmask_b32_e32`'s first source cannot be an SGPR (real hardware allows one); an `offset:0` on
  a `global_*` is rejected (leave it out); a literal equal to an inline constant (`0x3f800000`) is
  rejected (write `1.0`); VOP2 forms need their `_e32` suffix (`v_fmac_f32_e32`).
- `s_load_dwordx4`, `x8`, `x16` and `global_load_dwordx4`, `global_store_dwordx4` assemble but have no
  executor (the generator does not do integers wider than 64 bits); `x2` and `dword` do.
- Not run: LDS (`ds_*`), `s_barrier` as a barrier, DPP, SDWA, the 16-bit and 64-bit float vector ops,
  `v_cmpx_*`.

