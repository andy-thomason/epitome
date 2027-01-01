//! The standard library's crates, from the toolchain's rust-src: the
//! crates `std` is built from (`core`, `alloc`, `std` and those beside
//! them in `library/`, and the crates.io ones it vendors in
//! `library/vendor/`), with what rustc's bootstrap gives them that their
//! sources expect: the `rustc-dep-of-std` feature, and `STD_ENV_ARCH`.

use crate::lexer::Edition;
use crate::session::CrateRoot;
use std::path::{Path, PathBuf};

/// `library/` of the toolchain's rust-src, if it is installed.
pub fn rust_src() -> Option<PathBuf> {
    // Asked once: `rustc` (a rustup proxy) can fail to start when many
    // threads start it at the same time, and a compile asks for each host.
    static FOUND: std::sync::OnceLock<Option<PathBuf>> = std::sync::OnceLock::new();
    FOUND
        .get_or_init(|| {
            // `EPITOME_RUST_LIBRARY`: a `library/` to use in place of the toolchain's.
            if let Some(l) = std::env::var_os("EPITOME_RUST_LIBRARY").map(PathBuf::from)
                && l.join("std/src/lib.rs").exists()
            {
                return Some(l);
            }
            let out = std::process::Command::new("rustc").args(["--print", "sysroot"]).output().ok()?;
            let root = PathBuf::from(String::from_utf8(out.stdout).ok()?.trim());
            let lib = root.join("lib/rustlib/src/rust/library");
            lib.join("std/src/lib.rs").exists().then_some(lib)
        })
        .clone()
}

/// How rustc names a file of rust-src in panic locations: its prebuilt
/// `std` was compiled from `/rustc/<commit>/library/...`, so a path under
/// rust-src's `library/` becomes that one. Any other path is as it is.
pub fn remap(path: &str) -> String {
    static PREFIX: std::sync::OnceLock<Option<(String, String)>> = std::sync::OnceLock::new();
    let prefix = PREFIX.get_or_init(|| {
        let lib = rust_src()?;
        let out = std::process::Command::new("rustc").arg("-vV").output().ok()?;
        let text = String::from_utf8(out.stdout).ok()?;
        let hash = text.lines().find_map(|l| l.strip_prefix("commit-hash: "))?.trim().to_string();
        Some((lib.to_str()?.to_string(), format!("/rustc/{hash}/library")))
    });
    match prefix {
        Some((from, to)) if path.starts_with(from.as_str()) => format!("{to}{}", &path[from.len()..]),
        _ => path.to_string(),
    }
}

/// The library crate `name` (`core`, `alloc`) of `library` (rust-src's
/// `library/`), in the edition its `Cargo.toml` names.
pub fn library_crate(library: &Path, name: &str) -> CrateRoot {
    let dir = library.join(name);
    CrateRoot::new(name, dir.join("src/lib.rs")).edition(edition(&dir.join("Cargo.toml")))
}

/// The crates `std` needs, each before those that use it, from
/// `library` (rust-src's `library/`).
/// `unwind`: the panic runtime is `panic_unwind` (panics unwind), else
/// `panic_abort`.
pub fn std_crates(library: &Path, unwind: bool) -> Result<Vec<CrateRoot>, String> {
    let mut out = Vec::new();
    let mut add = |name: &str, dir: PathBuf| {
        let edition = edition(&dir.join("Cargo.toml"));
        out.push(CrateRoot::new(name, dir.join("src/lib.rs")).edition(edition));
    };
    add("core", library.join("core"));
    add("alloc", library.join("alloc"));
    for (name, dir) in [("libc", "libc"), ("cfg_if", "cfg-if"), ("hashbrown", "hashbrown"), ("rustc_demangle", "rustc-demangle"), ("adler2", "adler2"), ("memchr", "memchr"), ("miniz_oxide", "miniz_oxide"), ("gimli", "gimli"), ("object", "object"), ("addr2line", "addr2line")] {
        add(name, vendored(library, dir)?);
    }
    for name in ["std_detect", "unwind", if unwind { "panic_unwind" } else { "panic_abort" }, "std"] {
        add(name, library.join(name));
    }
    Ok(out)
}

