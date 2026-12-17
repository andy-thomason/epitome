//! Procedural macros' hygiene is rustc's.
//!
//! `tests/proc_macro/hyg.rs` has macros that write names with
//! `Span::call_site()`, `mixed_site()` and `located_at`/`resolved_at`.
//! Each case below is a function that uses them; rustc (the toolchain's) and
//! Epitome each check it, and must agree whether it is accepted. The test
//! is skipped without a `rustc` that can build a proc-macro crate.
//!
//! `Span::def_site()` is not tried: rustc keeps it unstable. Epitome gives
//! it the mixed site's hygiene.

use std::path::PathBuf;
use std::process::Command;

/// (name, a function body, whether it is accepted)
const CASES: &[(&str, &str, bool)] = &[
    ("call-site local is seen", "hyg::local_call!(); let _: u8 = x;", true),
    ("mixed-site local is not seen", "hyg::local_mixed!(); let _: u8 = x;", false),
    ("a name from the user is seen", "hyg::local_named!(x); let _: u8 = x;", true),
    ("call-site local shadows the user's", "let a: u8 = 1; hyg::shadow_call!(); let _: u8 = a;", false),
    ("mixed-site local does not shadow", "let a: u8 = 1; hyg::shadow_mixed!(); let _: u8 = a;", true),
    ("mixed-site locals work inside", "let _: u8 = hyg::tmp_mixed!();", true),
    ("call-site name sees the user's local", "let a: u8 = 1; let _: u8 = hyg::use_a_call!();", true),
    ("mixed-site name does not", "let a: u8 = 1; let _: u8 = hyg::use_a_mixed!();", false),
    ("mixed-site items are the user's", "let _: u8 = hyg::call_helper_mixed!();", true),
    ("located_at keeps the hygiene", "hyg::local_located!(); let _: u8 = x;", false),
    ("resolved_at takes the hygiene", "hyg::local_resolved_mixed!(); let _: u8 = x;", false),
    ("resolved_at to the call site", "hyg::local_resolved_call!(); let _: u8 = x;", true),
    ("expansions do not share", "hyg::set_t!(); let _: u8 = hyg::get_t!();", false),
];

fn source(body: &str) -> String {
    format!("fn helper() -> u8 {{ 1 }}\n#[allow(unused)]\nfn f() {{ {body} }}\n")
}

#[test]
fn macros_hygiene_is_rustcs() {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let work = std::env::temp_dir().join(format!("epitome-hygiene-{}", std::process::id()));
    std::fs::create_dir_all(&work).unwrap();
    let lib = work.join("libhyg.so");
    let built = Command::new("rustc")
        .current_dir(&dir)
        .args(["--edition", "2021", "--crate-type", "proc-macro", "--crate-name", "hyg", "-o"])
        .arg(&lib)
        .arg("tests/proc_macro/hyg.rs")
        .output();
    if !matches!(&built, Ok(o) if o.status.success()) {
        eprintln!("skipped: rustc cannot build the oracle macro crate");
        return;
    }
    let mut wrong = Vec::new();
    for (i, (name, body, accepted)) in CASES.iter().enumerate() {
        let file = work.join(format!("case{i}.rs"));
        std::fs::write(&file, source(body)).unwrap();
        let theirs = Command::new("rustc")
            .current_dir(&dir)
            .args(["--edition", "2021", "--crate-type", "lib", "--crate-name", "case", "--emit=metadata", "--extern"])
            .arg(format!("hyg={}", lib.display()))
            .arg("--out-dir")
            .arg(&work)
            .arg(&file)
            .output()
            .unwrap();
        let ours = Command::new(env!("CARGO_BIN_EXE_epitome-rustc"))
            .current_dir(&dir)
            .args(["--typeck", "--edition", "2021", "--extern", "hyg=tests/proc_macro/hyg.rs"])
            .arg(&file)
            .output()
            .unwrap();
        let (r, e) = (theirs.status.success(), ours.status.success());
        if r != *accepted || e != *accepted {
            wrong.push(format!("{name}: expected {accepted}, rustc {r}, epitome {e}"));
        }
    }
    let _ = std::fs::remove_dir_all(&work);
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
