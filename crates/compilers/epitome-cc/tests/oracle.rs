//! Compare the preprocessor with `gcc -E` (GCC 13, which the predefined macros
//! and the system headers assume). The comparison is of token streams, not
//! text: spacing and blank lines are not compared. Skipped if `gcc` is missing.

use epitome_cc::lexer::{Dialect, Kind, SourceText, lex_tokens};
use epitome_cc::pp::{Options, Preprocessor, Std, render};
use std::path::PathBuf;
use std::process::Command;

fn gcc_ok() -> bool {
    Command::new("gcc").arg("--version").output().map(|o| o.status.success()).unwrap_or(false)
}

fn tokens(text: &str) -> Vec<String> {
    let src = SourceText::new(text, Dialect::default());
    lex_tokens(&src, Dialect::default()).into_iter().filter(|t| t.kind() != Kind::Newline).map(|t| t.text().to_string()).collect()
}

fn scratch(name: &str) -> PathBuf {
    let d = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("oracle");
    std::fs::create_dir_all(&d).unwrap();
    d.join(name)
}

/// A language mode, and the gcc 13 flags that mean the same. GCC 13 knows C23
/// only as `-std=c2x` (`__STDC_VERSION__` 202000L); for `c23` we ask it for
/// that and set the published value, so the C23 behaviour of glibc's headers
/// is compared too.
struct Mode {
    name: &'static str,
    std: Std,
    gcc: &'static [&'static str],
}

const MODES: [Mode; 8] = [
    Mode { name: "c11", std: Std::C11, gcc: &["-std=c11"] },
    Mode { name: "gnu11", std: Std::Gnu11, gcc: &["-std=gnu11"] },
    Mode { name: "c17", std: Std::C17, gcc: &["-std=c17"] },
    Mode { name: "gnu17", std: Std::Gnu17, gcc: &["-std=gnu17"] },
    Mode { name: "c2x", std: Std::C2x, gcc: &["-std=c2x"] },
    Mode { name: "gnu2x", std: Std::Gnu2x, gcc: &["-std=gnu2x"] },
    Mode { name: "c23", std: Std::C23, gcc: &["-std=c2x", "-U__STDC_VERSION__", "-D__STDC_VERSION__=202311L"] },
    Mode { name: "gnu23", std: Std::Gnu23, gcc: &["-std=gnu2x", "-U__STDC_VERSION__", "-D__STDC_VERSION__=202311L"] },
];

fn mode(name: &str) -> &'static Mode {
    MODES.iter().find(|m| m.name == name).unwrap()
}

/// Our preprocessor set up as gcc is by `m` and `args` (`-D`, `-U`, `-I`).
fn ours(m: &Mode, args: &[&str]) -> Preprocessor {
    let mut opts = Options { std: m.std, ..Options::default() };
    for a in args {
        if let Some(d) = a.strip_prefix("-I") {
            opts.include.push(PathBuf::from(d));
        }
    }
    let mut pp = Preprocessor::new(opts);
    for a in m.gcc.iter().chain(args.iter()) {
        if let Some(d) = a.strip_prefix("-D") {
            pp.define(d);
        } else if let Some(u) = a.strip_prefix("-U") {
            pp.undef(u);
        }
    }
    pp
}

/// Preprocess `src` in mode `m` with both and compare, returning a description
/// of the first difference.
fn compare(m: &Mode, name: &str, src: &str, args: &[&str]) -> Result<(), String> {
    let path = scratch(&format!("{}_{}.c", name, m.name));
    std::fs::write(&path, src).unwrap();
    let out = Command::new("gcc").args(["-E", "-P"]).args(m.gcc).args(args).arg(&path).output().unwrap();
    if !out.status.success() {
        return Err(format!("gcc failed: {}", String::from_utf8_lossy(&out.stderr)));
    }
    let want = tokens(&String::from_utf8_lossy(&out.stdout));
    let mut pp = ours(m, args);
    let toks = pp.preprocess_file(&path);
    let errs: Vec<String> = pp.diags.iter().filter(|d| d.sev == epitome_cc::source::Severity::Error).map(|d| pp.files.render(d)).collect();
    if !errs.is_empty() {
        return Err(format!("errors: {:?}", errs));
    }
    let got = tokens(&render(&toks, m.std.c23()));
    if got != want {
        let k = got.iter().zip(&want).position(|(a, b)| a != b).unwrap_or(got.len().min(want.len()));
        let ctx = |v: &Vec<String>| v[k.saturating_sub(8)..(k + 8).min(v.len())].join(" ");
        return Err(format!("token streams differ at {} (ours {} tokens, gcc {}):\n  ours: {}\n  gcc:  {}", k, got.len(), want.len(), ctx(&got), ctx(&want)));
    }
    Ok(())
}

