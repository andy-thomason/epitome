//! Compare the preprocessor with `gcc -E` (GCC 13, which the predefined macros
//! and the system headers assume). The comparison is of token streams, not
//! text: spacing and blank lines are not compared. Skipped if `gcc` is missing.

use epitome_cc::lexer::{Kind, lex};
use epitome_cc::pp::{Options, Preprocessor, Std, render};
use std::path::PathBuf;
use std::process::Command;

fn gcc_ok() -> bool {
    Command::new("gcc").arg("--version").output().map(|o| o.status.success()).unwrap_or(false)
}

fn tokens(text: &str) -> Vec<String> {
    lex(text, 0, false).into_iter().filter(|t| t.kind != Kind::Newline).map(|t| t.text.to_string()).collect()
}

fn scratch(name: &str) -> PathBuf {
    let d = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("oracle");
    std::fs::create_dir_all(&d).unwrap();
    d.join(name)
}

/// Preprocess `src` with both and compare. `args` go to gcc; `opts` adjusts ours.
fn check_with(name: &str, src: &str, gcc_args: &[&str], tweak: impl Fn(&mut Options)) {
    if !gcc_ok() {
        eprintln!("gcc not found: skipped {}", name);
        return;
    }
    let path = scratch(&format!("{}.c", name));
    std::fs::write(&path, src).unwrap();
    let out = Command::new("gcc").args(["-E", "-P", "-std=gnu17"]).args(gcc_args).arg(&path).output().unwrap();
    assert!(out.status.success(), "{}: gcc failed: {}", name, String::from_utf8_lossy(&out.stderr));
    let want = tokens(&String::from_utf8_lossy(&out.stdout));

    let mut opts = Options { std: Std::Gnu17, ..Options::default() };
    tweak(&mut opts);
    for a in gcc_args {
        if let Some(d) = a.strip_prefix("-I") {
            opts.include.push(PathBuf::from(d));
        }
    }
    let mut pp = Preprocessor::new(opts);
    for a in gcc_args {
        if let Some(d) = a.strip_prefix("-D") {
            pp.define(d);
        }
    }
    let toks = pp.preprocess_file(&path);
    let errs: Vec<String> = pp.diags.iter().filter(|d| d.sev == epitome_cc::source::Severity::Error).map(|d| pp.files.render(d)).collect();
    assert!(errs.is_empty(), "{}: errors: {:?}", name, errs);
    let got = tokens(&render(&toks, false));
    if got != want {
        let k = got.iter().zip(&want).position(|(a, b)| a != b).unwrap_or(got.len().min(want.len()));
        let ctx = |v: &Vec<String>| v[k.saturating_sub(8)..(k + 8).min(v.len())].join(" ");
        panic!("{}: token streams differ at {} (ours {} tokens, gcc {}):\n  ours: {}\n  gcc:  {}", name, k, got.len(), want.len(), ctx(&got), ctx(&want));
    }
}

fn check(name: &str, src: &str) {
    check_with(name, src, &[], |_| {});
}

#[test]
fn object_and_function_macros() {
    check(
        "macros",
        r#"
#define f(x) x+x
#define STR(x) #x
#define XSTR(x) STR(x)
#define CAT(a,b) a##b
#define EMPTY
#define LPAREN (
#define F(x, y) x + y
#define g(a) a
#define x 3
int a = f(1) + f(f(2));
const char *s = STR( hello   "w\n" ) XSTR(f(3)) STR(  ) STR(a   +   b);
int CAT(foo,bar) = CAT(1,2) CAT(,x) CAT(x,) CAT(,);
g(x) g(g)(5) g
(7)
F(1,2) F(  (1,2) , (3,4) )
f EMPTY (1) f LPAREN 1 )
#define h() H
h() h( )
"#,
    );
}

#[test]
fn recursion_and_painting() {
    check(
        "paint",
        r#"
#define foo foo + 1
#define bar baz
#define baz bar
foo bar baz
#define AA BB
#define BB AA
AA BB
#define f(a) a f
f(1)(2)
#define NIL(xxx) xxx
#define G_0(arg) NIL(G_1)(arg)
#define G_1(arg) NIL(arg)
G_0(42)
#define obj(x) (x)
#define ID(x) x
ID(obj)(5) ID(ID)(ID)(3)
"#,
    );
}

