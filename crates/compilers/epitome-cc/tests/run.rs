//! Compile C programs with epitome-cc and with gcc, run both, and compare what
//! they print and how they exit. Skipped without gcc.

use std::path::PathBuf;
use std::process::Command;

fn gcc_ok() -> bool {
    Command::new("gcc").arg("--version").output().map(|o| o.status.success()).unwrap_or(false)
}

fn scratch(name: &str) -> PathBuf {
    let d = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("run");
    std::fs::create_dir_all(&d).unwrap();
    d.join(name)
}

struct Outcome {
    code: Option<i32>,
    stdout: String,
}

fn run(exe: &PathBuf) -> Outcome {
    let o = Command::new(exe).output().unwrap();
    Outcome { code: o.status.code(), stdout: String::from_utf8_lossy(&o.stdout).into_owned() }
}

/// Compile `src` both ways and compare. `Err` describes the difference.
fn compare(name: &str, src: &str) -> Result<(), String> {
    let c = scratch(&format!("{}.c", name));
    std::fs::write(&c, src).unwrap();
    let (ours, theirs) = (scratch(&format!("{}.ours", name)), scratch(&format!("{}.gcc", name)));
    let g = Command::new("gcc").args(["-w", "-O0", "-std=gnu17"]).arg(&c).arg("-o").arg(&theirs).arg("-lm").output().unwrap();
    if !g.status.success() {
        return Err(format!("gcc rejects the test: {}", String::from_utf8_lossy(&g.stderr)));
    }
    let e = Command::new(env!("CARGO_BIN_EXE_epitome-cc")).arg(&c).arg("-o").arg(&ours).output().unwrap();
    if !e.status.success() {
        return Err(format!("epitome-cc failed: {}", String::from_utf8_lossy(&e.stderr)));
    }
    let (a, b) = (run(&ours), run(&theirs));
    if a.code != b.code || a.stdout != b.stdout {
        return Err(format!("outputs differ\n  gcc:  exit {:?}, {:?}\n  ours: exit {:?}, {:?}", b.code, b.stdout, a.code, a.stdout));
    }
    Ok(())
}

fn check_all(cases: &[(&str, &str)]) {
    if !gcc_ok() {
        return;
    }
    let fails: Vec<String> = cases.iter().filter_map(|(n, s)| compare(n, s).err().map(|e| format!("[{}] {}", n, e))).collect();
    assert!(fails.is_empty(), "{} of {} programs differ:\n{}", fails.len(), cases.len(), fails.join("\n"));
}

