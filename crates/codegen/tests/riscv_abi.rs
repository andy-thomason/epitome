//! RISC-V's calling convention, against clang's: functions of made-up
//! types (integers, floating point, `__int128`, small and large structs,
//! named and variable arguments, every kind of result) in one C file and
//! calls of them in another. Each file is compiled by clang and by us (from
//! clang's IR), and the two are linked every way: the callee of one and the
//! caller of the other. Run on QEMU, every program must print what the one
//! of clang alone does.
//!
//! The functions are made by a fixed sequence, the same at each run, and
//! those that differ are named with their prototypes; `EPITOME_ABI_SEED`
//! (a number) makes others. `long double` and
//! `_Float16`, which the description does not have, are left out.
//!
//! Needs clang with its RISC-V back end, ld.lld and qemu-riscv64, and is
//! skipped without them.

use std::fmt::Write;
use std::path::{Path, PathBuf};
use std::process::Command;

use epitome_codegen::target::Target;
use epitome_codegen::{Options, compile};

/// How many functions.
const COUNT: usize = 400;

/// The types: C's name, and the scalars in it, each a member and its kind
/// (`i`nteger, `w`ide, `f`loat, `d`ouble).
const TYPES: &[(&str, &[(&str, char)])] = &[
    // Those a variable argument may have (not promoted to others)...
    ("int", &[("", 'i')]),
    ("unsigned", &[("", 'i')]),
    ("long", &[("", 'i')]),
    ("double", &[("", 'd')]),
    ("double", &[("", 'd')]),
    ("__int128", &[("", 'w')]),
    ("struct L1", &[(".a", 'i')]),
    ("struct L2", &[(".a", 'i'), (".b", 'i')]),
    ("struct L3", &[(".a", 'i'), (".b", 'i'), (".c", 'i')]),
    ("struct C3", &[(".a[0]", 'i'), (".a[1]", 'i'), (".a[2]", 'i')]),
    ("struct I3", &[(".a", 'i'), (".b", 'i'), (".c", 'i')]),
    ("struct W", &[(".a", 'w')]),
    ("struct A16", &[(".a", 'i'), (".b", 'i')]),
    ("struct D1", &[(".a", 'd')]),
    ("struct D2", &[(".a", 'd'), (".b", 'd')]),
    ("struct D3", &[(".a", 'd'), (".b", 'd'), (".c", 'd')]),
    ("struct F2", &[(".a", 'f'), (".b", 'f')]),
    ("struct DL", &[(".a", 'd'), (".b", 'i')]),
    ("struct IF", &[(".a", 'i'), (".b", 'f')]),
    // ... and the rest.
    ("float", &[("", 'f')]),
    ("float", &[("", 'f')]),
    ("signed char", &[("", 'i')]),
    ("unsigned char", &[("", 'i')]),
    ("short", &[("", 'i')]),
    ("unsigned short", &[("", 'i')]),
    ("_Bool", &[("", 'b')]),
];
const VARIABLE: usize = 19;

const HEADER: &str = "
typedef __builtin_va_list va_list;
struct L1 { long a; }; struct L2 { long a, b; }; struct L3 { long a, b, c; };
struct C3 { signed char a[3]; }; struct I3 { int a, b, c; };
struct W { __int128 a; }; struct A16 { _Alignas(16) long a; long b; };
struct D1 { double a; }; struct D2 { double a, b; }; struct D3 { double a, b, c; };
struct F2 { float a, b; }; struct DL { double a; long b; }; struct IF { int a; float b; };
extern unsigned long seen;
/* Values no compiler can see, as longs: what is narrower is cut from one. */
extern volatile long any[64];
static inline unsigned long mix(unsigned long h, unsigned long v) { h = (h ^ v) * 0x9e3779b97f4a7c15; return h ^ h >> 29; }
static inline unsigned long mix_i(unsigned long h, long v) { return mix(h, v); }
static inline unsigned long mix_b(unsigned long h, long v) { return mix(h, v); }
static inline unsigned long mix_w(unsigned long h, __int128 v) { return mix(mix(h, v), v >> 64); }
static inline unsigned long mix_f(unsigned long h, float v) { unsigned b; __builtin_memcpy(&b, &v, 4); return mix(h, b); }
static inline unsigned long mix_d(unsigned long h, double v) { unsigned long b; __builtin_memcpy(&b, &v, 8); return mix(h, b); }
";

