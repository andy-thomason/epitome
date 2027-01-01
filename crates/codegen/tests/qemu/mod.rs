//! Programs for AArch64 Linux, linked and run on x86-64 Linux: with clang,
//! rust-lld, the musl of rustup's `aarch64-unknown-linux-musl` target, and
//! `qemu-aarch64`.
use std::path::{Path, PathBuf};
use std::process::Command;

/// qemu, rust-lld, musl's files and Rust's compiler builtins, if here; and
/// `llc`, of rustup's `llvm-tools`, if that is too.
pub struct Tools {
    pub qemu: PathBuf,
    pub lld: PathBuf,
    pub musl: PathBuf,
    pub builtins: PathBuf,
    llc: Option<PathBuf>,
}

pub fn tools() -> Option<Tools> {
    if !(cfg!(target_arch = "x86_64") && cfg!(target_os = "linux")) {
        return None;
    }
    Command::new("clang").arg("--version").output().ok().filter(|o| o.status.success())?;
    let path = std::env::var_os("PATH")?;
    let qemu = ["qemu-aarch64-static", "qemu-aarch64"]
        .iter()
        .flat_map(|q| std::env::split_paths(&path).map(move |d| d.join(q)))
        .find(|p| p.exists())?;
    let o = Command::new("rustc").arg("--print").arg("sysroot").output().ok()?;
    let root = PathBuf::from(String::from_utf8_lossy(&o.stdout).trim());
    let lib = root.join("lib/rustlib/aarch64-unknown-linux-musl/lib");
    let builtins = std::fs::read_dir(&lib).ok()?.flatten().map(|e| e.path()).find(|p| {
        p.extension().is_some_and(|x| x == "rlib")
            && p.file_name().is_some_and(|n| n.to_string_lossy().starts_with("libcompiler_builtins-"))
    })?;
    let bin = root.join("lib/rustlib/x86_64-unknown-linux-gnu/bin");
    let lld = bin.join("gcc-ld/ld.lld");
    let llc = Some(bin.join("llc")).filter(|p| p.exists());
    let musl = lib.join("self-contained");
    (lld.exists() && musl.join("libc.a").exists()).then_some(Tools { qemu, lld, musl, builtins, llc })
}

impl Tools {
    /// LLVM's build of `ll`, as `obj`: by `llc` where there is one (clang
    /// may be too old for the IR), or else by clang.
    #[allow(dead_code)] // (Not used by every test that has this module.)
    pub fn build_ir(&self, ll: &Path, obj: &Path) -> Result<(), String> {
        let mut c = match &self.llc {
            Some(llc) => {
                let mut c = Command::new(llc);
                c.args(["-filetype=obj", "-relocation-model=pic"]);
                c
            }
            None => {
                let mut c = Command::new("clang");
                c.args(["--target=aarch64-unknown-linux-gnu", "-c"]);
                c
            }
        };
        let st = c.arg(ll).arg("-o").arg(obj).status().map_err(|e| e.to_string())?;
        if st.success() { Ok(()) } else { Err(format!("LLVM could not build {}", ll.display())) }
    }

    /// Links `inputs` (objects, and C that clang builds with `flags`),
    /// statically, as `exe`.
    pub fn link(&self, flags: &[&str], inputs: &[&Path], exe: &Path) -> Result<(), String> {
        let st = Command::new("clang")
            .arg("--target=aarch64-unknown-linux-musl")
            .args(flags)
            .args(["-O1", "-fuse-ld=lld", "-static", "-nostdlib"])
            .arg(format!("--ld-path={}", self.lld.display()))
            .arg(self.musl.join("crt1.o"))
            .arg(self.musl.join("crti.o"))
            .args(inputs)
            .arg(self.musl.join("libc.a"))
            .arg(&self.builtins)
            .arg(self.musl.join("crtn.o"))
            .arg("-o")
            .arg(exe)
            .status()
            .map_err(|e| e.to_string())?;
        if st.success() { Ok(()) } else { Err(format!("linking {} failed", exe.display())) }
    }
}