#[test]
fn arithmetic_and_control_flow() {
    check_all(&[
        ("ret", "int main(void) { return 42; }"),
        ("arith", "int main(void) { int a = 7, b = 3; return a * b + a / b - a % b + (a << 2) + (a >> 1) + (a & b) + (a | b) + (a ^ b); }"),
        ("unsigned", "int main(void) { unsigned x = 4000000000u; unsigned y = x / 7; return (int)(y % 251) + (x > 100u) + (-1 < 1u); }"),
        ("long", "int main(void) { long a = 1L << 40; long long b = a * 3 + 5; return (int)((b >> 38) + (b % 1000)); }"),
        ("if", "int main(void) { int x = 5; if (x > 3) x = 10; else x = 20; if (x == 10) { x++; } return x; }"),
        ("while", "int main(void) { int i = 0, s = 0; while (i < 10) { s += i; i++; } return s; }"),
        ("for", "int main(void) { int s = 0; for (int i = 1; i <= 10; i++) s += i * i; return s % 256; }"),
        ("dowhile", "int main(void) { int i = 0; do { i += 3; } while (i < 20); return i; }"),
        ("break_continue", "int main(void) { int s = 0; for (int i = 0; i < 100; i++) { if (i % 2) continue; if (i > 20) break; s += i; } return s; }"),
        ("switch", "int f(int x) { switch (x) { case 1: return 10; case 2: case 3: return 20; default: return 99; } } int main(void) { return f(1) + f(3) + f(7); }"),
        ("switch_fall", "int main(void) { int s = 0; switch (2) { case 1: s += 1; case 2: s += 2; case 3: s += 4; break; case 4: s += 8; } return s; }"),
        ("goto", "int main(void) { int i = 0; loop: if (i < 5) { i++; goto loop; } return i; }"),
        ("ternary", "int main(void) { int a = 3, b = 9; return (a > b ? a : b) + (a < b ? 100 : 200); }"),
        ("logical", "int g; int t(int v) { g++; return v; } int main(void) { int r = t(0) && t(1); r += t(1) || t(1); return r * 10 + g; }"),
        ("comma", "int main(void) { int a = (1, 2, 3); int b; b = (a++, a * 2); return a + b; }"),
        ("compound_assign", "int main(void) { int x = 100; x += 5; x -= 3; x *= 2; x /= 4; x %= 30; x <<= 2; x >>= 1; x |= 1; x &= 0xff; x ^= 0x0f; return x; }"),
        ("incdec", "int main(void) { int a = 5; int b = a++ + ++a; int c = a-- - --a; return a * 100 + b * 10 + c; }"),
        ("char_short", "int main(void) { char c = 200; unsigned char u = 200; short s = 40000; unsigned short us = 40000; return (c < 0) + (u > 100) * 2 + (s < 0) * 4 + (us > 0) * 8; }"),
    ]);
}

#[test]
fn functions_and_pointers() {
    check_all(&[
        ("call", "int add(int a, int b) { return a + b; } int main(void) { return add(add(1, 2), add(3, 4)); }"),
        ("recursion", "int fib(int n) { return n < 2 ? n : fib(n - 1) + fib(n - 2); } int main(void) { return fib(15) % 256; }"),
        ("fwd", "int f(int); int main(void) { return f(5); } int f(int x) { return x * 3; }"),
        ("ptr", "int main(void) { int x = 5; int *p = &x; *p = 9; int **pp = &p; **pp += 1; return x; }"),
        ("array", "int main(void) { int a[5]; for (int i = 0; i < 5; i++) a[i] = i * i; int s = 0; for (int i = 0; i < 5; i++) s += a[i]; return s; }"),
        ("array_init", "int main(void) { int a[] = {1, 2, 3, 4, 5}; int b[3] = {7}; return a[4] + b[0] + b[2] + sizeof(a) / sizeof(a[0]); }"),
        ("ptr_arith", "int main(void) { int a[4] = {10, 20, 30, 40}; int *p = a; p += 2; return *p + p[1] + *(a + 1) + (int)(p - a); }"),
        ("string", "int main(void) { const char *s = \"hello\"; int n = 0; while (s[n]) n++; return n + s[1]; }"),
        ("char_array", "int main(void) { char s[] = \"abc\"; char t[8] = \"xy\"; return sizeof(s) * 10 + sizeof(t) + s[2] + t[1] + t[5]; }"),
        ("2d", "int main(void) { int m[3][4]; for (int i = 0; i < 3; i++) for (int j = 0; j < 4; j++) m[i][j] = i * 4 + j; return m[2][3] + m[1][1]; }"),
        ("funcptr", "int sq(int x) { return x * x; } int cube(int x) { return x * x * x; } int apply(int (*f)(int), int v) { return f(v); } int main(void) { int (*g)(int) = cube; return apply(sq, 7) + apply(g, 3); }"),
        ("swap", "void swap(int *a, int *b) { int t = *a; *a = *b; *b = t; } int main(void) { int x = 3, y = 8; swap(&x, &y); return x * 10 + y; }"),
        ("static_local", "int next(void) { static int n = 10; return n++; } int main(void) { next(); next(); return next(); }"),
        ("globals", "int g = 5; int arr[4] = {1, 2, 3}; const char *msg = \"hi\"; int main(void) { g += arr[2]; return g + msg[1]; }"),
        ("sizeof", "struct S { char c; int i; long l; }; int main(void) { return sizeof(char) + sizeof(short) * 2 + sizeof(int) * 3 + sizeof(long) * 4 + sizeof(void *) + sizeof(struct S); }"),
        ("enum", "enum Color { RED, GREEN = 5, BLUE }; int main(void) { enum Color c = BLUE; return c + GREEN + RED; }"),
        ("typedef", "typedef unsigned long ulong_t; typedef int (*binop)(int, int); int add(int a, int b) { return a + b; } int main(void) { binop f = add; ulong_t x = 40; return f((int)x, 2); }"),
    ]);
}

