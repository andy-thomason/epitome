//! Procedural macros run inside the compiler.
//!
//! A host (see `proc_macro`) is compiled here, in this process, by a
//! session of its own: the standard library, our `proc_macro` crate, the
//! macro crate and the host's entry points, lowered, compiled for this
//! machine and loaded into memory (`epitome_codegen::load`). A macro is then
//! one call of `epitome_pm_expand`: no executable, no process, no pipe.
//!
//! The loaded code is the standard library's compiled by Epitome, with its
//! own copy of every global; what it needs from the system (`malloc`,
//! `write`, `pthread_*`) it finds in this process.

use std::ffi::c_void;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use epitome_codegen::load::{self, Loaded};
use epitome_codegen::target::Target;

use crate::proc_macro::{HostMacro, host_source_with, scan_macros};
use crate::session::{CrateRoot, Options, Session};

type Sink = extern "C" fn(*mut u8, *const u8, usize);
/// Whether loaded code can be unwound through (see `epitome_codegen::load`).
const UNWINDS: bool = cfg!(all(target_os = "linux", target_arch = "x86_64"));

type ExpandFn = unsafe extern "C" fn(*const u8, usize, *const u8, usize, *const u8, usize, Sink, *mut u8) -> u32;

/// A macro crate, compiled and loaded.
pub struct JitHost {
    expand: ExpandFn,
    /// What keeps the code in memory.
    _loaded: Loaded,
    pub macros: Vec<HostMacro>,
}

extern "C" fn collect(ctx: *mut u8, data: *const u8, len: usize) {
    let out = unsafe { &mut *(ctx as *mut Vec<u8>) };
    out.extend_from_slice(unsafe { std::slice::from_raw_parts(data, len) });
}

impl JitHost {
    /// Compiles and loads the proc-macro crate whose root is `src`, named
    /// `name`, of edition `edition` (a year).
    pub fn build(src: &Path, name: &str, edition: &str) -> Result<JitHost, String> {
        Self::build_with(src, name, edition, &[])
    }

    /// `build`, for a crate that uses the library crates `libs` (name,
    /// root file, edition year), as a macro crate may `extern crate` the
    /// auxiliary crates of its test.
    pub fn build_with(src: &Path, name: &str, edition: &str, libs: &[(String, std::path::PathBuf, String)]) -> Result<JitHost, String> {
        let text = std::fs::read_to_string(src).map_err(|e| format!("cannot read `{}`: {e}", src.display()))?;
        let mut macros = scan_macros(&text);
        if libs.iter().any(|l| text.contains(&l.0)) {
            // Macros that other crates' macros write (`make_it!(name)`).
            match discover_macros(src, name, edition, libs) {
                Ok(found) => {
                    for m in found {
                        if !macros.iter().any(|x| x.func == m.func && x.name == m.name) {
                            macros.push(m);
                        }
                    }
                }
                Err(e) if macros.is_empty() => return Err(e),
                Err(_) => {}
            }
        }
        if macros.is_empty() {
            return Err(format!("`{}` defines no procedural macros", src.display()));
        }
        // The compiled host is kept (by what it is made of, as an
        // executable host is) and loaded from there next time.
        let key_name = libs.iter().fold(name.to_string(), |k, l| format!("{k}+{}={}@{}", l.0, l.1.display(), l.2));
        let key_files: Vec<u8> = libs.iter().flat_map(|l| std::fs::read(&l.1).unwrap_or_default()).collect();
        let key_name = format!("{key_name}#{:x}", crate::hash::fnv(&key_files));
        let dir = crate::proc_macro::host_dir(src, &key_name, edition)?;
        let cached = dir.join("host.obj");
        let t = machine();
        let syntax = if cfg!(target_os = "macos") { epitome_codegen::abi::Syntax::MachO } else { epitome_codegen::abi::Syntax::Elf };
        let object = match std::fs::read(&cached).ok().and_then(|b| epitome_codegen::object::Object::from_bytes(&b).ok()) {
            Some(o) => o,
            None => {
                let work = dir.join(format!("jit.{}", std::process::id()));
                std::fs::create_dir_all(&work).map_err(|e| e.to_string())?;
                let main = work.join("host_main.rs");
                let pm = crate::proc_macro::write_proc_macro_crate(&work)?;
                std::fs::write(&main, host_source_with(name, &macros, false, edition)).map_err(|e| e.to_string())?;
                let result = compile(&pm, src, &main, name, edition, libs);
                let _ = std::fs::remove_dir_all(&work);
                let object = result?;
                let tmp = dir.join(format!("host.obj.{}.tmp", std::process::id()));
                if std::fs::write(&tmp, object.to_bytes()).is_ok() {
                    let _ = std::fs::rename(&tmp, &cached);
                }
                object
            }
        };
        let loaded = load_object(&t, &object, syntax)?;
        let expand = unsafe { loaded.function::<ExpandFn>("epitome_pm_expand") }.ok_or("the host has no `epitome_pm_expand`")?;
        Ok(JitHost { expand, _loaded: loaded, macros })
    }

