//! `printf` calls that are `puts` or `putchar` (`libcalls.rs`).

use epitome_opt::pipeline::{self, Options};

const SRC: &str = r#"
@hello = private unnamed_addr constant [7 x i8] c"hello\0A\00"
@nl = private unnamed_addr constant [2 x i8] c"\0A\00"
@s = private unnamed_addr constant [4 x i8] c"%s\0A\00"
@c = private unnamed_addr constant [3 x i8] c"%c\00"
@bare = private unnamed_addr constant [3 x i8] c"hi\00"
@fmt = private unnamed_addr constant [4 x i8] c"%d\0A\00"

declare i32 @printf(ptr, ...)

define i32 @f(ptr %p, i32 %ch) {
  %a = call i32 (ptr, ...) @printf(ptr @hello)
  %b = call i32 (ptr, ...) @printf(ptr @nl)
  %c = call i32 (ptr, ...) @printf(ptr @s, ptr %p)
  %d = call i32 (ptr, ...) @printf(ptr @c, i32 %ch)
  %e = call i32 (ptr, ...) @printf(ptr @bare)
  %g = call i32 (ptr, ...) @printf(ptr @fmt, i32 %ch)
  %h = call i32 (ptr, ...) @printf(ptr @hello)
  ret i32 %h
}
"#;

fn optimise(src: &str, opts: &Options) -> (String, pipeline::Report) {
    let mut m = epitome_ir::parse_module(src).unwrap();
    let report = pipeline::run(&mut m, opts);
    (m.to_string(), report)
}

#[test]
fn printf_becomes_puts_and_putchar_where_the_result_is_unused() {
    let (out, report) = optimise(SRC, &Options::default());
    assert_eq!(report.libcalls, 4, "{out}");
    assert!(out.contains("call i32 @puts(ptr @.str.puts."), "{out}");
    assert!(out.contains("@putchar(i32 10)"), "{out}");
    assert!(out.contains("@puts(ptr %p)"), "{out}");
    assert!(out.contains("@putchar(i32 %ch)"), "{out}");
    // Left alone: no newline, a directive, and a result that is used.
    assert!(out.contains("@printf(ptr @bare)"), "{out}");
    assert!(out.contains("@printf(ptr @fmt, i32 %ch)"), "{out}");
    assert!(out.contains("@printf(ptr @hello)"), "{out}");
}

#[test]
fn the_pass_can_be_turned_off() {
    let (out, report) = optimise(SRC, &Options { libcalls: false, ..Options::default() });
    assert_eq!(report.libcalls, 0);
    assert!(!out.contains("@puts"), "{out}");
}

#[test]
fn another_printf_is_left_alone() {
    // Not the C library's: it does not take (ptr, ...) and return i32.
    let src = "@x = private constant [3 x i8] c\"a\\0A\\00\"\ndeclare void @printf(ptr)\ndefine void @g() {\n  call void @printf(ptr @x)\n  ret void\n}\n";
    let (out, report) = optimise(src, &Options::default());
    assert_eq!(report.libcalls, 0, "{out}");
}

const LIB: &str = r#"
declare i64 @strlen(ptr)
declare i32 @abs(i32)
declare ptr @malloc(i64)
declare void @free(ptr)
declare void @other(ptr)
declare i64 @memcmp(ptr, ptr, i32)

define i64 @f(ptr %p, i32 %x) {
  %a = call i64 @strlen(ptr %p)
  %dead = call i64 @strlen(ptr %p)
  %c = call i32 @abs(i32 %x)
  %d = call i32 @abs(i32 %x)
  %t = zext i32 %c to i64
  %u = zext i32 %d to i64
  %v = add i64 %a, %t
  %w = add i64 %v, %u
  ret i64 %w
}
"#;

#[test]
fn library_declarations_get_their_attributes() {
    let (out, report) = optimise(LIB, &Options::default());
    assert!(out.contains("declare i64 @strlen(ptr readonly nocapture) nounwind willreturn memory(argmem: read)"), "{out}");
    assert!(out.contains("declare i32 @abs(i32) nounwind willreturn memory(none)"), "{out}");
    assert!(out.contains("declare noalias ptr @malloc(i64)"), "{out}");
    // Another function's name, and a type that is not the library's
    // (memcmp's length is a size_t, not an i32), are left alone.
    assert!(out.contains("declare void @other(ptr)\n"), "{out}");
    assert!(out.contains("declare i64 @memcmp(ptr, ptr, i32)\n"), "{out}");
    assert!(report.libfuncs >= 4, "{out}");
}

