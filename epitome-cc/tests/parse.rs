//! The parser: exact trees for the tricky cases, and gcc as the judge of what is
//! C (`gcc -fsyntax-only`). Tests that need gcc are skipped without it.

use epitome_cc::ast::Ast;
use epitome_cc::parse::parse;
use epitome_cc::pp::{Options, Preprocessor, Std};
use std::path::PathBuf;
use std::process::Command;

fn tree(src: &str) -> Result<Vec<String>, String> {
    tree_in(src, Std::Gnu17)
}

fn tree_in(src: &str, std: Std) -> Result<Vec<String>, String> {
    let mut pp = Preprocessor::new(Options { std, ..Options::default() });
    let toks = pp.preprocess_str("t.c", src);
    if pp.has_errors() {
        return Err(pp.diags.iter().map(|d| d.msg.clone()).collect::<Vec<_>>().join("; "));
    }
    let ast = parse(&toks, std).map_err(|e| e.msg)?;
    Ok(top(&ast))
}

fn top(ast: &Ast) -> Vec<String> {
    ast.children(ast.root).iter().map(|c| ast.dump(*c)).collect()
}

fn one(src: &str) -> String {
    let t = tree(src).unwrap_or_else(|e| panic!("{}: {}", src, e));
    assert_eq!(t.len(), 1, "{}: {:?}", src, t);
    t.into_iter().next().unwrap()
}

#[test]
fn declarators() {
    assert_eq!(one("int x;"), "(Declaration (DeclSpecs int) (InitDeclarator (NameDecl x)))");
    assert_eq!(one("int *p, **q;"), "(Declaration (DeclSpecs int) (InitDeclarator (Pointer (NameDecl p))) (InitDeclarator (Pointer (Pointer (NameDecl q)))))");
    assert_eq!(one("int a[3][4];"), "(Declaration (DeclSpecs int) (InitDeclarator (ArrayDecl (ArrayDecl (NameDecl a) 3) 4)))");
    // A pointer to an array of 3 ints, and an array of 3 pointers.
    assert_eq!(one("int (*p)[3];"), "(Declaration (DeclSpecs int) (InitDeclarator (ArrayDecl (ParenDecl (Pointer (NameDecl p))) 3)))");
    assert_eq!(one("int *p[3];"), "(Declaration (DeclSpecs int) (InitDeclarator (Pointer (ArrayDecl (NameDecl p) 3))))");
    // A function returning a pointer to function.
    assert_eq!(
        one("int (*f(int a))(char);"),
        "(Declaration (DeclSpecs int) (InitDeclarator (FuncDecl (ParenDecl (Pointer (FuncDecl (NameDecl f) (ParamList (Param (DeclSpecs int) (NameDecl a)))))) (ParamList (Param (DeclSpecs char))))))"
    );
    assert_eq!(one("void f(void);"), "(Declaration (DeclSpecs void) (InitDeclarator (FuncDecl (NameDecl f) (ParamList (Param (DeclSpecs void))))))");
    assert_eq!(one("int f(int, ...);"), "(Declaration (DeclSpecs int) (InitDeclarator (FuncDecl (NameDecl f) (ParamList (Param (DeclSpecs int)) ...))))");
    assert_eq!(one("int f(int n, int a[static n], int b[*]);").matches("ArrayDecl").count(), 2);
    assert_eq!(one("const char *const volatile *p;"), "(Declaration (DeclSpecs const char) (InitDeclarator (Pointer const volatile (Pointer (NameDecl p)))))");
}

#[test]
fn typedef_names_decide_declaration_or_expression() {
    let t = tree("typedef int T; void f(void) { T * x; int y; y * x; T (z); }").unwrap();
    let f = &t[1];
    assert!(f.contains("(Declaration (DeclSpecs T) (InitDeclarator (Pointer (NameDecl x))))"), "{}", f);
    assert!(f.contains("(ExprStmt (Binary y * x))"), "{}", f);
    assert!(f.contains("(Declaration (DeclSpecs T) (InitDeclarator (ParenDecl (NameDecl z))))"), "{}", f);
}