    /// Runs macro `name` on the buffers of `proc_macro::__wire`, on the
    /// calling thread (a pool worker's, in a session's expansion) but on a
    /// stack of its own. A macro that panics (its message is on standard
    /// error, as rustc shows it) unwinds out of the macro (on x86-64
    /// Linux, where loaded code has its unwind tables registered), dropping
    /// what it holds, and is an error; elsewhere it is abandoned where it
    /// is.
    pub fn expand(&self, name: &str, attr: &[u8], body: &[u8]) -> Result<Vec<u8>, String> {
        let f = self.expand as usize;
        let (name, attr, body) = (name.to_string(), attr.to_vec(), body.to_vec());
        isolated(move || {
            let f: ExpandFn = unsafe { std::mem::transmute(f) };
            let mut out: Vec<u8> = Vec::new();
            let status = unsafe {
                f(name.as_ptr(), name.len(), attr.as_ptr(), attr.len(), body.as_ptr(), body.len(), collect, &mut out as *mut Vec<u8> as *mut u8)
            };
            (status, out)
        })
        .and_then(|(status, out)| if status == 0 { Ok(out) } else { Err("the macro panicked".to_string()) })
    }
}

impl JitHost {
    /// Runs macro `name` on `body` (and an attribute macro's arguments
    /// `attr`), as `Host::expand` does a host's: `attr`'s tokens are
    /// numbered from 1, `body`'s after them.
    pub fn expand_tokens(
        &self,
        name: &str,
        body: &[crate::lexer::Token],
        attr: Option<&[crate::lexer::Token]>,
        map: &crate::source::SourceMap,
    ) -> Result<crate::proc_macro::Wire, crate::error::ErrorKind> {
        use crate::proc_macro::{from_wire, to_wire};
        let attr_wire = attr.map_or_else(|| to_wire(&[], 1, Some(map)), |a| to_wire(a, 1, Some(map)));
        let body_wire = to_wire(body, 1 + attr.map_or(0, |a| a.len()) as u32, Some(map));
        let bytes = self.expand(name, &attr_wire, &body_wire).map_err(crate::error::ErrorKind::ProcMacroFailed)?;
        from_wire(&bytes)
    }
}

fn machine() -> Target {
    if cfg!(target_arch = "aarch64") { Target::aarch64() } else { Target::x86_64() }
}

/// Loads a compiled host, and runs its constructors.
fn load_object(t: &Target, object: &epitome_codegen::object::Object, syntax: epitome_codegen::abi::Syntax) -> Result<Loaded, String> {
    let loaded = load::load_object_with(t, object, syntax, true, runtime_symbol)?;
    if let Some(path) = std::env::var_os("EPITOME_JIT_SYMBOLS") {
        let text: String = loaded.symbol_table().iter().map(|(a, n)| format!("{a:x} {n}\n")).collect();
        let _ = std::fs::write(path, text);
    }
    if let Some(template) = loaded.tls_template() {
        TEMPLATES.lock().unwrap().push(template);
    }
    // Statics that are not constants are given their values by the
    // constructors, as a program's start would.
    unsafe { loaded.run_constructors() };
    Ok(loaded)
}

