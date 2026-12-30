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
