//! Behaviour that needs no oracle: exact output, diagnostics, C23 features.

use epitome_cc::pp::{Options, Preprocessor, Std, render};
use epitome_cc::source::Severity;
use std::path::PathBuf;

fn run_with(src: &str, std: Std) -> (String, Vec<String>) {
    let mut pp = Preprocessor::new(Options { std, ..Options::default() });
    let toks = pp.preprocess_str("t.c", src);
    let diags = pp.diags.iter().map(|d| format!("{}: {}", d.sev, d.msg)).collect();
    (render(&toks, std.c23()), diags)
}

fn run(src: &str) -> (String, Vec<String>) {
    run_with(src, Std::Gnu17)
}

fn errors(src: &str) -> Vec<String> {
    run(src).1.into_iter().filter(|d| d.starts_with("error")).collect()
}

#[test]
fn exact_text() {
    let (out, d) = run("#define sq(x) ((x)*(x))\nint a = sq(1+2);\n\n\nint b;   // c\n/* c */ int  c ;\n");
    assert_eq!(out, "int a = ((1+2)*(1+2));\nint b;\nint c ;\n");
    assert!(d.is_empty());
}

#[test]
fn spacing_avoids_accidental_tokens() {
    let (out, _) = run("#define E\n#define P +\n#define M -\nx = a P P b; y = a M M b; z = E+E+; w = a E b\n");
    assert_eq!(out, "x = a + + b; y = a - - b; z = + +; w = a b\n");
}

#[test]
fn multiline_invocation_keeps_following_lines() {
    let (out, _) = run("#define f(a,b) a+b\nf(1,\n  2) after\nnext\n");
    assert_eq!(out, "1+2 after\nnext\n");
}

#[test]
fn function_macro_name_without_parens_is_left_alone() {
    let (out, d) = run("#define f(x) x\nf + f\nf\n#define g 1\nf g\n");
    assert_eq!(out, "f + f\nf\nf 1\n");
    assert!(d.is_empty());
}

#[test]
fn dm_lists_definitions() {
    let mut pp = Preprocessor::new(Options { predefined: false, ..Options::default() });
    pp.preprocess_str("t.c", "#define A 1 +  2\n#define F(x, ...) x ## __VA_ARGS__\n#define G(a...) a\n#define H() h\n");
    assert_eq!(pp.macro_defs(), ["#define A 1 + 2", "#define F(x, ...) x ## __VA_ARGS__", "#define G(a...) a", "#define H() h"]);
}

#[test]
fn diagnostics() {
    assert_eq!(errors("#error stop here\n"), ["error: #error stop here"]);
    assert!(run("#warning careful\n").1[0].starts_with("warning: #warning careful"));
    assert!(errors("#if 1\nx\n")[0].contains("unterminated conditional"));
    assert!(errors("#else\n")[0].contains("#else without #if"));
    assert!(errors("#endif\n")[0].contains("#endif without #if"));
    assert!(errors("#if 1\n#else\n#else\n#endif\n")[0].contains("#else after #else"));
    assert!(errors("#frobnicate\n")[0].contains("invalid preprocessing directive #frobnicate"));
    assert!(errors("#define f(x) x\nf(1,2)\n")[0].contains("passed 2 arguments, but takes just 1"));
    assert!(errors("#define f(x,y) x\nf(1)\n")[0].contains("requires 2 arguments, but only 1 given"));
    assert!(errors("#define f(x) x\nf(1\n")[0].contains("unterminated argument list"));
    assert!(errors("#define f(x) #y\n")[0].contains("'#' is not followed by a macro parameter"));
    assert!(errors("#define f ## x\n")[0].contains("'##' cannot appear at either end"));
    assert!(errors("#define defined 1\n")[0].contains("\"defined\" cannot be used as a macro name"));
    assert!(errors("#define f(x,x) x\n")[0].contains("duplicate macro parameter"));
    assert!(errors("#define c(a,b) a##b\nc(+,-)\n")[0].contains("does not give a valid preprocessing token"));
    assert!(errors("#include <no/such/file.h>\n")[0].contains("No such file or directory"));
    assert!(errors("#include nothing\n")[0].contains("#include expects"));
    assert!(errors("#if 1/0\n#endif\n")[0].contains("division by zero"));
    assert!(errors("#if\n#endif\n")[0].contains("no expression"));
    assert!(errors("#if 1 +\n#endif\n")[0].contains("ends unexpectedly"));
    assert!(errors("#if 1.0\n#endif\n")[0].contains("floating constant"));
    assert!(errors("#if (1\n#endif\n")[0].contains("missing ')'"));
    assert!(errors("#if 1 2\n#endif\n")[0].contains("missing binary operator"));
    assert!(errors("#if defined\n#endif\n")[0].contains("requires an identifier"));
    assert!(errors("#ifdef\n#endif\n")[0].contains("no macro name"));
}