/// Compiles a host's crates, for this machine.
fn compile(pm: &Path, src: &Path, main: &Path, name: &str, edition: &str, libs: &[(String, std::path::PathBuf, String)]) -> Result<epitome_codegen::object::Object, String> {
    let clock = std::time::Instant::now();
    let lap = |what: &str| {
        if std::env::var_os("EPITOME_JIT_DEBUG").is_some() {
            eprintln!("jit: {what} at {:.2} s", clock.elapsed().as_secs_f64());
        }
    };
    use crate::lexer::Edition;
    let lib = crate::sysroot::rust_src().ok_or("no rust-src: `rustup component add rust-src`")?;
    let std_roots = crate::sysroot::std_crates(&lib, UNWINDS)?;
    let mut cfg = crate::cfg::CfgSet::host();
    for (n, v) in crate::sysroot::std_cfg() {
        match v {
            Some(v) => cfg.set_value(n, v),
            None => cfg.set(n),
        };
    }
    let mut options = Options { threads: crate::pool::default_threads(), ..Options::default() };
    options.env.extend(crate::sysroot::std_env(std::env::consts::ARCH));
    // A macro crate may call the macros of another one (`custom_quote!`): those are built first, and
    // expanded by their own hosts while this one is compiled.
    let mut nested: Vec<(String, PathBuf)> = Vec::new();
    if std::env::var_os("EPITOME_JIT_DEBUG").is_some() {
        eprintln!("jit: libs {:?}", libs);
    }
    for l in libs {
        if std::fs::read_to_string(&l.1).is_ok_and(|t| scan_macros(&t).iter().any(|m| !m.func.is_empty())) {
            let host = JitHost::build_with(&l.1, &l.0, &l.2, &[])?;
            let key = PathBuf::from(format!("{}#nested", l.1.display()));
            options.proc_macro_jit.0.push((key.clone(), Arc::new(host)));
            nested.push((l.0.clone(), key));
        }
    }
    let mut library_cfg = cfg.clone();
    library_cfg.unset("debug_assertions");
    options.cfg = Some(cfg);
    let year = Edition::parse(edition).unwrap_or_default();
    let is_library = |p: &Path| p.to_string_lossy().contains("/lib/rustlib/src/rust/library/");
    let roots: Vec<CrateRoot> = std_roots
        .into_iter()
        .chain([
            CrateRoot::new("proc_macro", pm).edition(Edition::E2024),
        ])
        .chain(libs.iter().map(|l| CrateRoot::new(l.0.clone(), l.1.clone()).edition(Edition::parse(&l.2).unwrap_or_default())))
        .chain([
            nested.iter().fold(CrateRoot::new(name, src).edition(year), |r, (n, k)| r.proc_macro(n.clone(), k.clone())),
            CrateRoot::new("host_main", main).edition(Edition::E2024),
        ])
        .map(|root| if is_library(&root.root) { root.cfg(library_cfg.clone()) } else { root })
        .collect();
    let session = Session::new(options);
    let mut crates = session.parse_crates(roots);
    if crates.iter().any(|c| c.files.is_empty()) {
        let e: Vec<String> = crates.iter().flat_map(|c| &c.errors).map(|e| e.render_in(&session.sources)).collect();
        return Err(e.join(""));
    }
    if std::env::var_os("EPITOME_JIT_DEBUG").is_some() {
        eprintln!("jit: crates {:?}", crates.iter().map(|c| (c.name.clone(), c.proc_macros.clone())).filter(|x| !x.1.is_empty()).collect::<Vec<_>>());
    }
    let stats = session.expand(&mut crates);
    if std::env::var_os("EPITOME_JIT_DEBUG").is_some() {
        eprintln!("jit: unresolved macros {:?}, errors {:?}", stats.unresolved, crates.iter().flat_map(|c| c.errors.iter().map(|e| e.render_in(&session.sources))).collect::<Vec<_>>());
    }
    lap("parsed and expanded");
    let r = session.resolve(&crates);
    let tcx = session.collect_types(&crates, &r);
    lap("resolved");
    let index = crate::typeck::Index::new(&tcx, &r);
    let last = crates.len() as u32 - 1;
    let roots = crate::mono::roots(&r, &tcx, &crates, last, true);
    // (What lowering's own checks call, which a program's `main` brings.)
    let mut roots = roots;
    roots.extend(crate::mono::check_roots(&r, &tcx));
    let mut res = crate::typeck::TypeckResults::empty(&crates);
    let mono = session.collect_mono_items_lazily(&crates, &r, &tcx, &index, &mut res, roots.clone());
    let target = crate::lower::Target::host();
    lap("monomorphised");
    let diags = session.const_eval(&crates, &r, &tcx, &index, &mut res, &mono, target);
    if !diags.is_empty() {
        return Err(diags.iter().map(|d| d.to_string()).collect::<Vec<_>>().join("\n"));
    }
    let mut lowered = session.lower(&crates, &r, &tcx, &index, &res, &mono, target);
    lowered.export(&roots);
    // A function of the standard library that could not be lowered traps if
    // it is called; one of the host's own is an error.
    let own = lowered.failures.iter().find(|f| item_crate(&r, f.item) == Some(last));
    if let Some(f) = own {
        return Err(format!("could not lower {}: {}", f.name, f.why));
    }
    if std::env::var_os("EPITOME_JIT_DEBUG").is_some() {
        for f in lowered.failures.iter().chain(&lowered.partial) {
            eprintln!("jit: {}: {}", f.name, f.why);
        }
    }
    lap("lowered");
    epitome_opt::pipeline::run(&mut lowered.module, &epitome_opt::pipeline::Options { level: epitome_opt::inline::OptLevel::O2, ..Default::default() });
    let t = machine();
    lap("optimised");
    let opts = epitome_codegen::Options { tls_call: Some("epitome_tls_get".to_string()), ..Default::default() };
    let compiled = epitome_codegen::compile(&t, &mut lowered.module, &opts)?;
    lap("compiled");
    if compiled.has_inline_asm() { Ok(compiled.assembled(&t)?.object) } else { compiled.object(&t) }
}

