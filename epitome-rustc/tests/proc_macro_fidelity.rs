//! The `proc_macro` crate Epitome gives macros behaves as rustc's does.
//!
//! `tests/proc_macro/fidelity.rs` is a macro crate whose macros print what
//! they are given (`Display`, `Debug`, a walk of the tokens) and what the
//! `proc_macro` API does (literals, `FromStr`, groups). The same calls in
//! `use_fidelity.rs` are expanded by rustc (the toolchain's own) and by
//! Epitome, and the two outputs are compared, spans apart. The test is
//! skipped without a `rustc` that can build and run a proc-macro crate.
//!
//! Not matched yet: `Display` of a doc comment the macro leaves alone (rustc
//! shows it as `///`, Epitome as `#[doc = ..]`), and hygiene.

use std::path::PathBuf;
use std::process::Command;

fn normalise(text: &str) -> String {
    // A span is `span: #N` or `span: #N bytes(a..b)`; none are compared.
    let mut out = String::new();
    for line in text.lines() {
        let mut rest = line;
        while let Some(at) = rest.find("span: #") {
            out.push_str(&rest[..at]);
            out.push_str("span: S");
            let tail = &rest[at + 7..];
            let digits = tail.find(|c: char| !c.is_ascii_digit()).unwrap_or(tail.len());
            rest = &tail[digits..];
            if let Some(r) = rest.strip_prefix(" bytes(") {
                rest = r.find(')').map_or("", |i| &r[i + 1..]);
            }
        }
        out.push_str(rest);
        out.push('\n');
    }
    out
}

#[test]
fn macros_see_what_rustc_gives_them() {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let work = std::env::temp_dir().join(format!("epitome-fidelity-{}", std::process::id()));
    std::fs::create_dir_all(&work).unwrap();
    let lib = work.join("libfidelity.so");
    let built = Command::new("rustc")
        .current_dir(&dir)
        .args(["--edition", "2021", "--crate-type", "proc-macro", "--crate-name", "fidelity", "-o"])
        .arg(&lib)
        .arg("tests/proc_macro/fidelity.rs")
        .output();
    if !matches!(&built, Ok(o) if o.status.success()) {
        eprintln!("skipped: rustc cannot build the oracle macro crate");
        return;
    }
    let theirs = Command::new("rustc")
        .current_dir(&dir)
        .args(["--edition", "2021", "--crate-type", "lib", "--crate-name", "use_fidelity", "--extern"])
        .arg(format!("fidelity={}", lib.display()))
        .arg("-o")
        .arg(work.join("use.rlib"))
        .arg("tests/proc_macro/use_fidelity.rs")
        .output()
        .unwrap();
    assert!(theirs.status.success(), "rustc: {}", String::from_utf8_lossy(&theirs.stderr));
    let ours = Command::new(env!("CARGO_BIN_EXE_epitome-rustc"))
        .current_dir(&dir)
        .args(["--edition", "2021", "--extern", "fidelity=tests/proc_macro/fidelity.rs", "tests/proc_macro/use_fidelity.rs"])
        .output()
        .unwrap();
    assert!(ours.status.success(), "epitome-rustc: {}", String::from_utf8_lossy(&ours.stderr));
    let _ = std::fs::remove_dir_all(&work);
    let (want, got) = (normalise(&String::from_utf8_lossy(&theirs.stdout)), normalise(&String::from_utf8_lossy(&ours.stdout)));
    if want != got {
        let (w, g): (Vec<_>, Vec<_>) = (want.lines().collect(), got.lines().collect());
        let at = (0..w.len().max(g.len())).find(|&i| w.get(i) != g.get(i)).unwrap();
        panic!("output differs from rustc's at line {}:\n  rustc: {:?}\n  ours:  {:?}", at + 1, w.get(at), g.get(at));
    }
}