#[test]
fn redefinition_warns_only_when_different() {
    let (_, d) = run("#define A 1\n#define A 1\n");
    assert!(d.is_empty());
    let (_, d) = run("#define A 1\n#define A 2\n");
    assert_eq!(d, ["warning: \"A\" redefined"]);
}

#[test]
fn unevaluated_parts_do_not_error() {
    assert!(errors("#if 0 && 1/0\n#endif\n#if 1 || 1/0\n#endif\n#if 1 ? 2 : 1/0\n#endif\n").is_empty());
    let (out, _) = run("#if 0\n#bogus directive\n#error no\n'unterminated\n#else\nok\n#endif\n");
    assert_eq!(out, "ok\n");
}

#[test]
fn errors_are_recovered_from() {
    let (out, d) = run("#error one\nx\n#frobnicate\ny\n");
    assert_eq!(out, "x\ny\n");
    assert_eq!(d.len(), 2);
}

#[test]
fn nested_conditionals_in_skipped_groups() {
    let (out, d) = run("#if 0\n#if 1\n#else\n#endif\n#elif 1\nA\n#if 0\nB\n#elif 1\nC\n#else\nD\n#endif\n#else\nE\n#endif\n");
    assert_eq!(out, "A\nC\n");
    assert!(d.is_empty());
}

#[test]
fn elif_after_taken_branch_is_not_evaluated() {
    assert!(errors("#if 1\n#elif 1/0\n#endif\n").is_empty());
    assert!(errors("#ifdef X\n#elif\n#endif\n").len() <= 1);
}

#[test]
fn recursive_include_stops() {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("pp");
    std::fs::create_dir_all(&dir).unwrap();
    let f = dir.join("self.c");
    std::fs::write(&f, "#include \"self.c\"\nx\n").unwrap();
    let mut pp = Preprocessor::new(Options::default());
    pp.preprocess_file(&f);
    assert!(pp.diags.iter().any(|d| d.sev == Severity::Error && d.msg.contains("nested depth")));
}

#[test]
fn include_guards_and_pragma_once_skip_the_file() {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("pp");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("g.h"), "#ifndef G_H\n#define G_H\nint g;\n#endif\n").unwrap();
    std::fs::write(dir.join("o.h"), "#pragma once\nint o;\n").unwrap();
    std::fs::write(dir.join("m.c"), "#include \"g.h\"\n#include \"g.h\"\n#include \"o.h\"\n#include \"o.h\"\n#undef G_H\n#include \"g.h\"\n").unwrap();
    let mut pp = Preprocessor::new(Options::default());
    let toks = pp.preprocess_file(&dir.join("m.c"));
    assert_eq!(render(&toks, false), "int g;\nint o;\nint g;\n");
}