#[test]
fn a_name_in_an_inner_scope_hides_a_typedef() {
    let t = tree("typedef int T; void f(void) { int T; T * 2; } void g(T x) { T y; }").unwrap();
    assert!(t[1].contains("(ExprStmt (Binary T * 2))"), "{}", t[1]);
    assert!(t[2].contains("(Declaration (DeclSpecs T) (InitDeclarator (NameDecl y)))"), "{}", t[2]);
    // A parameter named like a typedef hides it in the body.
    let t = tree("typedef int T; void h(int T) { T * 2; }").unwrap();
    assert!(t[1].contains("(ExprStmt (Binary T * 2))"), "{}", t[1]);
}

#[test]
fn a_typedef_name_can_be_redeclared_after_a_type() {
    // `T` after `int` is the name being declared, not a type.
    let t = tree("typedef int T; struct S { int T; }; void f(void) { unsigned T; }").unwrap();
    assert!(t[2].contains("(DeclSpecs unsigned) (InitDeclarator (NameDecl T))"), "{}", t[2]);
}

#[test]
fn casts_and_parenthesised_expressions() {
    let t = tree("typedef int T; int a, b; int f(void) { return (T)a + (a) + (b)-1 + (T){1}.x + sizeof(T) + sizeof a; }").unwrap();
    let f = &t[2];
    assert!(f.contains("(Cast (TypeName (DeclSpecs T)) a)"), "{}", f);
    assert!(f.contains("(Paren a)"), "{}", f);
    // `(b)-1` is a subtraction: b is not a type.
    assert!(f.contains("+ (Paren b)) - 1)"), "{}", f);
    assert!(f.contains("(Member (CompoundLit (TypeName (DeclSpecs T)) (InitList (InitItem 1))) x)"), "{}", f);
    assert!(f.contains("(SizeofType (TypeName (DeclSpecs T)))"), "{}", f);
    assert!(f.contains("(SizeofExpr a)"), "{}", f);
}

#[test]
fn operator_precedence_and_associativity() {
    assert_eq!(one("int x = a + b * c << d < e == f & g ^ h | i && j || k;"), "(Declaration (DeclSpecs int) (InitDeclarator (NameDecl x) (Binary (Binary (Binary (Binary (Binary (Binary (Binary (Binary (Binary a + (Binary b * c)) << d) < e) == f) & g) ^ h) | i) && j) || k)))");
    assert_eq!(one("int x = a = b = c;"), "(Declaration (DeclSpecs int) (InitDeclarator (NameDecl x) (Assign a = (Assign b = c))))");
    assert_eq!(one("int x = a ? b : c ? d : e;"), "(Declaration (DeclSpecs int) (InitDeclarator (NameDecl x) (Cond a b (Cond c d e))))");
    assert_eq!(one("int x = a ?: b;"), "(Declaration (DeclSpecs int) (InitDeclarator (NameDecl x) (Cond a b)))");
    assert_eq!(one("int x = -a++ * !*p;"), "(Declaration (DeclSpecs int) (InitDeclarator (NameDecl x) (Binary (Unary - (Postfix a ++)) * (Unary ! (Unary * p)))))");
}

#[test]
fn statements() {
    let t = tree("void f(int n) { for (int i = 0; i < n; i++) if (i) continue; else break; do n--; while (n); while (1) ; switch (n) { case 1: case 2 ... 4: n++; default: n--; } l: n = 0; goto l; void *p = &&l; goto *p; return; }").unwrap();
    let f = &t[0];
    for want in ["(For (Declaration", "(If i (Continue) (Break))", "(DoWhile", "(While 1 (Null))", "(CaseRange 2 4", "(Default", "(Labeled l", "(Goto l)", "(LabelAddr l)", "(GotoIndirect p)", "(Return)"] {
        assert!(f.contains(want), "{} not in {}", want, f);
    }
    // A `for` with all three parts empty.
    assert!(tree("void f(void) { for (;;) ; }").unwrap()[0].contains("(For (Null) (Null) (Null) (Null))"));
}