#[test]
fn structs_and_unions() {
    check_all(&[
        ("struct", "struct P { int x, y; }; int main(void) { struct P p; p.x = 3; p.y = 4; return p.x * p.y; }"),
        ("struct_ptr", "struct P { int x, y; }; int sum(struct P *p) { return p->x + p->y; } int main(void) { struct P p = {10, 20}; return sum(&p); }"),
        ("struct_assign", "struct P { int x, y; long z; }; int main(void) { struct P a = {1, 2, 3}, b; b = a; b.y = 9; return a.y + b.y + b.z; }"),
        ("nested", "struct In { int a; char b; }; struct Out { struct In i; int c[3]; }; int main(void) { struct Out o = {{1, 2}, {3, 4, 5}}; return o.i.a + o.i.b + o.c[2]; }"),
        ("designated", "struct S { int a, b, c; }; int main(void) { struct S s = {.c = 3, .a = 1}; int arr[5] = {[1] = 10, [3] = 30}; return s.a + s.b + s.c + arr[1] + arr[3]; }"),
        ("union", "union U { int i; unsigned char b[4]; }; int main(void) { union U u; u.i = 0x01020304; return u.b[0] + u.b[3]; }"),
        ("array_of_struct", "struct P { int x, y; }; int main(void) { struct P a[3] = {{1, 2}, {3, 4}, {5, 6}}; int s = 0; for (int i = 0; i < 3; i++) s += a[i].x * a[i].y; return s; }"),
        ("global_struct", "struct P { int x; const char *name; }; struct P table[] = {{1, \"one\"}, {2, \"two\"}}; int main(void) { return table[1].x + table[1].name[1]; }"),
        ("linked", "struct N { int v; struct N *next; }; int main(void) { struct N c = {3, 0}, b = {2, &c}, a = {1, &b}; int s = 0; for (struct N *p = &a; p; p = p->next) s = s * 10 + p->v; return s % 256; }"),
        ("bitfield", "struct B { unsigned a : 3, b : 5; int c : 4; }; int main(void) { struct B x = {5, 17, -3}; x.a += 1; return x.a + x.b + x.c + sizeof(x); }"),
        ("anon", "struct S { int tag; union { int i; char c; }; }; int main(void) { struct S s; s.tag = 1; s.i = 66; return s.c + s.tag; }"),
    ]);
}