/// The start of the program and what it prints with; always clang's.
const RUNTIME: &str = r#"
unsigned long seen;
volatile long any[64];
typedef unsigned long size_t;
void *memcpy(void *d, const void *s, size_t n) { for (size_t i = 0; i < n; i++) ((volatile char *)d)[i] = ((const char *)s)[i]; return d; }
void *memset(void *d, int c, size_t n) { for (size_t i = 0; i < n; i++) ((volatile char *)d)[i] = c; return d; }
void fill(void) { unsigned long h = 1; for (int i = 0; i < 64; i++) any[i] = h = h * 6364136223846793005 + 0x9e3779b97f4a7c15; }
void show(int k, unsigned long in, unsigned long out) {
  char line[48]; int n = 0;
  for (int i = 12; i >= 0; i -= 4) line[n++] = "0123456789abcdef"[k >> i & 15];
  line[n++] = ' ';
  for (int i = 60; i >= 0; i -= 4) line[n++] = "0123456789abcdef"[in >> i & 15];
  line[n++] = ' ';
  for (int i = 60; i >= 0; i -= 4) line[n++] = "0123456789abcdef"[out >> i & 15];
  line[n++] = '\n';
  register long a0 __asm__("a0") = 1; register char *a1 __asm__("a1") = line;
  register long a2 __asm__("a2") = n; register long a7 __asm__("a7") = 64;
  __asm__ volatile("ecall" : "+r"(a0) : "r"(a1), "r"(a2), "r"(a7) : "memory");
}
__asm__(".globl _start\n_start:\n  andi sp, sp, -16\n  call fill\n  call main\n  li a7, 93\n  ecall\n");
"#;

struct Random(u64);

impl Random {
    fn below(&mut self, n: usize) -> usize {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        ((self.0 >> 33) % n as u64) as usize
    }
}

/// A value of scalar kind `k`, as C writes it.
fn scalar(r: &mut Random, k: char) -> String {
    let any = format!("any[{}]", r.below(64));
    match k {
        'w' => format!("((__int128){any} << 64 | any[{}])", r.below(64)),
        'f' => format!("((float){any} / 3)"),
        'd' => format!("((double){any} / 3)"),
        _ => any,
    }
}

fn value(r: &mut Random, t: usize) -> String {
    let (name, parts) = TYPES[t];
    let values: Vec<String> = parts.iter().map(|&(_, k)| scalar(r, k)).collect();
    match name {
        "struct C3" => format!("(struct C3){{{{ {} }}}}", values.join(", ")),
        _ if name.starts_with("struct") => format!("({name}){{ {} }}", values.join(", ")),
        // (Cut from a long, not its bit compared with zero.)
        "_Bool" => format!("(_Bool)({} & 1)", values[0]),
        _ => format!("({name}){}", values[0]),
    }
}