/// Compare in every mode; the failure names the modes that differ.
fn check_with(name: &str, src: &str, args: &[&str], _unused: impl Fn(&mut Options)) {
    if !gcc_ok() {
        eprintln!("gcc not found: skipped {}", name);
        return;
    }
    let fails: Vec<String> = MODES.iter().filter_map(|m| compare(m, name, src, args).err().map(|e| format!("[{}] {}", m.name, e))).collect();
    assert!(fails.is_empty(), "{}:\n{}", name, fails.join("\n"));
}

fn check(name: &str, src: &str) {
    check_with(name, src, &[], |_| {});
}

/// Compare in the named modes only (for input that gcc rejects in the others).
fn check_in(modes: &[&str], name: &str, src: &str) {
    if !gcc_ok() {
        return;
    }
    let fails: Vec<String> = modes.iter().map(|n| mode(n)).filter_map(|m| compare(m, name, src, &[]).err().map(|e| format!("[{}] {}", m.name, e))).collect();
    assert!(fails.is_empty(), "{}:\n{}", name, fails.join("\n"));
}

const C23_MODES: [&str; 4] = ["c2x", "gnu2x", "c23", "gnu23"];
const ELIFDEF_MODES: [&str; 6] = ["gnu11", "gnu17", "c2x", "gnu2x", "c23", "gnu23"];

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
#elif defined(Z)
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
    for m in &MODES {
        let path = scratch(&format!("tables_{}.c", m.name));
        std::fs::write(&path, "#include <stdio.h>\n#include <stdlib.h>\n#include <pthread.h>\n#include <signal.h>\n#include <immintrin.h>\n#include <math.h>\n").unwrap();
        let out = Command::new("gcc").args(["-dM", "-E"]).args(m.gcc).arg(&path).output().unwrap();
        let want = norm(&String::from_utf8_lossy(&out.stdout));
        let mut pp = ours(m, &[]);
        pp.preprocess_file(&path);
        let mut got = norm(&pp.macro_defs().join("\n"));
        // C23 as published gives these two the value 202311L (GCC 13 has 201404L), and defines the
        // `#embed` macros (GCC 13 has no `#embed`).
        let mut want = want;
        // epitome-cc has no complex types: it says so (GCC has them).
        assert_eq!(got.remove("__STDC_NO_COMPLEX__").as_deref(), Some("1"), "[{}] __STDC_NO_COMPLEX__", m.name);
        for (k, v) in [("__STDC_IEC_60559_BFP__", "202311L"), ("__STDC_IEC_60559_COMPLEX__", "202311L"), ("__STDC_EMBED_NOT_FOUND__", "0"), ("__STDC_EMBED_FOUND__", "1"), ("__STDC_EMBED_EMPTY__", "2")] {
            if matches!(m.name, "c23" | "gnu23") {
                assert_eq!(got.get(k).map(String::as_str), Some(v), "[{}] {}", m.name, k);
                got.remove(k);
                want.remove(k);
            }
        }
        let only_ours: Vec<_> = got.keys().filter(|k| !want.contains_key(*k)).collect();
        let only_gcc: Vec<_> = want.keys().filter(|k| !got.contains_key(*k)).collect();
        let differ: Vec<_> = got.iter().filter(|(k, v)| want.get(*k).map_or(false, |w| w != *v)).map(|(k, _)| k).collect();
        assert!(only_ours.is_empty() && only_gcc.is_empty() && differ.is_empty(), "[{}] only ours {:?}, only gcc {:?}, differ {:?}", m.name, only_ours, only_gcc, differ);
        assert!(got.len() > 2000);
    }
}