#[test]
fn libc_and_output() {
    check_all(&[
        ("hello", "#include <stdio.h>\nint main(void) { printf(\"hello, world\\n\"); return 0; }"),
        ("printf_fmt", "#include <stdio.h>\nint main(void) { printf(\"%d %s %c %5.2f %lu %x\\n\", 42, \"str\", 'z', 3.14159, 123456789012UL, 255); return 0; }"),
        ("puts_strlen", "#include <stdio.h>\n#include <string.h>\nint main(void) { char buf[32]; strcpy(buf, \"abc\"); strcat(buf, \"def\"); puts(buf); return (int)strlen(buf); }"),
        ("malloc", "#include <stdlib.h>\n#include <stdio.h>\nint main(void) { int *p = malloc(10 * sizeof(int)); for (int i = 0; i < 10; i++) p[i] = i * 2; int s = 0; for (int i = 0; i < 10; i++) s += p[i]; printf(\"%d\\n\", s); free(p); return 0; }"),
        ("float", "#include <stdio.h>\nint main(void) { double x = 1.5, y = 2.25; float f = 0.5f; printf(\"%.3f %.3f %.3f %d\\n\", x * y, x / y + f, -x, (int)(x * 10)); return 0; }"),
        ("math", "#include <stdio.h>\n#include <math.h>\nint main(void) { printf(\"%.4f %.4f\\n\", sqrt(2.0), pow(2.0, 10.0)); return 0; }"),
        ("qsort", "#include <stdlib.h>\n#include <stdio.h>\nstatic int cmp(const void *a, const void *b) { return *(const int *)a - *(const int *)b; }\nint main(void) { int a[] = {5, 2, 9, 1, 7}; qsort(a, 5, sizeof a[0], cmp); for (int i = 0; i < 5; i++) printf(\"%d \", a[i]); printf(\"\\n\"); return 0; }"),
        ("argc", "int main(int argc, char **argv) { return argc + (argv[0] != 0); }"),
        ("variadic", "#include <stdarg.h>\n#include <stdio.h>\nint sum(int n, ...) { va_list ap; va_start(ap, n); int s = 0; for (int i = 0; i < n; i++) s += va_arg(ap, int); va_end(ap); return s; }\nint main(void) { printf(\"%d\\n\", sum(4, 1, 2, 3, 4)); return 0; }"),
    ]);
}

/// Two translation units, each compiled by `a` and `b` (`"ours"` or `"gcc"`), linked and run.
fn build_mixed(name: &str, units: &[(&str, &str)], by: &[&str]) -> Result<Outcome, String> {
    let mut objs = Vec::new();
    for (i, ((fname, src), who)) in units.iter().zip(by).enumerate() {
        let c = scratch(&format!("{}_{}_{}.c", name, i, fname));
        std::fs::write(&c, src).unwrap();
        let o = scratch(&format!("{}_{}_{}.{}.o", name, i, fname, who));
        let out = if *who == "ours" {
            Command::new(env!("CARGO_BIN_EXE_epitome-cc")).arg("-c").arg(&c).arg("-o").arg(&o).output().unwrap()
        } else {
            Command::new("gcc").args(["-w", "-O0", "-c"]).arg(&c).arg("-o").arg(&o).output().unwrap()
        };
        if !out.status.success() {
            return Err(format!("{} failed on {}: {}", who, fname, String::from_utf8_lossy(&out.stderr)));
        }
        objs.push(o);
    }
    let exe = scratch(&format!("{}_{}.exe", name, by.join("_")));
    let l = Command::new("gcc").args(&objs).arg("-o").arg(&exe).arg("-lm").output().unwrap();
    if !l.status.success() {
        return Err(format!("link failed: {}", String::from_utf8_lossy(&l.stderr)));
    }
    Ok(run(&exe))
}

/// The functions in `lib`, called from `main_src`: every way round must agree with gcc alone.
fn abi_case(name: &str, lib: &str, main_src: &str) -> Result<(), String> {
    let units = [("lib", lib), ("main", main_src)];
    let base = build_mixed(name, &units, &["gcc", "gcc"])?;
    for by in [["ours", "gcc"], ["gcc", "ours"], ["ours", "ours"]] {
        let got = build_mixed(name, &units, &by)?;
        if got.code != base.code || got.stdout != base.stdout {
            return Err(format!("[{} / {}] differs\n  gcc:  exit {:?} {:?}\n  got:  exit {:?} {:?}", by[0], by[1], base.code, base.stdout, got.code, got.stdout));
        }
    }
    Ok(())
}