/// The callees' file, the callers', and each function's prototype.
fn programs(seed: u64) -> (String, String, Vec<String>) {
    let mut r = Random(seed);
    let (mut callees, mut callers) = (HEADER.to_string(), HEADER.to_string());
    let mut protos = Vec::new();
    callers.push_str("void show(int, unsigned long, unsigned long);\n");
    let mut main = String::new();
    for k in 0..COUNT {
        let result = r.below(TYPES.len());
        let variadic = r.below(2) == 0;
        let named: Vec<usize> = (0..r.below(13) + usize::from(variadic)).map(|_| r.below(TYPES.len())).collect();
        let rest: Vec<usize> = if variadic { (0..r.below(10)).map(|_| r.below(VARIABLE)).collect() } else { vec![] };
        let ty = |t: usize| TYPES[t].0;
        let params: Vec<String> = named.iter().enumerate().map(|(i, &t)| format!("{} p{i}", ty(t))).collect();
        let mut list = params.join(", ");
        match (variadic, list.is_empty()) {
            (true, _) => list.push_str(", ..."),
            (_, true) => list.push_str("void"),
            _ => {}
        }
        let proto = format!("{} f{k}({list})", ty(result));
        let _ = writeln!(callers, "{proto};");
        let rest_names: Vec<&str> = rest.iter().map(|&t| ty(t)).collect();
        protos.push(format!("{proto} with ({})", rest_names.join(", ")));
        // The callee: everything it is passed, mixed into `seen`; the
        // variable arguments a second time, from a copy of the list.
        let _ = writeln!(callees, "{proto} {{\n  unsigned long h = {k};");
        // Some with a frame past an offset's reach, and some whose stack
        // pointer moves.
        let local = match r.below(4) {
            0 => "volatile long local[400]; local[399] = h; h = local[399];",
            1 => "volatile char local[(any[0] & 63) + 1]; local[any[0] & 63] = h; h += local[any[0] & 63];",
            _ => "",
        };
        let _ = writeln!(callees, "  {local}");
        // An int from inline assembly, which leaves more than one there.
        let from = r.below(64);
        let _ = writeln!(callees, "  int made; __asm__(\"mv %0, %1\" : \"=r\"(made) : \"r\"(any[{from}]));");
        let _ = writeln!(callees, "  h = mix_i(h, made);");
        let mixed = |out: &mut String, what: &str, t: usize| {
            for (member, kind) in TYPES[t].1 {
                let _ = writeln!(out, "  h = mix_{kind}(h, {what}{member});");
            }
        };
        for (i, &t) in named.iter().enumerate() {
            mixed(&mut callees, &format!("p{i}"), t);
        }
        if variadic {
            let last = named.len() - 1;
            let _ = writeln!(callees, "  va_list ap, again;\n  __builtin_va_start(ap, p{last});");
            let _ = writeln!(callees, "  __builtin_va_copy(again, ap);");
            for (list, tag) in [("ap", 'v'), ("again", 'w')] {
                for (i, &t) in rest.iter().enumerate() {
                    let _ = writeln!(callees, "  {} {tag}{i} = __builtin_va_arg({list}, {});", ty(t), ty(t));
                    mixed(&mut callees, &format!("{tag}{i}"), t);
                }
                let _ = writeln!(callees, "  __builtin_va_end({list});");
            }
        }
        let _ = writeln!(callees, "  seen = h;\n  return {};\n}}", value(&mut r, result));
        // The caller: what the callee saw, and its result.
        let args: Vec<String> = named.iter().chain(&rest).map(|&t| value(&mut r, t)).collect();
        let _ = writeln!(main, "  {{\n  {} r = f{k}({});\n  unsigned long h = 0;", ty(result), args.join(", "));
        mixed(&mut main, "r", result);
        let _ = writeln!(main, "  show({k}, seen, h);\n  }}");
    }
    let _ = writeln!(callers, "int main(void) {{\n{main}  return 0;\n}}");
    (callees, callers, protos)
}

