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
