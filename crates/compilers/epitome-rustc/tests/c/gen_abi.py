#!/usr/bin/env python3
"""Writes the tests of the C calling convention: `abi.c` and `abi.rs`, every scalar
type, structs and unions of them, and 16-byte vectors; and `abi_vec.*`,
vectors of 4, 8 and 32 bytes.

For each type `T`, Rust calls the C function `c_T` with ten values of `T`
(more than there are registers) between an `int` and a `double`, and C
calls the Rust function `r_T` likewise. Each callee copies what it got to a
buffer and returns one of them, and Rust prints the bytes that are part of
the type (not its padding). `c_vs_rustc.rs` compares what is printed with
rustc's.

The vectors of other sizes are compared with `abi_vec.out` (what a callee
that got every value prints) instead: rustc 1.99.1 does not pass 8-byte
ones as C does once the registers run out, and does not compile a C call
with 32-byte ones without AVX. (32-byte ones go in memory here, as C
without AVX has them.)

Run it again after changing it: `python3 gen_abi.py`. Names given as
arguments limit it to those types, to find which one fails.
"""

import pathlib
import struct as struct_pack
import sys

# Rust's name: (C's name, size).
SCALARS = {
    "bool": ("_Bool", 1),
    "i8": ("int8_t", 1),
    "u8": ("uint8_t", 1),
    "i16": ("int16_t", 2),
    "u16": ("uint16_t", 2),
    "i32": ("int32_t", 4),
    "u32": ("uint32_t", 4),
    "i64": ("int64_t", 8),
    "u64": ("uint64_t", 8),
    "i128": ("__int128", 16),
    "u128": ("unsigned __int128", 16),
    "isize": ("intptr_t", 8),
    "usize": ("uintptr_t", 8),
    "f16": ("_Float16", 2),
    "f32": ("float", 4),
    "f64": ("double", 8),
    "char": ("uint32_t", 4),
    "*const u8": ("const uint8_t *", 8),
}
# (`f128` is not done: lowering rejects it across a C call.)

VALUES = 10


def scalar_name(t):
    return "ptr" if t.startswith("*") else t


class Type:
    def __init__(self, name, c_decl, rust_decl, rust, c, size, ranges, kind=None):
        self.name, self.c_decl, self.rust_decl = name, c_decl, rust_decl
        self.rust, self.c, self.size, self.ranges, self.kind = rust, c, size, ranges, kind


def layout(fields):
    """The offsets of `fields` (types, with array counts) in a C struct, and its size."""
    at, align, offsets = 0, 1, []
    for t, n in fields:
        size = SCALARS[t][1]
        align = max(align, size)
        at = (at + size - 1) // size * size
        for _ in range(n):
            offsets.append((at, size))
            at += size
    return offsets, (at + align - 1) // align * align


def struct(fields, union=False):
    fields = [f if isinstance(f, tuple) else (f, 1) for f in fields]
    name = ("U_" if union else "S_") + "_".join(scalar_name(t) + (f"x{n}" if n > 1 else "") for t, n in fields)
    if union:
        size = max(SCALARS[t][1] * n for t, n in fields)
        ranges = [(0, size)]
    else:
        ranges, size = layout(fields)
    letters = "abcdefgh"
    c = "".join(f" {SCALARS[t][0]} {letters[i]}{f'[{n}]' if n > 1 else ''};" for i, (t, n) in enumerate(fields))
    r = ", ".join(f"{letters[i]}: {f'[{t}; {n}]' if n > 1 else t}" for i, (t, n) in enumerate(fields))
    word = "union" if union else "struct"
    return Type(name, f"typedef {word} {{{c} }} {name};", f"#[repr(C)]\n#[derive(Clone, Copy)]\npub {word} {name} {{ {r} }}", name, name, size, ranges)


def vector(elem, bytes_):
    lanes = bytes_ // SCALARS[elem][1]
    name = f"V{lanes}_{elem}"
    c = f"typedef {SCALARS[elem][0]} {name} __attribute__((vector_size({bytes_})));"
    r = f"#[repr(simd)]\n#[derive(Clone, Copy)]\npub struct {name}([{elem}; {lanes}]);"
    return Type(name, c, r, name, name, bytes_, [(0, bytes_)])


def wrapped(v):
    name = f"W_{v.name}"
    return Type(name, f"typedef struct {{ {v.c} v; }} {name};", f"#[repr(C)]\n#[derive(Clone, Copy)]\npub struct {name} {{ v: {v.rust} }}", name, name, v.size, v.ranges)