#[test]
fn standard_examples() {
    // The examples of C11 6.10.3.5.
    check(
        "c11ex",
        r#"
#define x 3
#define f(a) f(x * (a))
#undef x
#define x 2
#define g f
#define z z[0]
#define h g(~
#define m(a) a(w)
#define w 0,1
#define t(a) a
#define p() int
#define q(x) x
#define r(x,y) x ## y
#define str(x) # x
f(y+1) + f(f(z)) % t(t(g)(0) + t)(1);
g(x+(3,4)-w) | h 5) & m
(f)^m(m);
p() i[q()] = { q(1), r(2,3), r(4,), r(,5), r(,) };
char c[2][6] = { str(hello), str() };
#undef str
#define str(s) # s
#define xstr(s) str(s)
#define debug(s, t) printf("x" # s "= %d, x" # t "= %s", \
 x ## s, x ## t)
#define INCFILE(n) vers ## n
#define glue(a, b) a ## b
#define xglue(a, b) glue(a, b)
#define HIGHLOW "hello"
#define LOW LOW ", world"
#undef h
#undef x
debug(1, 2);
fputs(str(strncmp("abc\0d", "abc", '\4') // this goes away
 == 0) str(: @\n), s);
xstr(INCFILE(2).h)
glue(HIGH, LOW);
xglue(HIGH, LOW)
#define hash_hash # ## #
#define mkstr(a) # a
#define in_between(a) mkstr(a)
#define join(c, d) in_between(c hash_hash d)
char p[] = join(x, y);
#define t2(x,y,z) x ## y ## z
int j[] = { t2(1,2,3), t2(,4,5), t2(6,,7), t2(8,9,),
 t2(10,,), t2(,11,), t2(,,12), t2(,,) };
#define OBJ_LIKE (1-1)
#define FUNC_LIKE(a) ( a )
"#,
    );
}

#[test]
fn variadic_macros() {
    check(
        "variadic",
        r#"
#define E(fmt, ...) printf(fmt, ##__VA_ARGS__)
#define E2(fmt, ...) printf(fmt __VA_OPT__(,) __VA_ARGS__)
#define V(...) [__VA_ARGS__]
#define N(args...) <args>
#define C(a, ...) a ## __VA_ARGS__
#define SDEF(sname, ...) S sname __VA_OPT__(= { __VA_ARGS__ })
E("x") E("y", 1, 2) E2("z") E2("w", 3) E2("w",)
V() V(1) V(1,2,(3,4)) N() N(a, b)
C(x) C(x,y) C(x,y,z)
SDEF(foo); SDEF(bar, 1, 2);
"#,
    );
}

#[test]
fn conditionals() {
    check(
        "cond",
        r#"
#define A 1
#define B
#if A && !defined(NOPE) && (3 + 4 * 2 == 11) && -1 < 0 && -1 > 0u
ok1
#else
bad1
#endif
#if 0
bad2
#elif B + 0 == 0
ok2
#else
bad3
#endif
#ifdef A
#ifndef B
bad4
#else
ok4
#endif
#elifdef Z
bad5
#endif
#if (2 || 1/0) && !(0 && 1/0) && (1 ? 2 : 1/0) == 2
ok5
#endif
#if 'a' == 97 && '\n' == 10 && '\377' < 0 && L'\377' > 0 && 'ab' == 24930
ok6
#endif
#if 0x7fffffffffffffff > 0 && 18446744073709551615u == -1 && 0b101 == 5 && 010 == 8
ok7
#endif
#define D defined(A) && A
#if D
ok8
#endif
#if __STDC_VERSION__ >= 201112L && __GNUC__ >= 4 && defined __x86_64__ && __CHAR_BIT__ == 8
ok9
#endif
#if __has_include(<stdio.h>) && !__has_include("nonexistent.h") && defined(__has_include)
ok10
#endif
#if 1 << 2 == 4 && (-8 >> 1) == -4 && 7 % 3 == 1 && (5 ^ 3) == 6 && (~0 == -1) && (1, 2) == 2
ok11
#endif
"#,
    );
}

#[test]
fn builtins_and_lines() {
    check(
        "lines",
        r#"
__LINE__ __FILE__ __INCLUDE_LEVEL__ __COUNTER__ __COUNTER__
#define L __LINE__
L
#define F(x) x __LINE__
F(
  __LINE__
)
#line 100
__LINE__
#line 200 "foo.c"
__LINE__ __FILE__
# 300 "bar.c"
__LINE__ __FILE__ __BASE_FILE__
a \
b __LINE__
"#,
    );
}