/// The vendored `hashbrown`, built as `std` has it, for a test that names a
/// hash map or set: the batch loads only `core`, `alloc` and `std`, so
/// without it the contents of `HashMap` are of no type (and `Send` and the
/// like are not judged by them).
pub fn hashbrown_root() -> Option<CrateRoot> {
    let dir = vendored(&rust_src()?, "hashbrown").ok()?;
    let edition = edition(&dir.join("Cargo.toml"));
    let mut cfg = crate::cfg::CfgSet::host();
    for (n, v) in std_cfg() {
        match v {
            Some(v) => cfg.set_value(n, v),
            None => cfg.set(n),
        };
    }
    Some(CrateRoot::new("hashbrown", dir.join("src/lib.rs")).edition(edition).cfg(cfg))
}

/// The crates the core tests (`library/coretests`) use besides `std`:
/// their random numbers (`rand` without its default features,
/// `rand_xorshift`), each before those that use it.
pub fn test_crates(library: &Path) -> Result<Vec<CrateRoot>, String> {
    let mut out = Vec::new();
    for (name, dir) in [("rand_core", "rand_core"), ("rand", "rand"), ("rand_xorshift", "rand_xorshift")] {
        let dir = vendored(library, dir)?;
        let edition = edition(&dir.join("Cargo.toml"));
        out.push(CrateRoot::new(name, dir.join("src/lib.rs")).edition(edition));
    }
    Ok(out)
}

/// The `cfg` options `std`'s crates are built with (`rustc-dep-of-std` and
/// the features it turns on in `hashbrown`), as a name and, for
/// `name = value`, its value: the vendored crates' `rustc-dep-of-std`
/// feature, and `backtrace_in_libstd`, which `std`'s build script sets
/// (without `std`'s `backtrace` feature, its copy of `backtrace` then
/// symbolizes nothing, rather than through crates it does not have).
pub fn std_cfg() -> Vec<(&'static str, Option<&'static str>)> {
    vec![("feature", Some("rustc-dep-of-std")), ("feature", Some("nightly")), ("feature", Some("rustc-internal-api")), ("feature", Some("backtrace")), ("feature", Some("backtrace-trace-only")), ("feature", Some("core")), ("feature", Some("alloc")), ("feature", Some("read")), ("feature", Some("read-core")), ("feature", Some("read_core")), ("feature", Some("elf")), ("feature", Some("macho")), ("feature", Some("pe")), ("feature", Some("coff")), ("feature", Some("xcoff")), ("feature", Some("unaligned")), ("feature", Some("archive")), ("backtrace_in_libstd", None)]
}

/// The environment `std`'s sources read with `env!`, for a target whose
/// architecture is `arch` (`x86_64`).
pub fn std_env(arch: &str) -> Vec<(String, String)> {
    vec![("STD_ENV_ARCH".to_string(), arch.to_string())]
}

/// The directory of the vendored crate `name` (`library/vendor/name-x.y.z`).
fn vendored(library: &Path, name: &str) -> Result<PathBuf, String> {
    let vendor = library.join("vendor");
    let prefix = format!("{name}-");
    let mut found: Vec<PathBuf> = std::fs::read_dir(&vendor)
        .map_err(|e| format!("{}: {e}", vendor.display()))?
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            p.file_name()
                .and_then(|n| n.to_str())
                .and_then(|n| n.strip_prefix(&prefix))
                .is_some_and(|v| v.starts_with(|c: char| c.is_ascii_digit()))
        })
        .collect();
    found.sort();
    found.pop().ok_or_else(|| format!("no `{name}` in {}", vendor.display()))
}

/// The edition a `Cargo.toml` names (2015 if none).
fn edition(manifest: &Path) -> Edition {
    let text = std::fs::read_to_string(manifest).unwrap_or_default();
    text.lines()
        .find_map(|l| {
            let rest = l.trim().strip_prefix("edition")?.trim_start().strip_prefix('=')?;
            Edition::parse(rest.trim().trim_matches('"'))
        })
        .unwrap_or(Edition::E2015)
}
