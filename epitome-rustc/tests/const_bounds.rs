//! `[const]` bounds (`tests/const_bounds/`) are taken: type checking finds
//! no error in a program that relies on them. With rust-src.

use std::process::Command;

#[test]
fn conditional_const_bounds_are_taken() {
    if epitome_rustc::sysroot::rust_src().is_none() {
        eprintln!("no rust-src: skipped");
        return;
    }
    let out = Command::new(env!("CARGO_BIN_EXE_epitome-rustc"))
        .args(["--std", "--typeck", "tests/const_bounds/conditional.rs"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap();
    let said = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    assert!(out.status.success(), "{said}");
}