#[test]
fn pragmas_and_operators() {
    check(
        "pragma",
        r#"
#pragma once
#pragma GCC visibility push(default)
#define P(x) _Pragma(#x) after
P(omp parallel for)
_Pragma("GCC diagnostic ignored \"-Wfoo\"") tail
#define X 1
#pragma push_macro("X")
#undef X
#define X 2
X
#pragma pop_macro("X")
X
"#,
    );
}

#[test]
fn digraphs_and_numbers() {
    check(
        "lex",
        r#"
%:define STR(x) %:x
STR(<:) <% %> %:%: 
a = 1.2e+3 + 0x1p-3 + 1e+x + 0xe+1 + .5 + 12_ab;
x = L"wide" u8"utf" u"s" U"t" L'c'
-- ++ <<= >>= ... -> ->* :: ::: <=> ##
"#,
    );
}

#[test]
fn include_search() {
    let dir = scratch("inc");
    std::fs::create_dir_all(dir.join("sub")).unwrap();
    std::fs::write(dir.join("a.h"), "#pragma once\nint a_h;\n#include \"sub/b.h\"\n").unwrap();
    std::fs::write(dir.join("sub/b.h"), "#ifndef B_H\n#define B_H\nint b_h = __INCLUDE_LEVEL__;\n#endif\n").unwrap();
    std::fs::write(dir.join("sub/c.h"), "int c_sub;\n#include_next <c.h>\n").unwrap();
    std::fs::create_dir_all(dir.join("other")).unwrap();
    std::fs::write(dir.join("other/c.h"), "int c_other;\n").unwrap();
    let d = dir.to_string_lossy().into_owned();
    let src = format!(
        "#include \"{d}/a.h\"\n#include \"{d}/a.h\"\n#include \"{d}/sub/b.h\"\n#define HDR <c.h>\n#include HDR\n#define Q \"{d}/a.h\"\n#include Q\nint end;\n"
    );
    let (s1, s2) = (format!("-I{}/sub", d), format!("-I{}/other", d));
    let (i1, i2) = (dir.join("sub"), dir.join("other"));
    let _ = (&i1, &i2);
    check_with("include", &src, &[&s1, &s2], |_| {});
}

/// The headers of a hosted C program, each against gcc.
#[test]
fn system_headers() {
    let headers = [
        "assert.h", "complex.h", "ctype.h", "errno.h", "fenv.h", "float.h", "inttypes.h", "iso646.h", "limits.h", "locale.h", "math.h", "setjmp.h", "signal.h", "stdalign.h", "stdarg.h", "stdatomic.h",
        "stdbool.h", "stddef.h", "stdint.h", "stdio.h", "stdlib.h", "stdnoreturn.h", "string.h", "tgmath.h", "threads.h", "time.h", "uchar.h", "wchar.h", "wctype.h", "unistd.h", "fcntl.h",
        "pthread.h", "sys/types.h", "sys/stat.h", "sys/socket.h", "sys/mman.h", "sys/time.h", "netinet/in.h", "arpa/inet.h", "dirent.h", "dlfcn.h", "poll.h", "regex.h", "semaphore.h",
        "sched.h", "termios.h", "netdb.h", "getopt.h", "search.h", "strings.h", "immintrin.h",
    ];
    for h in headers {
        if !std::path::Path::new("/usr/include").join(h).exists() && !std::path::Path::new("/usr/lib/gcc/x86_64-linux-gnu/13/include").join(h).exists() {
            continue;
        }
        let name = format!("hdr_{}", h.replace('/', "_").replace('.', "_"));
        check(&name, &format!("#include <{}>\n", h));
    }
}

#[test]
fn headers_with_feature_macros() {
    let src = "#include <stdio.h>\n#include <stdlib.h>\n#include <string.h>\n#include <unistd.h>\n#include <sys/types.h>\n#include <time.h>\n#include <signal.h>\n#include <sys/socket.h>\n";
    for (n, flags) in [
        ("gnu", vec!["-D_GNU_SOURCE"]),
        ("posix", vec!["-D_POSIX_C_SOURCE=200809L"]),
        ("default_source", vec!["-D_DEFAULT_SOURCE", "-D_ISOC11_SOURCE"]),
        ("lfs", vec!["-D_FILE_OFFSET_BITS=64", "-D_LARGEFILE64_SOURCE"]),
        ("reentrant", vec!["-D_REENTRANT", "-DNDEBUG", "-D__STDC_LIMIT_MACROS", "-D__STDC_WANT_LIB_EXT1__=1"]),
    ] {
        check_with(&format!("feat_{}", n), src, &flags, |_| {});
    }
}