#[test]
fn c23_features() {
    let (out, d) = run_with("#if true && !false\nyes\n#endif\n#ifdef Q\n#elifdef __STDC__\nelifdef\n#endif\n#ifdef Q\n#elifndef Z\nelifndef\n#endif\nx = 1'000'000 + 0b1'1;\na::b\n", Std::Gnu23);
    assert_eq!(out, "yes\nelifdef\nelifndef\nx = 1'000'000 + 0b1'1;\na::b\n");
    assert!(d.is_empty(), "{:?}", d);
    // In C17 `true` is an ordinary identifier, so 0.
    let (out, _) = run_with("#if true\nyes\n#else\nno\n#endif\n", Std::Gnu17);
    assert_eq!(out, "no\n");
    let (out, _) = run_with("__STDC_VERSION__\n", Std::C23);
    assert_eq!(out, "202311L\n");
    let (out, _) = run_with("__STDC_VERSION__ __STRICT_ANSI__\n", Std::C11);
    assert_eq!(out, "201112L 1\n");
    let (out, _) = run_with("__STRICT_ANSI__ linux unix\n", Std::Gnu11);
    assert_eq!(out, "__STRICT_ANSI__ 1 1\n");
}

#[test]
fn va_opt_and_comma_elision_forms() {
    let (out, d) = run_with("#define F(a, ...) f(a __VA_OPT__(,) __VA_ARGS__)\nF(1) F(1,2) F(1,2,3) F(1,)\n#define G(a,...) g(a,##__VA_ARGS__)\nG(1) G(1,) G(1,2)\n", Std::Gnu23);
    assert_eq!(out.replace(' ', ""), "f(1)f(1,2)f(1,2,3)f(1)\ng(1)g(1)g(1,2)\n");
    assert!(d.is_empty());
}

#[test]
fn string_and_stringize_escapes() {
    let (out, _) = run("#define S(x) #x\nS(\"a\\n\" 'b' \\ c)\n");
    assert_eq!(out, "\"\\\"a\\\\n\\\" 'b' \\ c\"\n");
}

#[test]
fn gcc13_has_no_feature_or_extension_operators() {
    let (out, _) = run("#ifdef __has_feature\nyes\n#endif\n#ifdef __has_extension\nyes\n#endif\n#if __has_feature(x)\nyes\n#endif\nno\n");
    assert_eq!(out, "no\n");
}

#[test]
fn has_attribute_and_builtin() {
    let (out, _) = run("#if __has_attribute(noreturn) && __has_attribute(__noreturn__) && !__has_attribute(nonesuch)\nattr\n#endif\n#if __has_builtin(__builtin_expect)\nbuiltin\n#endif\n#ifdef __has_include\nhas_include\n#endif\n");
    assert_eq!(out, "attr\nbuiltin\nhas_include\n");
}

mod lexer {
    use epitome_cc::lexer::{Dialect, Kind, SourceText, Token, lex_tokens};