#[test]
fn what_the_attributes_allow() {
    let (out, _) = optimise(LIB, &Options::default());
    // The unused strlen goes; the two abs calls are one.
    assert_eq!(out.matches("call i64 @strlen").count(), 1, "{out}");
    assert_eq!(out.matches("call i32 @abs").count(), 1, "{out}");
}

#[test]
fn without_libfuncs_nothing_is_assumed() {
    let (out, report) = optimise(LIB, &Options { libfuncs: false, ..Options::default() });
    assert_eq!(report.libfuncs, 0);
    assert!(out.contains("declare i64 @strlen(ptr)\n"), "{out}");
    assert_eq!(out.matches("call i64 @strlen").count(), 2, "{out}");
    assert_eq!(out.matches("call i32 @abs").count(), 2, "{out}");
}

const FOLD: &str = r#"
@a = private constant [6 x i8] c"hello\00"
@b = private constant [6 x i8] c"help!\00"
@m = private global [6 x i8] c"hello\00"
declare i64 @strlen(ptr)
declare i32 @strcmp(ptr, ptr)
declare i32 @strncmp(ptr, ptr, i64)
declare i32 @memcmp(ptr, ptr, i64)

define i64 @all(ptr %p) {
  %n = call i64 @strlen(ptr @a)
  %m = call i64 @strlen(ptr getelementptr (i8, ptr @a, i64 2))
  %c = call i32 @strcmp(ptr @a, ptr @b)
  %d = call i32 @strncmp(ptr @a, ptr @b, i64 3)
  %e = call i32 @memcmp(ptr @b, ptr @a, i64 4)
  %cs = sext i32 %c to i64
  %ds = sext i32 %d to i64
  %es = sext i32 %e to i64
  %s1 = add i64 %n, %m
  %s2 = add i64 %s1, %cs
  %s3 = add i64 %s2, %ds
  %s4 = add i64 %s3, %es
  ret i64 %s4
}

; Left alone: past the bytes, not a constant, a variable global.
define i64 @kept(ptr %p) {
  %a = call i32 @memcmp(ptr @b, ptr @a, i64 40)
  %b = call i64 @strlen(ptr %p)
  %c = call i64 @strlen(ptr @m)
  %as = sext i32 %a to i64
  %s = add i64 %as, %b
  %t = add i64 %s, %c
  ret i64 %t
}
"#;

#[test]
fn library_calls_on_constant_strings_are_worked_out() {
    let (out, _) = optimise(FOLD, &Options::default());
    // 5 + 3 + (-1) + 0 + 1
    assert!(out.contains("ret i64 8"), "{out}");
    let kept = &out[out.find("define i64 @kept").unwrap()..];
    assert!(kept.contains("@memcmp(ptr @b, ptr @a, i64 40)"), "{out}");
    assert!(kept.contains("@strlen(ptr %p)"), "{out}");
    assert!(kept.contains("@strlen(ptr @m)"), "{out}");
}

#[test]
fn memory_functions_become_intrinsics() {
    let src = r#"
declare ptr @memcpy(ptr, ptr, i64)
declare ptr @memmove(ptr, ptr, i64)
declare ptr @memset(ptr, i32, i64)
define ptr @f(ptr %d, ptr %s, i64 %n, i32 %c) {
  %a = call ptr @memcpy(ptr %d, ptr %s, i64 %n)
  %b = call ptr @memmove(ptr %a, ptr %s, i64 8)
  %e = call ptr @memset(ptr %b, i32 321, i64 %n)
  %g = call ptr @memset(ptr %e, i32 %c, i64 %n)
  ret ptr %g
}
"#;
    let (out, report) = optimise(src, &Options::default());
    assert_eq!(report.libcalls, 3, "{out}");
    assert!(out.contains("@llvm.memcpy.p0.p0.i64(ptr %d, ptr %s, i64 %n, i1 false)"), "{out}");
    assert!(out.contains("@llvm.memmove.p0.p0.i64(ptr %d, ptr %s, i64 8, i1 false)"), "{out}");
    // 321 is the byte 65; a byte that is not constant stays a library call.
    assert!(out.contains("@llvm.memset.p0.i64(ptr %d, i8 65, i64 %n, i1 false)"), "{out}");
    assert!(out.contains("@memset(ptr %d, i32 %c, i64 %n)"), "{out}");
}

