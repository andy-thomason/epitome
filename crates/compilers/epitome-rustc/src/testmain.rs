//! `--test`: the crate's `#[test]` functions run in one process.
//!
//! As `rustc --test` does, without libtest: after expansion the crate's
//! `#[test]` functions are collected (those in `mod`s, in any file; not
//! `#[ignore]`d ones, which are only counted) and a `main` that runs
//! them is added to the crate root, as if written there. Each runs under
//! `catch_unwind`; a `#[should_panic]` one passes if it panics.
//!
//! `--test-filter=a|b` keeps only the tests with `a` or `b` in their path:
//! the rest are not compiled (a few modules of a large crate take seconds,
//! not minutes).
//!
//! The runner takes `--list`, `--exact`, `--ignored` and name filters
//! (substrings of `a::b::test`) as libtest does. It writes `test NAME ... `
//! and flushes before each test, and a signal that kills the process
//! (`SIGSEGV`, `SIGILL`, `SIGBUS`, `SIGFPE`, `SIGABRT`) writes `CRASH
//! (signal N) in test NAME` before it exits with 134: the test that crashed
//! is the last name on the output.

use crate::ast::{Ast, Kind, NodeId};
use crate::parse::{Fragment, parse_fragment};
use crate::session::{ParsedCrate, Session};
use crate::source::Source;

/// One test: its path from the crate root, and its attributes.
struct Test {
    path: String,
    should_panic: bool,
    ignored: bool,
    /// It returns something (`Result<(), E>`): called, and the value dropped.
    returns: bool,
}

fn collect(ast: &Ast, node: NodeId, module: &mut Vec<String>, out: &mut Vec<Test>, public: &mut Vec<NodeId>) {
    for &item in ast.children(node) {
        match ast.kind(item) {
            Kind::Mod => {
                let Some(name) = ast.child(item, Kind::Name) else { continue };
                public.push(item);
                module.push(ast.text(name));
                collect(ast, item, module, out, public);
                module.pop();
            }
            Kind::Fn if crate::session::has_attribute(ast, item, "test") => {
                let Some(name) = ast.child(item, Kind::Name) else { continue };
                // (A test takes nothing.)
                if ast.child(item, Kind::Params).is_some_and(|p| !ast.children(p).is_empty()) {
                    continue;
                }
                public.push(item);
                let mut path = module.clone();
                path.push(ast.text(name));
                out.push(Test {
                    path: path.join("::"),
                    should_panic: crate::session::has_attribute(ast, item, "should_panic"),
                    ignored: crate::session::has_attribute(ast, item, "ignore"),
                    returns: ast.child(item, Kind::RetType).is_some(),
                });
            }
            _ => {}
        }
    }
}

