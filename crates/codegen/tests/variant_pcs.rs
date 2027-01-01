//! Functions that take or return scalable values are marked in ELF
//! (`.variant_pcs`, `STO_AARCH64_VARIANT_PCS`), so that a dynamic linker
//! does not bind calls of them lazily: defined, by another name, and
//! referred to. In the object, in the assembly, and in the assembly
//! assembled.
use epitome_codegen::target::Target;
use epitome_codegen::{Options, compile, elf};

const IR: &str = r#"
declare <vscale x 4 x i32> @called(<vscale x 4 x i32>)
declare void @stored(<vscale x 4 x i1>)
declare void @unused(<vscale x 4 x i1>)
declare i32 @plain(i32)
@table = global ptr @stored
@other_name = alias <vscale x 4 x i32> (<vscale x 4 x i32>), ptr @vector
@plain_name = alias i32 (i32), ptr @scalar

define <vscale x 4 x i32> @vector(<vscale x 4 x i32> %x) #0 {
  %r = call <vscale x 4 x i32> @called(<vscale x 4 x i32> %x)
  ret <vscale x 4 x i32> %r
}
define void @predicate(<vscale x 16 x i1> %p) #0 {
  ret void
}
define internal <vscale x 4 x i32> @local(<vscale x 4 x i32> %x) #0 {
  ret <vscale x 4 x i32> %x
}
define i32 @scalar(i32 %x) #0 {
  %r = call i32 @plain(i32 %x)
  %v = call <vscale x 4 x i32> @local(<vscale x 4 x i32> zeroinitializer)
  %e = extractelement <vscale x 4 x i32> %v, i64 0
  %s = add i32 %r, %e
  ret i32 %s
}
attributes #0 = { "target-features"="+sve" }
"#;

const MARKED: [&str; 6] = ["called", "local", "other_name", "predicate", "stored", "vector"];

fn marked(file: &[u8]) -> Vec<String> {
    let f = elf::read(file).unwrap();
    let all: Vec<_> = f.symbols.iter().map(|s| s.name.as_str()).collect();
    assert!(all.contains(&"scalar") && all.contains(&"plain") && all.contains(&"plain_name"), "{all:?}");
    // (One nothing refers to is not made an undefined symbol.)
    assert!(!all.contains(&"unused"), "{all:?}");
    let mut names: Vec<String> =
        f.symbols.iter().filter(|s| s.other & elf::STO_AARCH64_VARIANT_PCS != 0).map(|s| s.name.clone()).collect();
    names.sort();
    names
}

#[test]
fn scalable_functions_are_marked() {
    let t = Target::aarch64();
    let src = format!("target triple = \"aarch64-unknown-linux-gnu\"\n{IR}");
    let c = compile(&t, &mut epitome_ir::parse_module(&src).unwrap(), &Options::default()).unwrap();
    assert_eq!(marked(&c.object_file(&t).unwrap()), MARKED);
    assert_eq!(marked(&c.assembled(&t).unwrap().file(&t).unwrap()), MARKED);
    let mut lines: Vec<&str> = c.asm.lines().filter_map(|l| l.strip_prefix("\t.variant_pcs ")).collect();
    lines.sort();
    assert_eq!(lines, MARKED);
    // As a cache keeps it.
    let o = c.object(&t).unwrap();
    let back = epitome_codegen::object::Object::from_bytes(&o.to_bytes()).unwrap();
    assert_eq!(marked(&elf::write(&back, &t.machine).unwrap()), MARKED);
}

/// Mach-O has no such mark.
#[test]
fn not_in_mach_o() {
    let t = Target::aarch64();
    let src = format!("target triple = \"arm64-apple-macosx14.0.0\"\n{IR}");
    let c = compile(&t, &mut epitome_ir::parse_module(&src).unwrap(), &Options::default()).unwrap();
    assert!(c.variant_pcs.is_empty() && !c.asm.contains("variant_pcs"));
}