fn run(cmd: &mut Command) -> Result<String, String> {
    let out = cmd.output().map_err(|e| format!("{cmd:?}: {e}"))?;
    if !out.status.success() {
        return Err(format!("{cmd:?} failed ({}):\n{}", out.status, String::from_utf8_lossy(&out.stderr)));
    }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

fn clang(opt: &str) -> Command {
    let mut c = Command::new("clang");
    c.args(["--target=riscv64-linux-gnu", "-march=rv64imafd", "-mabi=lp64d", "-mno-relax", "-ffreestanding"]);
    c.args(["-fno-pic", "-Wno-everything", opt]);
    c
}

/// `src` compiled by us, from clang's IR.
fn ours(t: &Target, src: &Path, opt: &str, stem: &Path) -> Result<PathBuf, String> {
    let ll = stem.with_extension("ll");
    run(clang(opt).args(["-S", "-emit-llvm"]).arg(src).arg("-o").arg(&ll))?;
    let mut m = epitome_ir::parse_module(&std::fs::read_to_string(&ll).unwrap()).map_err(|e| format!("{e:?}"))?;
    let compiled = compile(t, &mut m, &Options::default())?;
    std::fs::write(stem.with_extension("s"), &compiled.asm).unwrap();
    let o = stem.with_extension("o");
    std::fs::write(&o, compiled.object_file(t)?).unwrap();
    Ok(o)
}

#[test]
fn calls_agree_with_clang() {
    let has = |c: &str| Command::new(c).arg("--version").output().is_ok_and(|o| o.status.success());
    let targets = Command::new("clang").arg("-print-targets").output();
    let riscv = targets.is_ok_and(|o| String::from_utf8_lossy(&o.stdout).contains("riscv64"));
    if !(riscv && has("ld.lld") && has("qemu-riscv64")) {
        eprintln!("needs clang for RISC-V, ld.lld and qemu-riscv64; skipping");
        return;
    }
    let seed = std::env::var("EPITOME_ABI_SEED").ok().and_then(|s| s.parse().ok()).unwrap_or(1);
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let t = Target::load_path(root.join("targets/riscv64").to_str().unwrap()).unwrap();
    let tmp = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("riscv-abi");
    std::fs::create_dir_all(&tmp).unwrap();
    let (callees, callers, protos) = programs(seed);
    for (name, text) in [("callee", callees.as_str()), ("caller", callers.as_str()), ("runtime", RUNTIME)] {
        std::fs::write(tmp.join(format!("{name}.c")), text).unwrap();
    }
    let runtime = tmp.join("runtime.o");
    run(clang("-O1").arg("-fno-builtin").arg("-c").arg(tmp.join("runtime.c")).arg("-o").arg(&runtime)).unwrap();
    let mut failures = Vec::new();
    for opt in ["-O0", "-O2"] {
        let mut objects = Vec::new();
        for name in ["callee", "caller"] {
            let src = tmp.join(format!("{name}.c"));
            let theirs = tmp.join(format!("{name}{opt}.clang.o"));
            run(clang(opt).arg("-c").arg(&src).arg("-o").arg(&theirs)).unwrap();
            let ours = ours(&t, &src, opt, &tmp.join(format!("{name}{opt}"))).unwrap_or_else(|e| panic!("{name}: {e}"));
            objects.push([theirs, ours]);
        }
        let output = |callee: usize, caller: usize| {
            let exe = tmp.join(format!("run{opt}.{callee}{caller}"));
            run(Command::new("ld.lld").arg("-o").arg(&exe).args([&runtime, &objects[0][callee], &objects[1][caller]]))?;
            run(Command::new("qemu-riscv64").arg(&exe))
        };
        let want = output(0, 0).unwrap();
        assert_eq!(want.lines().count(), COUNT);
        for (callee, caller, what) in
            [(1, 0, "our callee, clang's caller"), (0, 1, "clang's callee, our caller"), (1, 1, "both ours")]
        {
            match output(callee, caller) {
                Ok(got) => {
                    let wrong: Vec<&String> = want
                        .lines()
                        .zip(got.lines())
                        .zip(&protos)
                        .filter(|((a, b), _)| a != b)
                        .map(|(_, p)| p)
                        .collect();
                    if !wrong.is_empty() || got.lines().count() != COUNT {
                        let shown: Vec<&str> = wrong.iter().take(8).map(|p| p.as_str()).collect();
                        failures.push(format!("{opt}, {what}: {} differ:\n  {}", wrong.len(), shown.join("\n  ")));
                    }
                }
                Err(e) => failures.push(format!("{opt}, {what}: {e}")),
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