#[test]
fn struct_passing_agrees_with_gcc() {
    if !gcc_ok() {
        return;
    }
    let lib = r#"
typedef struct { int a, b; } II;
typedef struct { long a, b; } LL;
typedef struct { double x, y; } DD;
typedef struct { float x, y; } FF;
typedef struct { int i; double d; } ID;
typedef struct { double d; int i; } DI;
typedef struct { char a, b, c; } C3;
typedef struct { long a, b, c; } L3;
typedef struct { int v[5]; } A5;
typedef struct { float f; int i; } FI;
typedef struct { short s; char c; } SC;
II mkii(int a, int b) { II r = {a, b}; return r; }
int sumii(II p) { return p.a * 10 + p.b; }
LL mkll(long a, long b) { LL r = {a, b}; return r; }
long sumll(LL p) { return p.a * 100 + p.b; }
DD mkdd(double x, double y) { DD r = {x, y}; return r; }
double sumdd(DD p) { return p.x * 2 + p.y; }
FF mkff(float x, float y) { FF r = {x, y}; return r; }
float sumff(FF p) { return p.x - p.y; }
ID mkid(int i, double d) { ID r = {i, d}; return r; }
double sumid(ID p) { return p.i + p.d; }
DI mkdi(double d, int i) { DI r = {d, i}; return r; }
double sumdi(DI p) { return p.d * 3 + p.i; }
C3 mkc3(char a, char b, char c) { C3 r = {a, b, c}; return r; }
int sumc3(C3 p) { return p.a + p.b * 2 + p.c * 3; }
L3 mkl3(long a, long b, long c) { L3 r = {a, b, c}; return r; }
long suml3(L3 p) { return p.a + p.b * 10 + p.c * 100; }
A5 mka5(int s) { A5 r; for (int i = 0; i < 5; i++) r.v[i] = s + i; return r; }
int suma5(A5 p) { int t = 0; for (int i = 0; i < 5; i++) t += p.v[i] * (i + 1); return t; }
FI mkfi(float f, int i) { FI r = {f, i}; return r; }
float sumfi(FI p) { return p.f + p.i; }
SC mksc(short s, char c) { SC r = {s, c}; return r; }
int sumsc(SC p) { return p.s * 3 + p.c; }
/* Many arguments: the registers run out, and a struct goes to the stack whole. */
long many(long a, long b, long c, long d, long e, II p, long f, L3 q, double x, DD y) { return a + b + c + d + e + sumii(p) + f + suml3(q) + (long)(x + y.x + y.y); }
II pass(II p) { p.a += 1; return p; }
"#;
    let main_src = r#"
#include <stdio.h>
typedef struct { int a, b; } II;
typedef struct { long a, b; } LL;
typedef struct { double x, y; } DD;
typedef struct { float x, y; } FF;
typedef struct { int i; double d; } ID;
typedef struct { double d; int i; } DI;
typedef struct { char a, b, c; } C3;
typedef struct { long a, b, c; } L3;
typedef struct { int v[5]; } A5;
typedef struct { float f; int i; } FI;
typedef struct { short s; char c; } SC;
II mkii(int, int); int sumii(II);
LL mkll(long, long); long sumll(LL);
DD mkdd(double, double); double sumdd(DD);
FF mkff(float, float); float sumff(FF);
ID mkid(int, double); double sumid(ID);
DI mkdi(double, int); double sumdi(DI);
C3 mkc3(char, char, char); int sumc3(C3);
L3 mkl3(long, long, long); long suml3(L3);
A5 mka5(int); int suma5(A5);
FI mkfi(float, int); float sumfi(FI);
SC mksc(short, char); int sumsc(SC);
long many(long, long, long, long, long, II, long, L3, double, DD);
II pass(II);
int main(void) {
  printf("%d\n", sumii(mkii(3, 4)));
  printf("%ld\n", sumll(mkll(5, 6)));
  printf("%.2f\n", sumdd(mkdd(1.5, 2.25)));
  printf("%.2f\n", sumff(mkff(9.5f, 2.25f)));
  printf("%.2f\n", sumid(mkid(7, 0.5)));
  printf("%.2f\n", sumdi(mkdi(1.25, 3)));
  printf("%d\n", sumc3(mkc3(1, 2, 3)));
  printf("%ld\n", suml3(mkl3(1, 2, 3)));
  printf("%d\n", suma5(mka5(10)));
  printf("%.2f\n", sumfi(mkfi(1.5f, 4)));
  printf("%d\n", sumsc(mksc(100, 7)));
  II p = {1, 2}; L3 q = {10, 20, 30}; DD d = {0.5, 1.5};
  printf("%ld\n", many(1, 2, 3, 4, 5, p, 6, q, 2.0, d));
  II r = pass(p); printf("%d %d %d\n", r.a, r.b, p.a);
  return 0;
}
"#;
    if let Err(e) = abi_case("abi", lib, main_src) {
        panic!("{}", e);
    }
}