/// After preprocessing, the macro tables are the same: the predefined macros
/// and everything the headers define (compared ignoring whitespace in bodies).
#[test]
fn macro_tables_match() {
    if !gcc_ok() {
        return;
    }
    let path = scratch("tables.c");
    std::fs::write(&path, "#include <stdio.h>\n#include <stdlib.h>\n#include <pthread.h>\n#include <signal.h>\n#include <immintrin.h>\n#include <math.h>\n").unwrap();
    let out = Command::new("gcc").args(["-dM", "-E", "-std=gnu17"]).arg(&path).output().unwrap();
    let norm = |text: &str| -> std::collections::BTreeMap<String, String> {
        text.lines()
            .filter_map(|l| l.strip_prefix("#define "))
            .map(|l| {
                let name_end = l.find(|c: char| c == ' ' || c == '(').unwrap_or(l.len());
                let name = l[..name_end].to_string();
                (name, l[name_end..].split_whitespace().collect::<String>())
            })
            .collect()
    };
    let want = norm(&String::from_utf8_lossy(&out.stdout));
    let mut pp = Preprocessor::new(Options::default());
    pp.preprocess_file(&path);
    let got = norm(&pp.macro_defs().join("\n"));
    let only_ours: Vec<_> = got.keys().filter(|k| !want.contains_key(*k)).collect();
    let only_gcc: Vec<_> = want.keys().filter(|k| !got.contains_key(*k)).collect();
    let differ: Vec<_> = got.iter().filter(|(k, v)| want.get(*k).map_or(false, |w| w != *v)).map(|(k, _)| k).collect();
    assert!(only_ours.is_empty() && only_gcc.is_empty() && differ.is_empty(), "only ours {:?}, only gcc {:?}, differ {:?}", only_ours, only_gcc, differ);
    assert!(got.len() > 2000);
}

/// Every header under /usr/include, one at a time. Slow (a gcc run each), so
/// run it by hand: `cargo test -p epitome-cc --test oracle -- --ignored sweep`.
#[test]
#[ignore]
fn sweep_usr_include() {
    if !gcc_ok() {
        return;
    }
    fn walk(d: &std::path::Path, out: &mut Vec<PathBuf>) {
        if let Ok(rd) = std::fs::read_dir(d) {
            for e in rd.flatten() {
                let p = e.path();
                if p.is_dir() {
                    walk(&p, out);
                } else if p.extension().map_or(false, |x| x == "h") {
                    out.push(p);
                }
            }
        }
    }
    let root = std::path::Path::new("/usr/include");
    let mut hs = Vec::new();
    walk(root, &mut hs);
    hs.sort();
    let (mut ok, mut skipped, mut bad) = (0, 0, Vec::new());
    for h in &hs {
        let rel = h.strip_prefix(root).unwrap().to_string_lossy().into_owned();
        let src = format!("#include <{}>\n", rel);
        let path = scratch("sweep.c");
        std::fs::write(&path, &src).unwrap();
        let out = Command::new("gcc").args(["-E", "-P", "-std=gnu17"]).arg(&path).output().unwrap();
        if !out.status.success() {
            skipped += 1;
            continue;
        }
        let want = tokens(&String::from_utf8_lossy(&out.stdout));
        let mut pp = Preprocessor::new(Options::default());
        let toks = pp.preprocess_file(&path);
        let got = tokens(&render(&toks, false));
        if got == want && !pp.has_errors() {
            ok += 1;
        } else {
            let k = got.iter().zip(&want).position(|(a, b)| a != b).unwrap_or(got.len().min(want.len()));
            let errs: Vec<String> = pp.diags.iter().filter(|d| d.sev == epitome_cc::source::Severity::Error).take(2).map(|d| pp.files.render(d)).collect();
            bad.push(format!("{}: ours {} gcc {} tokens, first diff at {}: {:?} vs {:?} {:?}", rel, got.len(), want.len(), k, got.get(k), want.get(k), errs));
        }
    }
    eprintln!("{} identical, {} skipped (gcc fails), {} differ", ok, skipped, bad.len());
    for b in bad.iter().take(40) {
        eprintln!("  {}", b);
    }
    assert!(bad.is_empty());
}