/// The thread-local variables' initial values, one range for each loaded
/// host.
static TEMPLATES: std::sync::Mutex<Vec<(usize, usize)>> = std::sync::Mutex::new(Vec::new());

thread_local! {
    /// This thread's copy of each template, by its start. (Kept for good:
    /// what a host registers to run at the thread's end may use them.)
    static COPIES: std::cell::RefCell<std::collections::HashMap<usize, usize>> = Default::default();
}

/// The address in this thread's copy of the variable whose initial value is
/// at `addr` (what loaded code calls for each thread-local access).
extern "C" fn tls_get(addr: *const u8) -> *mut u8 {
    let a = addr as usize;
    let (start, len) = TEMPLATES
        .lock()
        .unwrap()
        .iter()
        .copied()
        .find(|&(s, l)| a >= s && a < s + l)
        .expect("a thread-local variable of a loaded host");
    let copy = COPIES.with(|c| {
        *c.borrow_mut().entry(start).or_insert_with(|| {
            let mut words = vec![0u128; len.div_ceil(16)];
            unsafe { std::ptr::copy_nonoverlapping(start as *const u8, words.as_mut_ptr() as *mut u8, len) };
            let p = words.as_mut_ptr() as usize;
            std::mem::forget(words);
            p
        })
    });
    (copy + (a - start)) as *mut u8
}


/// The crate an item is defined in.
fn item_crate(r: &crate::resolve::Resolver, it: crate::mono::Item) -> Option<u32> {
    use crate::mono::Item;
    let d = match it {
        Item::Fn(d, _) | Item::Closure(_, d, _) | Item::Static(d) | Item::Foreign(d) | Item::Intrinsic(d, _) | Item::Const(d, _) => d,
        Item::VTable(..) | Item::DropGlue(_) => return None,
        Item::ConstExpr(k, ..) => return Some(k),
    };
    Some(r.defs[d.0 as usize].krate)
}

unsafe extern "C" {
    fn malloc(size: usize) -> *mut c_void;
    fn free(p: *mut c_void);
    fn realloc(p: *mut c_void, size: usize) -> *mut c_void;
    fn posix_memalign(out: *mut *mut c_void, align: usize, size: usize) -> i32;
}

/// Gives up the macro running on this thread, having told the caller why.
fn fail(why: &str) -> ! {
    fiber::fail(why)
}

extern "C" fn rust_alloc(size: usize, align: usize) -> *mut u8 {
    if align <= 16 {
        unsafe { malloc(size.max(1)) as *mut u8 }
    } else {
        let mut p: *mut c_void = std::ptr::null_mut();
        if unsafe { posix_memalign(&mut p, align, size.max(1)) } == 0 { p as *mut u8 } else { std::ptr::null_mut() }
    }
}