#[test]
fn gnu_extensions() {
    let src = "__extension__ typedef __int128 i128;\n\
               struct __attribute__((packed)) P { char c; int i __attribute__((aligned(4))); };\n\
               int f(int x) __attribute__((noreturn));\n\
               extern int g(void) __asm__(\"g_sym\");\n\
               void h(void) { __label__ a; int v = ({ int t = 1; t + 1; }); __typeof__(v) w = v; asm volatile (\"nop\" ::: \"memory\"); a: ; (void)__builtin_offsetof(struct P, i); }\n\
               int k = __builtin_types_compatible_p(int, long);\n\
               double c = __real__ x;\n";
    let t = tree(src).unwrap();
    assert_eq!(t.len(), 7);
    assert!(t[1].contains("(Attribute __attribute__((packed)))"), "{}", t[1]);
    assert!(t[3].contains("(AsmLabel __asm__(\"g_sym\"))"), "{}", t[3]);
    assert!(t[4].contains("(LocalLabels a)") && t[4].contains("(StmtExpr") && t[4].contains("(TypeofSpec __typeof__ v)") && t[4].contains("(AsmStmt") && t[4].contains("(Offsetof"), "{}", t[4]);
    assert!(t[5].contains("(TypesCompatible"), "{}", t[5]);
    assert!(t[6].contains("(Unary __real__ x)"), "{}", t[6]);
}

#[test]
fn initializers() {
    let t = one("struct S s[] = { [0] = {1, 2}, [2 ... 4] = {.a = 1, .b.c = 2, .d[1] = 3}, 7, };");
    for want in ["(DesigIndex 0)", "(DesigRange 2 4)", "(DesigField a)", "(Designation (DesigField b) (DesigField c))", "(Designation (DesigField d) (DesigIndex 1))"] {
        assert!(t.contains(want), "{} not in {}", want, t);
    }
}

#[test]
fn generic_and_alignment() {
    let t = one("int x = _Generic(y, int: 1, char *: 2, default: 3);");
    assert!(t.contains("(Generic y (GenericAssoc (TypeName (DeclSpecs int)) 1) (GenericAssoc (TypeName (DeclSpecs char) (Pointer)) 2) (GenericAssoc 3))"), "{}", t);
    assert!(one("_Alignas(16) char buf[32];").contains("(AlignSpec 16)"));
    assert!(one("_Static_assert(sizeof(int) == 4, \"int\");").starts_with("(StaticAssert"));
    assert!(one("_Atomic(int) a; ").contains("(AtomicSpec (TypeName (DeclSpecs int)))"));
}

#[test]
fn k_and_r_definitions() {
    let t = tree("int f(a, b) int a; char *b; { return a; }").unwrap();
    assert!(t[0].starts_with("(FunctionDef (DeclSpecs int) (FuncDecl (NameDecl f) (ParamList (IdentList a b))) (Declaration"), "{}", t[0]);
}

#[test]
fn c23_features() {
    let t = tree_in("[[nodiscard]] int f(void); constexpr int k = 3; auto x = 5; bool b = true; typeof(x) y; static_assert(k == 3); void g(void) { [[fallthrough]]; }", Std::C23).unwrap();
    assert_eq!(t.len(), 7);
    assert!(t[0].contains("(Attribute"));
    // `typeof` and `bool` are ordinary names in C17.
    assert!(tree_in("int typeof; int bool;", Std::C17).is_ok());
    assert!(tree_in("typeof(x) y;", Std::C17).is_err());
}

#[test]
fn syntax_errors_are_reported() {
    for bad in ["int x", "int f( {", "int 3x;", "void f(void) { if x) ; }", "void f(void) { int ; x = ; }", "int a[;", "struct { int a }", "void f(void) { return 1 }", "int x = ;", "}", "void f(void) { case: }"] {
        assert!(tree(bad).is_err(), "should not parse: {}", bad);
    }
    let e = tree("int x = (1 + ;").unwrap_err();
    assert!(e.contains("expected an expression"), "{}", e);
}

// ---- gcc as the judge ----