/// A constant returned after a call is made again where it is returned: the
/// first one must not stay behind in a callee-saved register, which the
/// frame would then save and restore for nothing (hello world was
/// `push rbx; … mov ebx, 0 …; pop rbx`).
#[test]
fn constant_return_after_call_uses_no_callee_saved_register() {
    let c = scratch("hello_ret.c");
    std::fs::write(&c, "int printf(const char *, ...);\nint main(void) { printf(\"Hello, world\\n\"); return 0; }\n").unwrap();
    let o = scratch("hello_ret.o");
    let out = Command::new(env!("CARGO_BIN_EXE_epitome-cc")).arg("-c").arg(&c).arg("-o").arg(&o).output().unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let Ok(dis) = Command::new("objdump").args(["-d", "-M", "intel"]).arg(&o).output() else { return };
    let text = String::from_utf8_lossy(&dis.stdout);
    assert!(!text.contains("rbx") && !text.contains("ebx"), "main uses rbx:\n{text}");
}

#[test]
fn library_calls_on_constants_and_memory_functions() {
    check_all(&[(
        "libfold",
        r#"#include <stdio.h>
#include <string.h>
struct S { int a[5]; double d; };
int main(int argc, char **argv) {
  char buf[32], big[200];
  struct S x = {{1,2,3,4,5}, 2.5}, y;
  memset(buf, 'x', 8); buf[8] = 0;
  memcpy(&y, &x, sizeof x);
  char *r = memcpy(big, "hello world", 12);
  memmove(big + 2, big, 6);
  memset(big + 20, argc, 10);
  size_t n = strlen("constant string") + strlen(argv[0]) * 0;
  int c1 = strcmp("abc", "abd"), c2 = strcmp("abc", "abc"), c3 = strncmp("abcdef", "abcxyz", 3);
  int c4 = memcmp("abcd", "abce", 4);
  printf("%s %d %d %s %s %zu %d %d %d %d %d\n", buf, y.a[4], (int)y.d, r, big, n, c1, c2, c3, c4, big[25]);
  return 0;
}
"#,
    )]);
}

#[test]
fn malloc_calloc_and_free() {
    check_all(&[(
        "alloc",
        r#"#include <stdio.h>
#include <stdlib.h>
#include <string.h>
int main(int argc, char **argv) {
  size_t n = 100000 + argc;
  unsigned char *z = malloc(n);
  memset(z, 0, n);
  long sum = 0;
  for (size_t i = 0; i < n; i++) sum += z[i];
  free(z);
  char *scratch = malloc(64);
  memset(scratch, 'x', 64);
  scratch[3] = 1;
  free(scratch);
  char *unused = malloc(32);
  (void)unused;
  free(NULL);
  int *keep = malloc(4 * sizeof(int));
  for (int i = 0; i < 4; i++) keep[i] = i * argc;
  printf("%ld %d %d\n", sum, keep[3], keep[1]);
  free(keep);
  return 0;
}
"#,
    )]);
}