def types():
    out = []
    for t, (c, size) in SCALARS.items():
        out.append(Type(scalar_name(t), "", "", t, c, size, [(0, size)], kind=t))
    # One to four of one type.
    for t in ["i8", "i16", "i32", "i64", "f16", "f32", "f64"]:
        for n in range(1, 5):
            out.append(struct([t] * n))
    # Mixtures, which share an eightbyte or do not.
    for fields in [
        ["f16", "f32"], ["f32", "f16"], ["f16", "f16", "f32"], ["f16", "i16"], ["f16", "i32"], ["i8", "f16"],
        ["f32", "i32"], ["i32", "f32"], ["f64", "i64"], ["i64", "f64"], ["f64", "f32"], ["f32", "f64"],
        ["i8", "i64"], ["i64", "i8"], ["i32", "i64", "i32"], ["i8", "i128"], ["i128"], ["bool", "f32"],
    ]:
        out.append(struct(fields))
    # Arrays, some too large for registers.
    for t, n in [("i8", 3), ("i8", 17), ("f16", 3), ("f16", 5), ("f16", 8), ("f16", 9), ("f32", 3), ("f32", 5), ("f64", 3), ("i64", 4)]:
        out.append(struct([(t, n)]))
    out.append(struct(["f32", "i32"], union=True))
    out.append(struct(["f64", ("f16", 4)], union=True))
    vectors = []
    for t in ["i8", "i16", "i32", "i64", "f16", "f32", "f64"]:
        for bytes_ in [8, 16]:
            if bytes_ // SCALARS[t][1] >= 2:
                vectors.append(vector(t, bytes_))
    out += vectors
    out += [wrapped(v) for v in vectors if v.size == 16]
    return out


def value(t, k):
    """A Rust expression for the `k`th value of `t`."""
    if t.kind == "bool":
        return "true" if k % 2 == 0 else "false"
    if t.kind == "char":
        return f"'\\u{{{0x4e00 + k:x}}}'"
    # (Distinct bytes; a `bool` in a struct gets 0 or 1.)
    bytes_ = [(k * 23 + j * 3 + 1) % 120 for j in range(t.size)]
    if t.name.startswith("S_bool"):
        bytes_[0] = k % 2
    return f"unsafe {{ std::mem::transmute::<[u8; {t.size}], {t.rust}>({bytes_}) }}"