fn gcc_ok() -> bool {
    Command::new("gcc").arg("--version").output().map(|o| o.status.success()).unwrap_or(false)
}

fn scratch(name: &str) -> PathBuf {
    let d = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("parse");
    std::fs::create_dir_all(&d).unwrap();
    d.join(name)
}

/// What GCC 13 calls a mode: it knows C23 only as c2x.
fn gcc_std(mode: &str) -> &str {
    match mode {
        "c23" => "c2x",
        "gnu23" => "gnu2x",
        m => m,
    }
}

/// Does gcc accept the file (syntax and all the rest)?
fn gcc_accepts(path: &PathBuf, flag: &str) -> bool {
    Command::new("gcc").args(["-fsyntax-only", "-w", flag]).arg(path).output().map(|o| o.status.success()).unwrap_or(false)
}

fn parses(path: &PathBuf, std: Std) -> Result<(), String> {
    let mut pp = Preprocessor::new(Options { std, ..Options::default() });
    let toks = pp.preprocess_file(path);
    if pp.has_errors() {
        return Err(format!("preprocessor: {}", pp.diags.iter().map(|d| pp.files.render(d)).collect::<Vec<_>>().join("; ")));
    }
    parse(&toks, std).map(|_| ()).map_err(|e| format!("{}:{}: {}", pp.files.name(e.loc.file), e.loc.line, e.msg))
}

#[test]
fn what_gcc_rejects_we_reject() {
    if !gcc_ok() {
        return;
    }
    // Syntax errors gcc reports. (Not type errors: this parser does not check types.)
    let bad = [
        "int x",
        "int f(int a { return a; }",
        "void f(void) { if (1 { } }",
        "int a[3;",
        "struct S { int a; ;",
        "void f(void) { int; x = ; }",
        "int x = 3 +;",
        "void f(void) { return 1 }",
        "int *;",
        "int f(void) { goto ; }",
        "void f(void) { for (int i = 0; i < 3) ; }",
        "int f(int) {",
    ];
    for (i, src) in bad.iter().enumerate() {
        let p = scratch(&format!("bad{}.c", i));
        std::fs::write(&p, src).unwrap();
        assert!(!gcc_accepts(&p, "-std=gnu17"), "gcc accepts {:?}", src);
        assert!(parses(&p, Std::Gnu17).is_err(), "we accept {:?}", src);
    }
}

#[test]
fn what_gcc_accepts_we_accept() {
    if !gcc_ok() {
        return;
    }
    let good = [
        "typedef struct S S; struct S { S *next; int v : 3; unsigned : 0; };",
        "int (*signal(int, void (*)(int)))(int);",
        "void (*fp)(int (*)(void), char (*)[3]);",
        "int a[] = {1, 2, 3,}, *p = a, f(void);",
        "static const volatile int * restrict q;",
        "enum E { A, B = 3, C, } e = B;",
        "long long int x = 1LL << 40; _Bool b; _Complex double z; unsigned __int128 w;",
        "int f(int n, int a[n][n]) { return a[0][0]; }",
        "void g(void) { int x = 0; { int x = 1; (void)x; } L: if (x) goto L; }",
        "int h(void) { return sizeof(int[3]) + sizeof(int(*)(void)) + _Alignof(double); }",
        "struct P { char c; } __attribute__((packed)) p;",
        "extern int e __attribute__((weak)); static inline int si(void) { return 1; }",
        "int u(void) { return ({ 1; }) + ((int){3}); }",
        "void v(void) { switch (1) { case 1: break; case 2 ... 3: break; default: break; } }",
        "typedef int T; void t(void) { T T; (void)T; }",
        "int ne(void) { int a = 1, b = 2; return a ?: b; }",
        "void *lbl(void) { static void *t[] = {&&x, &&y}; x: y: return t[0]; }",
        "typedef int fn(int); fn f1; fn *f2; int f3(fn g);",
        "int k(int a, ...) { __builtin_va_list ap; __builtin_va_start(ap, a); int r = __builtin_va_arg(ap, int); __builtin_va_end(ap); return r; }",
        "struct { int a[2]; } s = { { 1, 2 } }, t = { .a = { [1] = 3 } };",
        "double d = 0x1.8p3 + 1e-3 + .5f; char c = '\\n', *str = \"a\" \"b\"; wchar_t w = L'x';",
    ];
    for (i, src) in good.iter().enumerate() {
        let src = format!("typedef int wchar_t;\n{}", src);
        let p = scratch(&format!("good{}.c", i));
        std::fs::write(&p, &src).unwrap();
        assert!(gcc_accepts(&p, "-std=gnu17"), "gcc rejects {:?}", src);
        if let Err(e) = parses(&p, Std::Gnu17) {
            panic!("we reject {:?}: {}", src, e);
        }
    }
}