extern "C" fn rust_alloc_zeroed(size: usize, align: usize) -> *mut u8 {
    let p = rust_alloc(size, align);
    if !p.is_null() {
        unsafe { std::ptr::write_bytes(p, 0, size) };
    }
    p
}

extern "C" fn rust_dealloc(p: *mut u8, _size: usize, _align: usize) {
    unsafe { free(p as *mut c_void) }
}

extern "C" fn rust_realloc(p: *mut u8, old: usize, align: usize, size: usize) -> *mut u8 {
    if align <= 16 {
        return unsafe { realloc(p as *mut c_void, size.max(1)) as *mut u8 };
    }
    let new = rust_alloc(size, align);
    if !new.is_null() {
        unsafe {
            std::ptr::copy_nonoverlapping(p, new, old.min(size));
            free(p as *mut c_void);
        }
    }
    new
}

extern "C" fn rust_alloc_error_handler(_size: usize, _align: usize) -> ! {
    fail("the macro ran out of memory")
}

extern "C" fn rust_start_panic(_payload: *mut u8) -> u32 {
    fail("the macro panicked")
}

extern "C" fn nothing() {}

static DSO_HANDLE: u8 = 0;

/// What loaded code asks of the compiler it runs in: the standard library's
/// allocator and panic runtime (which a program's `main` brings, and a
/// loaded host has none of), its thread-local variables, and then the
/// process's own symbols (`malloc`, `write`, `pthread_*`).
fn runtime_symbol(name: &str) -> Option<*const u8> {
    Some(match name {
        "epitome_tls_get" => tls_get as extern "C" fn(*const u8) -> *mut u8 as *const u8,
        "__rust_alloc" => rust_alloc as extern "C" fn(usize, usize) -> *mut u8 as *const u8,
        "__rust_alloc_zeroed" => rust_alloc_zeroed as extern "C" fn(usize, usize) -> *mut u8 as *const u8,
        "__rust_dealloc" => rust_dealloc as extern "C" fn(*mut u8, usize, usize) as *const u8,
        "__rust_realloc" => rust_realloc as extern "C" fn(*mut u8, usize, usize, usize) -> *mut u8 as *const u8,
        "__rust_alloc_error_handler" => rust_alloc_error_handler as extern "C" fn(usize, usize) -> ! as *const u8,
        "__rust_no_alloc_shim_is_unstable_v2" => nothing as extern "C" fn() as *const u8,
        "__rust_start_panic" => rust_start_panic as extern "C" fn(*mut u8) -> u32 as *const u8,
        "__dso_handle" => &DSO_HANDLE as *const u8,
        _ => return load::process_symbol(name),
    })
}

/// Runs `job` where its failure (`fail`) is an error, not the end of the
/// thread.
fn isolated<R: Send + 'static>(job: impl FnOnce() -> R + Send + 'static) -> Result<R, String> {
    fiber::run(job)
}

/// Running a job on a stack of its own, in the thread that calls, so that a
/// job that fails can be abandoned: control goes back to the call, and the
/// job's frames are never run again (as loaded code has no unwind tables,
/// nothing could unwind them). The standard library's `ucontext`, on Linux
/// on x86-64.
#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
mod fiber {
    use std::cell::Cell;
    use std::ffi::c_void;
    use std::sync::Mutex;

    /// glibc's `ucontext_t` is 968 bytes on x86-64 (this has room): `uc_link`
    /// is at 8 and `uc_stack` (`ss_sp`, `ss_flags`, `ss_size`) at 16.
    #[repr(C, align(16))]
    struct Context([u8; 1024]);

    unsafe extern "C" {
        fn getcontext(c: *mut Context) -> i32;
        fn makecontext(c: *mut Context, f: extern "C" fn(), argc: i32, ...);
        fn swapcontext(from: *mut Context, to: *const Context) -> i32;
        fn setcontext(c: *const Context) -> i32;
        fn signal(signum: i32, handler: usize) -> usize;
        fn mmap(addr: *mut c_void, len: usize, prot: i32, flags: i32, fd: i32, off: i64) -> *mut c_void;
        fn mprotect(addr: *mut c_void, len: usize, prot: i32) -> i32;
    }

    const STACK: usize = 32 << 20;
    const GUARD: usize = 64 << 10;