/// The source of the runner `main`.
fn runner(tests: &[Test]) -> String {
    let mut s = String::new();
    s.push_str(
        r#"
fn main() {
    use std::io::Write as _;
    use std::sync::atomic::{AtomicUsize, Ordering};
    static CUR_PTR: AtomicUsize = AtomicUsize::new(0);
    static CUR_LEN: AtomicUsize = AtomicUsize::new(0);
    unsafe extern "C" {
        fn signal(sig: i32, handler: usize) -> usize;
    }
    extern "C" fn on_crash(sig: i32) {
        // (The test's name, as it was stored: stdout's lock is the
        // crashing thread's own, and can be taken again.)
        let name = unsafe { std::str::from_utf8_unchecked(std::slice::from_raw_parts(CUR_PTR.load(Ordering::Relaxed) as *const u8, CUR_LEN.load(Ordering::Relaxed))) };
        println!("\nCRASH (signal {sig}) in test {name}");
        std::io::stdout().flush().ok();
        std::process::exit(134);
    }
    let args: Vec<String> = std::env::args().skip(1).collect();
    let list = args.iter().any(|a| a == "--list");
    let exact = args.iter().any(|a| a == "--exact");
    let only_ignored = args.iter().any(|a| a == "--ignored");
    let include_ignored = args.iter().any(|a| a == "--include-ignored");
    // `--skip NAME` (as often as wanted): that test is left out.
    let mut skips: Vec<&str> = Vec::new();
    let mut filters: Vec<&String> = Vec::new();
    let mut k = 0;
    while k < args.len() {
        if args[k] == "--skip" {
            if let Some(n) = args.get(k + 1) {
                skips.push(n.as_str());
            }
            k += 2;
            continue;
        }
        if !args[k].starts_with("--") {
            filters.push(&args[k]);
        }
        k += 1;
    }
    // (name, should_panic, ignored, the test): constant data, not code that
    // builds an array (which is as many instructions as there are fields).
    static TESTS: [(&str, bool, bool, fn()); "#,
    );
    s.push_str(&tests.len().to_string());
    s.push_str(
        r#"] = [
"#,
    );
    for (i, t) in tests.iter().enumerate() {
        s.push_str(&format!("        (\"{}\", {}, {}, __epitome_test_{i} as fn()),\n", t.path, t.should_panic, t.ignored));
    }
    s.push_str(
        r#"    ];
    let tests: &[(&str, bool, bool, fn())] = &TESTS;
    if !list {
        for sig in [4, 6, 7, 8, 11] {
            unsafe { signal(sig, on_crash as extern "C" fn(i32) as usize) };
        }
    }
    let mut passed = 0usize;
    let mut failed: Vec<&str> = Vec::new();
    let mut ignored = 0usize;
    let mut filtered = 0usize;
    for &(name, should_panic, is_ignored, test) in tests {
        let wanted = filters.is_empty()
            || filters.iter().any(|f| if exact { name == f.as_str() } else { name.contains(f.as_str()) });
        if !wanted || (only_ignored && !is_ignored) || skips.contains(&name) {
            filtered += 1;
            continue;
        }
        if list {
            println!("{name}: test");
            continue;
        }
        if is_ignored && !only_ignored && !include_ignored {
            ignored += 1;
            continue;
        }
        CUR_PTR.store(name.as_ptr() as usize, Ordering::Relaxed);
        CUR_LEN.store(name.len(), Ordering::Relaxed);
        print!("test {name} ... ");
        std::io::stdout().flush().ok();
        let r = std::panic::catch_unwind(test);
        if r.is_ok() != should_panic {
            passed += 1;
            println!("ok");
        } else {
            failed.push(name);
            println!("FAILED");
        }
    }
    if list {
        return;
    }
    if !failed.is_empty() {
        println!("\nfailures:");
        for f in &failed {
            println!("    {f}");
        }
    }
    println!(
        "\ntest result: {}. {} passed; {} failed; {} ignored; {} filtered out",
        if failed.is_empty() { "ok" } else { "FAILED" },
        passed,
        failed.len(),
        ignored,
        filtered
    );
    std::process::exit(if failed.is_empty() { 0 } else { 101 });
}
"#,
    );
    // (Named functions, not closures as `fn` pointers: a panic does not
    // unwind through those's thunks.)
    for (i, t) in tests.iter().enumerate() {
        let call = if t.returns { format!("let _ = crate::{}();", t.path) } else { format!("crate::{}();", t.path) };
        s.push_str(&format!("fn __epitome_test_{i}() {{ {call} }}\n"));
    }
    s
}

/// Adds the runner `main` to crate `krate`'s root file; the number of
/// tests it runs. An error is the reason it could not.
pub fn add_test_main<'s>(session: &'s Session, crates: &mut [ParsedCrate<'s>], krate: usize, filter: &[String]) -> Result<usize, String> {
    let mut tests = Vec::new();
    let c = &crates[krate];
    // The `mod`s and tests, made `pub` so that the runner (in the root)
    // can name them.
    let mut public: Vec<Vec<NodeId>> = Vec::new();
    for f in &c.files {
        let mut module = f.module.clone();
        let mut p = Vec::new();
        collect(&f.ast, f.ast.root, &mut module, &mut tests, &mut p);
        public.push(p);
    }
    for (f, nodes) in crates[krate].files.iter_mut().zip(public) {
        for item in nodes {
            let at = f.ast.append_tokens(&[crate::lexer::Token("pub")], 0);
            let vis = f.ast.push(Kind::Visibility, at, at + 1, &[]);
            let mut kids: Vec<NodeId> = f.ast.children(item).iter().copied().filter(|&k| f.ast.kind(k) != Kind::Visibility).collect();
            let at = kids.iter().position(|&k| f.ast.kind(k) != Kind::Attribute).unwrap_or(kids.len());
            kids.insert(at, vis);
            f.ast.set_children(item, &kids);
        }
    }
    let c = &crates[krate];
    // Only the tests whose path has one of `filter`'s texts in it: the
    // others are not compiled at all.
    if !filter.is_empty() {
        tests.retain(|t| filter.iter().any(|f| t.path.contains(f.as_str())));
    }
    tests.sort_by(|a, b| a.path.cmp(&b.path));
    tests.dedup_by(|a, b| a.path == b.path);
    let edition = c.edition;
    let text = runner(&tests);
    let source: &'s Source = session.sources.add(Source::new("<test runner>".to_string(), text));
    let tokens = crate::lexer::lex(&source.text).map_err(|e| format!("the test runner does not lex: {e:?}"))?;
    let eof = crate::lexer::Token(&source.text[source.text.len()..]);
    let frag = parse_fragment(tokens.clone(), eof, edition, Fragment::Items).map_err(|e| format!("the test runner does not parse: {e:?}"))?;
    let root_file = crates[krate].files.iter().position(|f| f.module.is_empty()).ok_or("no root file")?;
    let file = &mut crates[krate].files[root_file];
    let offset = file.ast.append_tokens(&tokens, 0);
    let grafted = file.ast.graft(&frag, offset);
    let mut kids = file.ast.children(file.ast.root).to_vec();
    kids.extend_from_slice(file.ast.children(grafted));
    let root = file.ast.root;
    file.ast.set_children(root, &kids);
    Ok(tests.len())
}