const STD_MODES: [(&str, Std); 8] = [("c11", Std::C11), ("gnu11", Std::Gnu11), ("c17", Std::C17), ("gnu17", Std::Gnu17), ("c2x", Std::C2x), ("gnu2x", Std::Gnu2x), ("c23", Std::C23), ("gnu23", Std::Gnu23)];

/// The headers of a hosted C program: if gcc takes one, so must we.
#[test]
fn what_gcc_accepts_the_headers_we_accept() {
    if !gcc_ok() {
        return;
    }
    let headers = [
        "assert.h", "complex.h", "ctype.h", "errno.h", "fenv.h", "float.h", "inttypes.h", "limits.h", "locale.h", "math.h", "setjmp.h", "signal.h", "stdarg.h", "stdatomic.h", "stdbool.h", "stddef.h",
        "stdint.h", "stdio.h", "stdlib.h", "string.h", "tgmath.h", "threads.h", "time.h", "uchar.h", "wchar.h", "wctype.h", "unistd.h", "fcntl.h", "pthread.h", "sys/types.h", "sys/stat.h",
        "sys/socket.h", "sys/mman.h", "netinet/in.h", "arpa/inet.h", "dirent.h", "poll.h", "regex.h", "sched.h", "termios.h", "netdb.h", "immintrin.h",
    ];
    let mut fails = Vec::new();
    for (mn, std) in STD_MODES {
        for h in headers {
            let p = scratch(&format!("h_{}_{}.c", mn, h.replace(['/', '.'], "_")));
            std::fs::write(&p, format!("#include <{}>\n", h)).unwrap();
            if !gcc_accepts(&p, &format!("-std={}", gcc_std(mn))) {
                continue;
            }
            if let Err(e) = parses(&p, std) {
                fails.push(format!("[{}] {}: {}", mn, h, e));
            }
        }
    }
    assert!(fails.is_empty(), "{} headers gcc takes that we reject:\n{}", fails.len(), fails.join("\n"));
}

/// Every header under /usr/include, one at a time: slow, so run by hand
/// (`-- --ignored sweep`). `EPITOME_CC_STD` picks the mode.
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
    let mn = std::env::var("EPITOME_CC_STD").unwrap_or_else(|_| "gnu17".into());
    let std = STD_MODES.iter().find(|m| m.0 == mn).unwrap().1;
    let root = std::path::Path::new("/usr/include");
    let mut hs = Vec::new();
    walk(root, &mut hs);
    hs.sort();
    let (mut ok, mut skipped, mut bad) = (0, 0, Vec::new());
    for h in &hs {
        let rel = h.strip_prefix(root).unwrap().to_string_lossy().into_owned();
        let p = scratch("sweep.c");
        std::fs::write(&p, format!("#include <{}>\n", rel)).unwrap();
        if !gcc_accepts(&p, &format!("-std={}", gcc_std(&mn))) {
            skipped += 1;
            continue;
        }
        match parses(&p, std) {
            Ok(()) => ok += 1,
            Err(e) => bad.push(format!("{}: {}", rel, e)),
        }
    }
    eprintln!("mode {}: {} parse, {} skipped (gcc rejects), {} rejected by us", mn, ok, skipped, bad.len());
    for b in bad.iter().take(40) {
        eprintln!("  {}", b);
    }
    assert!(bad.is_empty());
}