    /// Stacks to use again.
    static STACKS: Mutex<Vec<usize>> = Mutex::new(Vec::new());

    fn stack() -> Result<usize, String> {
        if let Some(s) = STACKS.lock().unwrap().pop() {
            return Ok(s);
        }
        // PROT_READ|WRITE, MAP_PRIVATE|MAP_ANONYMOUS|MAP_NORESERVE|MAP_STACK
        let p = unsafe { mmap(std::ptr::null_mut(), STACK, 3, 0x2 | 0x20 | 0x4000 | 0x20000, -1, 0) };
        if p as isize == -1 {
            return Err("cannot map a stack for the macro".to_string());
        }
        // The lowest pages cannot be touched: running off the stack is a
        // fault, not another mapping's memory.
        unsafe { mprotect(p, GUARD, 0) };
        Ok(p as usize)
    }

    struct Frame {
        main: Context,
        fiber: Context,
        job: Option<Box<dyn FnOnce()>>,
        failed: Option<String>,
    }

    thread_local! {
        static CURRENT: Cell<*mut Frame> = const { Cell::new(std::ptr::null_mut()) };
    }

    extern "C" fn entry() {
        let frame = CURRENT.with(|c| c.get());
        unsafe {
            if let Some(job) = (*frame).job.take() {
                job();
            }
            setcontext(&(*frame).main);
        }
    }

    /// A function Epitome could not lower has a body that traps (`ud2`): in
    /// a macro that is its failure, not the compiler's.
    extern "C" fn trapped(signum: i32) {
        if CURRENT.with(|c| c.get()).is_null() {
            // Not in a macro: the signal's own action, when the instruction
            // runs again.
            unsafe { signal(signum, 0) };
            return;
        }
        fail("the macro reached code that Epitome cannot compile yet (an illegal instruction)");
    }

    pub fn run<R>(job: impl FnOnce() -> R + 'static) -> Result<R, String> {
        static HANDLER: std::sync::Once = std::sync::Once::new();
        HANDLER.call_once(|| unsafe {
            signal(4, trapped as extern "C" fn(i32) as usize);
        });
        let base = stack()?;
        let mut out: Option<R> = None;
        let out_ptr = &mut out as *mut Option<R>;
        let boxed: Box<dyn FnOnce() + '_> = Box::new(move || unsafe { *out_ptr = Some(job()) });
        // (It is run, or abandoned, before this function returns.)
        let boxed: Box<dyn FnOnce()> = unsafe { std::mem::transmute(boxed) };
        let mut frame = Box::new(Frame { main: Context([0; 1024]), fiber: Context([0; 1024]), job: Some(boxed), failed: None });
        let prev = CURRENT.with(|c| c.replace(&mut *frame));
        unsafe {
            getcontext(&mut frame.fiber);
            let f = frame.fiber.0.as_mut_ptr();
            // uc_link: none (`entry` ends by setting the context itself).
            *(f.add(8) as *mut usize) = 0;
            *(f.add(16) as *mut usize) = base + GUARD;
            *(f.add(24) as *mut i32) = 0;
            *(f.add(32) as *mut usize) = STACK - GUARD;
            makecontext(&mut frame.fiber, entry, 0);
            swapcontext(&mut frame.main, &frame.fiber);
        }
        CURRENT.with(|c| c.set(prev));
        // Whether it ended or was abandoned, its stack is free again.
        STACKS.lock().unwrap().push(base);
        match frame.failed.take() {
            Some(why) => Err(why),
            None => out.ok_or_else(|| "the macro did not finish".to_string()),
        }
    }

    pub fn fail(why: &str) -> ! {
        let frame = CURRENT.with(|c| c.get());
        if frame.is_null() {
            eprintln!("error: a macro failed ({why}) outside a call");
            std::process::abort();
        }
        unsafe {
            (*frame).failed = Some(why.to_string());
            setcontext(&(*frame).main);
        }
        unreachable!("setcontext returns only on failure")
    }
}

/// Elsewhere: a thread of its own, which a failure ends (the system call
/// `exit`, a thread's, not the process's).
#[cfg(not(all(target_os = "linux", target_arch = "x86_64")))]
mod fiber {
    use std::cell::RefCell;

    thread_local! {
        static FAIL: RefCell<Option<Box<dyn Fn(String)>>> = const { RefCell::new(None) };
    }