    fn lex<'a>(src: &'a SourceText, d: Dialect) -> Vec<Token<'a>> {
        lex_tokens(src, d).into_iter().filter(|t| !t.is_newline()).collect()
    }

    #[test]
    fn tokens_are_slices_of_the_source() {
        let st = SourceText::new("int x = 0x1p-3 + L\"s\"; // c\n", Dialect::default());
        let toks = lex(&st, Dialect::default());
        let spelled: Vec<&str> = toks.iter().map(|t| t.text()).collect();
        assert_eq!(spelled, ["int", "x", "=", "0x1p-3", "+", "L\"s\"", ";"]);
        let kinds: Vec<Kind> = toks.iter().map(|t| t.kind()).collect();
        assert_eq!(kinds, [Kind::Ident, Kind::Ident, Kind::Punct, Kind::Number, Kind::Punct, Kind::Str, Kind::Punct]);
        // A slice of the text itself, not a copy.
        let base = st.text().as_ptr() as usize;
        assert!(toks.iter().all(|t| (t.0.as_ptr() as usize) >= base && (t.0.as_ptr() as usize) < base + st.text().len()));
    }

    #[test]
    fn touching_comes_from_addresses() {
        let st = SourceText::new("a+b + c/**/d x->y\n", Dialect::default());
        let t = lex(&st, Dialect::default());
        assert!(t[0].touches(t[1]) && t[1].touches(t[2])); // a+b
        assert!(!t[2].touches(t[3])); // b +
        assert!(!t[4].touches(t[5])); // c /**/ d: a comment between is not touching
        assert!(t[6].touches(t[7]) && t[7].touches(t[8])); // x->y: `->` is one token
        assert_eq!(t[7].text(), "->");
    }

    #[test]
    fn line_numbers_count_splices() {
        let st = SourceText::new("a\nb \\\nc d\ne\n", Dialect::default());
        let t = lex(&st, Dialect::default());
        let lines: Vec<u32> = t.iter().map(|t| st.line(*t)).collect();
        assert_eq!(lines, [1, 2, 3, 3, 4]);
    }

    #[test]
    fn dialect_changes_tokens() {
        let c17 = Dialect::default();
        let c23 = Dialect { c23: true, trigraphs: false };
        let s = SourceText::new("1'000 a::b\n", c23);
        let t: Vec<&str> = lex(&s, c23).iter().map(|t| t.text()).collect();
        assert_eq!(t, ["1'000", "a", "::", "b"]);
        let s = SourceText::new("a::b\n", c17);
        let t: Vec<&str> = lex(&s, c17).iter().map(|t| t.text()).collect();
        assert_eq!(t, ["a", ":", ":", "b"]);
        let tri = Dialect { c23: false, trigraphs: true };
        let s = SourceText::new("??=define X ??( ??)\n", tri);
        assert_eq!(s.text(), "#define X [ ]\n");
    }

    #[test]
    fn header_names_only_where_they_can_be() {
        let d = Dialect::default();
        let s = SourceText::new("#include <a/b.h>\nx < y > z\n#if __has_include(<q.h>)\n#endif\n", d);
        let t: Vec<(String, Kind)> = lex(&s, d).iter().map(|t| (t.text().to_string(), t.kind())).collect();
        assert!(t.contains(&("<a/b.h>".to_string(), Kind::HeaderName)));
        assert!(t.contains(&("<q.h>".to_string(), Kind::HeaderName)));
        assert!(t.contains(&("<".to_string(), Kind::Punct)));
    }
}

#[test]
fn too_many_files_is_an_error_not_wrong_lines() {
    use epitome_cc::source::MAX_FILES;
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("pp_many");
    std::fs::create_dir_all(&dir).unwrap();
    for i in 0..4 {
        std::fs::write(dir.join(format!("h{}.h", i)), format!("int h{};\n", i)).unwrap();
    }
    std::fs::write(dir.join("m.c"), "#include \"h0.h\"\n#include \"h1.h\"\n#include \"h2.h\"\n#include \"h3.h\"\nint end;\n").unwrap();
    let mut pp = Preprocessor::new(Options::default());
    // Use up all but two of the file numbers; the main file takes one of them.
    while pp.files.len() < MAX_FILES - 2 {
        pp.files.add("<filler>");
    }
    let toks = pp.preprocess_file(&dir.join("m.c"));
    let errs: Vec<&String> = pp.diags.iter().filter(|d| d.sev == Severity::Error).map(|d| &d.msg).collect::<Vec<_>>().into_iter().collect();
    assert!(errs.iter().any(|m| m.contains("too many source files")), "{:?}", errs);
    // The files that fitted are in the output, with their own lines.
    let out = render(&toks, false);
    assert!(out.contains("int h0;"), "{}", out);
    assert!(!out.contains("int h3;"), "{}", out);
    assert!(out.contains("int end;"));
    let end = toks.iter().find(|t| t.text() == "end").unwrap();
    assert_eq!(end.loc().line, 5);
    assert!((end.loc().file as usize) < MAX_FILES);
}

#[test]
fn the_command_line_uses_one_file_number() {
    let mut pp = Preprocessor::new(Options::default());
    let before = pp.files.len();
    pp.define("A=1");
    pp.define("B=2");
    pp.define("C");
    assert_eq!(pp.files.len(), before);
    assert!(before <= 2);
}