#[test]
fn trigraphs_only_in_iso_c11_and_c17() {
    check("trigraphs", "??=define T 1\nT ??( ??) ??< ??> ??! ??' ??- ??/\nx ??/\ny \"??=\"\n");
}

#[test]
fn c23_only_features() {
    // `true` is a keyword (so 1 in #if), digit separators are tokens.
    check_in(&C23_MODES, "c23_only", "#if true && !false\nyes\n#else\nno\n#endif\n#define S(x) #x\nS(1'000) S(0b1'1) S(0x1'f)\n#if 1'000 == 1000 && 0b1'1 == 3\nsep\n#endif\n");
}

#[test]
fn elifdef_in_every_mode() {
    check_in(&ELIFDEF_MODES, "elifdef", "#ifdef NOPE\n#elifdef __STDC__\nelifdef taken\n#endif\n#ifdef NOPE\n#elifndef NOPE2\nelifndef taken\n#endif\n#if 1\n#elifdef NOPE\nbad\n#endif\n");
    // In strict C11 and C17 it is no directive, and in a skipped group it is ignored.
    check_in(&["c11", "c17"], "elifdef_ignored", "#ifdef NOPE\n#elifdef __STDC__\nnot taken\n#else\ntaken\n#endif\n");
}

#[test]
fn has_attribute_values() {
    check(
        "has_values",
        "#define V(x) x\n\
         #if __has_attribute(noreturn) == 202202 && __has_attribute(deprecated) == 201904 && __has_attribute(fallthrough) == 201910 && __has_attribute(aligned) == 1 && __has_attribute(__aligned__) == 1 && __has_attribute(gnu::aligned) == 1 && !__has_attribute(nonesuch)\nattr\n#endif\n\
         #if __has_c_attribute(noreturn) == 202202 && __has_c_attribute(__deprecated__) == 201904 && __has_c_attribute(maybe_unused) == 202106 && __has_c_attribute(nodiscard) == 202003 && __has_c_attribute(fallthrough) == 201910 && __has_c_attribute(gnu::aligned) == 1 && __has_c_attribute(aligned) == 0 && __has_c_attribute(__gnu__::__packed__) == 1\nc_attr\n#endif\n\
         #if __has_builtin(__builtin_expect) && __has_builtin(__builtin_memcpy) && __has_builtin(memcpy) && __has_builtin(__builtin_ia32_pause) && !__has_builtin(nonesuch) && __has_builtin(__builtin_add_overflow)\nbuiltin\n#endif\n\
         #if defined(__has_feature) || defined(__has_extension)\nbad\n#endif\n",
    );
}

#[test]
fn stdc_version_in_each_mode() {
    let want = [("c11", "201112L"), ("gnu11", "201112L"), ("c17", "201710L"), ("gnu17", "201710L"), ("c2x", "202000L"), ("gnu2x", "202000L"), ("c23", "202311L"), ("gnu23", "202311L")];
    for (n, v) in want {
        let m = mode(n);
        let mut pp = ours(m, &[]);
        let t = pp.preprocess_str("v.c", "__STDC_VERSION__ __STRICT_ANSI__ linux\n");
        let got = render(&t, false);
        let strict = if n.starts_with("gnu") { "__STRICT_ANSI__ 1" } else { "1 linux" };
        assert_eq!(got.trim(), format!("{} {}", v, strict).replace("__STRICT_ANSI__ 1", "__STRICT_ANSI__ 1"), "{}", n);
    }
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
    let m = mode(&std::env::var("EPITOME_CC_STD").unwrap_or_else(|_| "gnu17".into()));
    eprintln!("sweeping in mode {}", m.name);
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
        let out = Command::new("gcc").args(["-E", "-P"]).args(m.gcc).arg(&path).output().unwrap();
        if !out.status.success() {
            skipped += 1;
            continue;
        }
        let want = tokens(&String::from_utf8_lossy(&out.stdout));
        let mut pp = ours(m, &[]);
        let toks = pp.preprocess_file(&path);
        let got = tokens(&render(&toks, m.std.c23()));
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