    unsafe extern "C" {
        fn syscall(number: i64, ...) -> i64;
    }

    const SYS_EXIT: i64 = if cfg!(target_os = "macos") { 1 } else { 93 };

    pub fn run<R: Send + 'static>(job: impl FnOnce() -> R + Send + 'static) -> Result<R, String> {
        let (tx, rx) = std::sync::mpsc::channel::<Result<R, String>>();
        let fail_tx = tx.clone();
        let spawned = std::thread::Builder::new().stack_size(64 << 20).spawn(move || {
            FAIL.with(|c| *c.borrow_mut() = Some(Box::new(move |why: String| {
                let _ = fail_tx.send(Err(why));
            })));
            let _ = tx.send(Ok(job()));
        });
        spawned.map_err(|e| format!("cannot start a thread: {e}"))?;
        rx.recv().unwrap_or_else(|_| Err("the macro's thread ended".to_string()))
    }

    pub fn fail(why: &str) -> ! {
        FAIL.with(|c| {
            if let Some(f) = c.borrow().as_ref() {
                f(why.to_string());
            }
        });
        unsafe { syscall(SYS_EXIT, 0i64) };
        unreachable!("a thread's exit returns")
    }
}

/// The procedural macros a macro crate defines once its macros are
/// expanded (`#[proc_macro]` functions that another crate's macro wrote),
/// found in a session of the crate, the library crates it uses and
/// `proc_macro`; errors in the crate's own code (it is not checked here)
/// do not matter.
fn discover_macros(src: &Path, name: &str, edition: &str, libs: &[(String, std::path::PathBuf, String)]) -> Result<Vec<HostMacro>, String> {
    use crate::ast::Kind;
    use crate::lexer::Edition;
    let pm = std::env::temp_dir().join(format!("epitome-discover-{}", std::process::id()));
    std::fs::create_dir_all(&pm).map_err(|e| e.to_string())?;
    let pm_crate = crate::proc_macro::write_proc_macro_crate(&pm);
    let pm_crate = match pm_crate {
        Ok(p) => p,
        Err(e) => {
            let _ = std::fs::remove_dir_all(&pm);
            return Err(e);
        }
    };
    let roots: Vec<CrateRoot> = [CrateRoot::new("proc_macro", pm_crate).edition(Edition::E2024)]
        .into_iter()
        .chain(libs.iter().map(|l| CrateRoot::new(l.0.clone(), l.1.clone()).edition(Edition::parse(&l.2).unwrap_or_default())))
        .chain([CrateRoot::new(name, src).edition(Edition::parse(edition).unwrap_or_default())])
        .collect();
    let session = Session::new(Options { threads: 1, ..Options::default() });
    let mut crates = session.parse_crates(roots);
    session.expand(&mut crates);
    let mut out = Vec::new();
    if let Some(f) = crates.last().and_then(|c| c.files.first()) {
        let ast = &f.ast;
        for &item in ast.children(ast.root) {
            if ast.kind(item) != Kind::Fn {
                continue;
            }
            let Some(func) = ast.child(item, Kind::Name).map(|n| ast.token(n).ident_name().to_string()) else { continue };
            for &a in ast.children(item) {
                if ast.kind(a) != Kind::Attribute {
                    continue;
                }
                let text = ast.text(a).split_whitespace().collect::<String>();
                let kind_name = if text.starts_with("#[proc_macro_derive(") {
                    let n: String = text["#[proc_macro_derive(".len()..].chars().take_while(|c| c.is_alphanumeric() || *c == '_').collect();
                    Some((n, crate::proc_macro::ProcMacroKind::Derive))
                } else if text == "#[proc_macro_attribute]" {
                    Some((func.clone(), crate::proc_macro::ProcMacroKind::Attr))
                } else if text == "#[proc_macro]" {
                    Some((func.clone(), crate::proc_macro::ProcMacroKind::FuncLike))
                } else {
                    None
                };
                if let Some((n, kind)) = kind_name {
                    out.push(HostMacro { name: n, func: func.clone(), kind });
                }
            }
        }
    }
    let _ = std::fs::remove_dir_all(&pm);
    if out.is_empty() {
        return Err(format!("`{}` defines no procedural macros", src.display()));
    }
    Ok(out)
}