const ALLOC: &str = r#"
declare ptr @malloc(i64)
declare ptr @memset(ptr, i32, i64)
declare void @free(ptr)
declare void @use(ptr)

define ptr @zeroed(i64 %n) {
  %p = call ptr @malloc(i64 %n)
  %q = call ptr @memset(ptr %p, i32 0, i64 %n)
  ret ptr %p
}

define void @scratch(i64 %n) {
  %p = call ptr @malloc(i64 %n)
  store i32 1, ptr %p
  %q = call ptr @memset(ptr %p, i32 7, i64 %n)
  call void @free(ptr %p)
  ret void
}

define void @unused() {
  %p = call ptr @malloc(i64 16)
  ret void
}

define ptr @kept(i64 %n) {
  %p = call ptr @malloc(i64 %n)
  %q = call ptr @memset(ptr %p, i32 0, i64 8)
  call void @use(ptr %p)
  ret ptr %p
}

define i8 @read(i64 %n) {
  %p = call ptr @malloc(i64 %n)
  %v = load i8, ptr %p
  call void @free(ptr %p)
  ret i8 %v
}

define void @nullfree() {
  call void @free(ptr null)
  ret void
}
"#;

fn body<'a>(out: &'a str, name: &str) -> &'a str {
    let at = out.find(&format!("define {name}")).unwrap_or_else(|| panic!("no {name} in\n{out}"));
    let rest = &out[at..];
    // Without the signature line, whose name may say "free" or "malloc".
    let rest = &rest[rest.find('\n').unwrap()..];
    &rest[..rest.find("\n}").unwrap()]
}

#[test]
fn malloc_then_memset_to_zero_is_calloc() {
    let (out, _) = optimise(ALLOC, &Options::default());
    assert!(body(&out, "ptr @zeroed").contains("@calloc(i64 1, i64 %n)"), "{out}");
    assert!(!body(&out, "ptr @zeroed").contains("malloc"), "{out}");
    // Another length, and a pointer used after: stays a malloc and a memset.
    let kept = body(&out, "ptr @kept");
    assert!(kept.contains("@malloc(i64 %n)") && kept.contains("@llvm.memset"), "{out}");
}

#[test]
fn allocations_nothing_reads_go() {
    let (out, _) = optimise(ALLOC, &Options::default());
    for f in ["void @scratch", "void @unused", "void @nullfree"] {
        let b = body(&out, f);
        assert!(!b.contains("malloc") && !b.contains("free") && !b.contains("memset") && !b.contains("store"), "{f}: {out}");
    }
}

#[test]
fn an_allocation_that_is_read_stays() {
    let (out, _) = optimise(ALLOC, &Options::default());
    let read = body(&out, "i8 @read");
    assert!(read.contains("@malloc") && read.contains("@free"), "{out}");
}

#[test]
fn no_calloc_is_left_declared_when_none_is_used() {
    let src = "declare ptr @malloc(i64)\ndeclare void @use(ptr)\ndefine void @f(i64 %n) {\n  %p = call ptr @malloc(i64 %n)\n  call void @use(ptr %p)\n  ret void\n}\n";
    let (out, _) = optimise(src, &Options::default());
    assert!(!out.contains("calloc"), "{out}");
}

#[test]
fn allocation_changes_need_libfuncs() {
    let (out, _) = optimise(ALLOC, &Options { libfuncs: false, ..Options::default() });
    assert!(out.contains("@malloc") && !out.contains("calloc"), "{out}");
    assert_eq!(out.matches("call ptr @malloc").count(), 5, "{out}");
}