def generate(stem, chosen, variadic=True):
    c = ["// Written by gen_abi.py: change that, not this.", "#include <stdarg.h>", "#include <stdint.h>", "#include <string.h>", ""]
    r = [
        "// Written by gen_abi.py: change that, not this.",
        "//@ x86-64 only",
        "#![feature(f16, repr_simd, simd_ffi)]",
        "#![allow(non_camel_case_types, improper_ctypes, improper_ctypes_definitions, dead_code, unused_features)]",
        "",
        "use std::hint::black_box;",
        "",
        "/// Prints the bytes of each value in `out` that are part of its type,",
        "/// then the `int` and the `double` after them.",
        "fn show(name: &str, size: usize, ranges: &[(usize, usize)], out: &[u8]) {",
        "    print!(\"{name}:\");",
        "    for value in out[..11 * size].chunks(size) {",
        "        print!(\" \");",
        "        for &(at, n) in ranges {",
        "            for b in &value[at..at + n] {",
        "                print!(\"{b:02x}\");",
        "            }",
        "        }",
        "    }",
        "    println!(\" | {:?}\", &out[11 * size..11 * size + 12]);",
        "}",
        "",
    ]
    extern, main = [], []
    for t in chosen:
        n, s = t.name, t.size
        c_params = ", ".join([f"{t.c} a0", "double x"] + [f"{t.c} a{k}" for k in range(1, VALUES)])
        r_params = ", ".join([f"a0: {t.rust}", "x: f64"] + [f"a{k}: {t.rust}" for k in range(1, VALUES)])
        args = lambda v: ", ".join([v(0), "1.5"] + [v(k) for k in range(1, VALUES)])
        c.append(t.c_decl)
        c.append(f"{t.c} c_{n}(unsigned char *out, int i, {c_params}) {{")
        c += [f"    memcpy(out + {k * s}, &a{k}, {s});" for k in range(VALUES)]
        c += [f"    memcpy(out + {11 * s}, &i, 4);", f"    memcpy(out + {11 * s + 4}, &x, 8);", "    return a9;", "}"]
        c.append(f"{t.c} r_{n}(unsigned char *out, int i, {c_params});")
        c.append(f"void call_{n}({t.c} const *v, unsigned char *out) {{")
        c.append(f"    {t.c} got = r_{n}(out, 3, {args(lambda k: f'v[{k}]')});")
        c += [f"    memcpy(out + {10 * s}, &got, {s});", "}", ""]

        if t.rust_decl:
            r.append(t.rust_decl)
        r.append("#[unsafe(no_mangle)]")
        r.append(f"pub unsafe extern \"C\" fn r_{n}(out: *mut u8, i: i32, {r_params}) -> {t.rust} {{")
        r.append("    unsafe {")
        r += [f"        std::ptr::copy_nonoverlapping((&raw const a{k}).cast::<u8>(), out.add({k * s}), {s});" for k in range(VALUES)]
        r += [f"        out.add({11 * s}).cast::<i32>().write_unaligned(i);", f"        out.add({11 * s + 4}).cast::<f64>().write_unaligned(x);", "    }", "    a9", "}", ""]

        extern.append(f"    fn c_{n}(out: *mut u8, i: i32, {r_params}) -> {t.rust};")
        extern.append(f"    fn call_{n}(v: *const {t.rust}, out: *mut u8);")
        main.append(f"fn test_{n}() {{")
        main.append(f"    let v: [{t.rust}; {VALUES}] = black_box([")
        main += [f"        {value(t, k)}," for k in range(VALUES)]
        main.append("    ]);")
        main.append(f"    let mut out = [0u8; {11 * s + 12}];")
        main.append("    unsafe {")
        main.append(f"        let got = c_{n}(out.as_mut_ptr(), 7, {args(lambda k: f'v[{k}]')});")
        main.append(f"        std::ptr::copy_nonoverlapping((&raw const got).cast::<u8>(), out.as_mut_ptr().add({10 * s}), {s});")
        main.append("    }")
        main.append(f"    show(\"c_{n}\", {s}, &{t.ranges}, &out);")
        main.append(f"    let mut out = [0u8; {11 * s + 12}];")
        main.append(f"    unsafe {{ call_{n}(v.as_ptr(), out.as_mut_ptr()) }};")
        main.append(f"    show(\"r_{n}\", {s}, &{t.ranges}, &out);")
        main.append("}")
        main.append("")

    # A variadic function, with more of each kind than there are registers.
    if variadic:
        c += [
            "void c_variadic(unsigned char *out, int n, ...) {",
            "    va_list ap;",
            "    va_start(ap, n);",
            "    for (int k = 0; k < n; k++) {",
            "        int a = va_arg(ap, int);",
            "        double b = va_arg(ap, double);",
            "        int64_t c = va_arg(ap, int64_t);",
            "        memcpy(out + 24 * k, &a, 4);",
            "        memcpy(out + 24 * k + 8, &b, 8);",
            "        memcpy(out + 24 * k + 16, &c, 8);",
            "    }",
            "    va_end(ap);",
            "}",
        ]
        extern.append("    fn c_variadic(out: *mut u8, n: i32, ...);")
        varargs = ", ".join(f"black_box({k}i32), black_box({k}.5f64), black_box({k}000000000i64)" for k in range(VALUES))
        main += ["fn test_variadic() {", f"    let mut out = [0u8; {24 * VALUES}];", f"    unsafe {{ c_variadic(out.as_mut_ptr(), {VALUES}, {varargs}) }};", "    println!(\"variadic: {out:?}\");", "}", ""]

    r += [f"#[link(name = \"c{stem}\", kind = \"static\")]", "unsafe extern \"C\" {"] + extern + ["}", ""] + main
    r.append("fn main() {")
    r += [f"    test_{t.name}();" for t in chosen]
    r += (["    test_variadic();"] if variadic else []) + ["}"]
    (HERE / f"{stem}.c").write_text("\n".join(c) + "\n")
    (HERE / f"{stem}.rs").write_text("\n".join(r) + "\n")


def expected(chosen):
    """What `chosen`'s program prints if every value arrives."""
    lines = []
    for t in chosen:
        values = ["".join(f"{(k * 23 + j * 3 + 1) % 120:02x}" for j in range(t.size)) for k in range(VALUES)]
        # `c_T` returns the last; `r_T` likewise, and C stores it.
        for prefix, i in [("c", 7), ("r", 3)]:
            tail = list(i.to_bytes(4, "little")) + list(struct_pack.pack("<d", 1.5))
            lines.append(f"{prefix}_{t.name}: {' '.join(values + [values[-1]])} | {tail}")
    return "".join(f"{line}\n" for line in lines)


HERE = pathlib.Path(__file__).parent
only = set(sys.argv[1:])
chosen = [t for t in types() if not only or t.name in only]
generate("abi", [t for t in chosen if t.size == 16 or not t.name.startswith("V")])
others = [vector(t, b) for b in [4, 8, 32] for t in ["i8", "i16", "i32", "i64", "f16", "f32", "f64"] if b // SCALARS[t][1] >= 2]
others = [t for t in others if not only or t.name in only]
generate("abi_vec", others, variadic=False)
(HERE / "abi_vec.out").write_text(expected(others))
