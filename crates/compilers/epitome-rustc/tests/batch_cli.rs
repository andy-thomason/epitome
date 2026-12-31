//! `epitome-rustc --batch`: several test files type checked in one process,
//! a line each, in order.

use std::process::Command;

#[test]
fn batch_prints_a_line_per_file() {
    let have_std = std::env::var_os("EPITOME_RUST").is_some() || epitome_rustc::sysroot::rust_src().is_some();
    if !have_std {
        eprintln!("no rust-src and no EPITOME_RUST: skipped");
        return;
    }
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("batch_cli");
    std::fs::create_dir_all(&dir).unwrap();
    let files = [
        ("clean.rs", "fn main() { let _x: u32 = 1; }\n"),
        ("mismatch.rs", "fn main() {\n    let _x: u32 = \"a\";\n}\n"),
        ("method.rs", "fn main() {\n    let x = 1u32;\n    x.nope();\n}\n"),
    ];
    let mut list = String::from("# three files\n");
    for (name, text) in files {
        std::fs::write(dir.join(name), text).unwrap();
        list += &format!("{}\n", dir.join(name).display());
    }
    let list_path = dir.join("list.txt");
    std::fs::write(&list_path, list).unwrap();
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_epitome-rustc"));
    cmd.args(["--batch"]).arg(&list_path).args(["--std", "--typeck", "--jobs", "1"]);
    if let Some(r) = std::env::var_os("EPITOME_RUST") {
        cmd.env("EPITOME_RUST", r);
    }
    let out = cmd.output().unwrap();
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines.len(), 3, "{text}\n{}", String::from_utf8_lossy(&out.stderr));
    let at = |n: &str| dir.join(n).display().to_string();
    assert_eq!(lines[0], format!("{}: ok", at("clean.rs")));
    assert_eq!(lines[1], format!("{}: E0308@2", at("mismatch.rs")));
    assert_eq!(lines[2], format!("{}: E0599@3", at("method.rs")));
}
