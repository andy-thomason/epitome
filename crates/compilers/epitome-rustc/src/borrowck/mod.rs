//! Borrow checking.
//!
//! The plan, and what each milestone covers, is in `docs/borrowck.md`. So
//! far: the control-flow graph of a body (`cfg`, built by `build`), and
//! moves and initialisation (`moves`). The interface is `Session::borrowck` and
//! `Diagnostic`, the driver's `--borrowck`, and the expected-errors runner of
//! `tests/ui_check_pass.rs` (`EPITOME_UI_WANT=borrowck`) measures it.
//!
//! The rule that matters most: it must never reject what rustc accepts.
//! Every program of the check-pass and run-pass UI tests, and `core`,
//! `alloc` and `std`, are checked and must have no diagnostics.

pub mod build;
pub mod loans;
pub mod cfg;
pub mod moves;
pub mod mutability;
pub mod solver;

use crate::error::{Code, ErrorKind};
use crate::ast::{Ast, NodeId};
use crate::resolve::DefId;
use crate::resolve::Resolver;
use crate::session::{ParsedCrate, Session};
use crate::ty::TyCtxt;
use crate::typeck::TypeckResults;

/// A borrow-checking error, where rustc would report it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Diagnostic {
    /// The crate it is in.
    pub krate: u32,
    /// The file name, line and column (1-based) of its primary span.
    pub file: String,
    pub line: usize,
    pub col: usize,
    /// rustc's error code: `E0382`.
    pub code: Code,
    pub kind: ErrorKind,
    /// The trait (item) it is about, when it is of a trait: E0046 and E0119 are judged per trait.
    pub subject: Option<u32>,
}

impl std::fmt::Display for Diagnostic {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}:{}:{}: error[{}]: {}", self.file, self.line, self.col, self.code, self.kind)
    }
}

/// The error codes this checker is to give: those of rustc's borrow
/// checker (and its mutability and move checks). A UI test is of it when
/// all the errors it expects have one of these.
pub const CODES: &[Code] = &[
    Code::E0381,
    Code::E0382,
    Code::E0384,
    Code::E0499,
    Code::E0500,
    Code::E0501,
    Code::E0502,
    Code::E0503,
    Code::E0505,
    Code::E0506,
    Code::E0507,
    Code::E0508,
    Code::E0509,
    Code::E0510,
    Code::E0515,
    Code::E0516,
    Code::E0521,
    Code::E0594,
    Code::E0596,
    Code::E0597,
    Code::E0712,
    Code::E0713,
    Code::E0716,
    Code::E0373,
];

impl Session {
    /// Borrow checks the bodies of the crates `only` names (the others are
    /// not looked at): rustc's errors, or fewer. So far: moves and
    /// initialisation (`moves`).
    pub fn borrowck<'s>(
        &'s self,
        crates: &[ParsedCrate<'s>],
        r: &Resolver<'s>,
        tcx: &TyCtxt<'s>,
        res: &TypeckResults,
        only: &[u32],
    ) -> Vec<Diagnostic> {
        let built = self.cfgs(crates, r, tcx, res, only);
        let fn_mut = mutability::mutating_closures(&built.cfgs, tcx, &|k| !matches!(crates[k as usize].edition, crate::lexer::Edition::E2015 | crate::lexer::Edition::E2018));
        let asked = mutability::asked_kinds(&built.cfgs, tcx);
        let index = crate::typeck::Index::new(tcx, r);
        let var = self.variances(crates, r, tcx);
        let uses = loans::closure_uses(&built.cfgs, tcx);
        let (hr, hr_tys) = loans::closure_hr(&built.cfgs, crates, r, tcx);
        // A compiler's stack: the solver recurses deeply on some types.
        let mut out: Vec<Diagnostic> = std::thread::scope(|sc| {
            std::thread::Builder::new()
                .stack_size(512 << 20)
                .spawn_scoped(sc, || {
                    let mut out = Vec::new();
                    let mut at_one_place: std::collections::HashMap<(usize, usize), Vec<NodeId>> = Default::default();
                    let mut moved_upvars: std::collections::HashMap<crate::ty::ClosureId, Vec<u32>> = Default::default();
                    let mut at_one_place_keys: std::collections::HashMap<(usize, usize), Vec<usize>> = Default::default();
                    let held: std::rc::Rc<crate::hash::FastMap<crate::ty::ClosureId, (crate::resolve::DefId, Vec<crate::ty::Ty>)>> = std::rc::Rc::new(
                        built.cfgs.iter().flat_map(|c| c.moved_caps.iter().map(move |(k, t)| (*k, (c.owner, t.clone())))).collect(),
                    );
                    let mut lcx = loans::Cx::new(tcx, r, crates, &var, &uses, &hr, &hr_tys);
                    lcx.ties = loans::closure_ties(&built.cfgs);
                    lcx.polonius_alpha = (0..crates.len()).map(|k| self.cfg_of(k).is_some_and(|c| c.is_set("epitome_polonius_alpha"))).collect();
                    lcx.polonius = (0..crates.len()).map(|k| self.cfg_of(k).is_some_and(|c| c.is_set("epitome_polonius"))).collect();
                    // (What is only asked to be `FnOnce` is no more than that.)
                    let mut once: crate::hash::FastSet<_> = asked.iter().filter(|x| *x.1 == 2).map(|x| *x.0).collect();
                    for cfg in &built.cfgs {
                        if let Some(c) = cfg.closure {
                            let mut solver = crate::typeck::Solver::for_owner(tcx, r, crates, &index, cfg.owner);
                            if std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| moves::calls_once(cfg, tcx, &mut solver))).unwrap_or(false) {
                                once.insert(c);
                            }
                        }
                    }
                    // (A closure first: what its body requires is checked where it is passed.)
                    for cfg in built.cfgs.iter().filter(|c| c.closure.is_some()).chain(built.cfgs.iter().filter(|c| c.closure.is_none())) {
                        let ast = &crates[cfg.krate as usize].files[cfg.file as usize].ast;
                        let found = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                            let mut solver = crate::typeck::Solver::for_owner(tcx, r, crates, &index, cfg.owner);
                            solver.set_held_upvars(held.clone());
                            let order = |n: NodeId| ast.origin_of(ast.node(n).first as usize);
                            let pin_reborrow = ast.tokens.iter().take(400).any(|t| t.0 == "pin_ergonomics");
                            let mut v = moves::check(cfg, tcx, &mut solver, &once, &fn_mut, &asked, &order, pin_reborrow);
                            v.extend(mutability::check(cfg, tcx, &fn_mut, &asked, !matches!(crates[cfg.krate as usize].edition, crate::lexer::Edition::E2015 | crate::lexer::Edition::E2018)));
                            // `typeof(e)` is a reserved type (E0516).
                            if cfg.closure.is_none() {
                                let mut stack = vec![cfg.node];
                                while let Some(x) = stack.pop() {
                                    if ast.kind(x) == crate::ast::Kind::TypeofType {
                                        v.push(moves::Raw { kind: ErrorKind::TypeofReserved, node: x, local: None, sub: 0, key: 0, upvar: None });
                                    }
                                    stack.extend(ast.children(x).iter().copied());
                                }
                            }
                            if std::env::var_os("EPITOME_NO_LOANS").is_none() {
                                v.extend(loans::check(&lcx, cfg, &mut solver, &|n| ast.is_original(n) || written_by_caller(ast, n)));
                                solver::shadow::observe(self, ast, &lcx, cfg, &mut solver, &v);
                                if solver::shadow::active() {
                                    let extra = solver::shadow::active_errors(self, ast, &lcx, cfg, &mut solver, &v);
                                    v.extend(extra);
                                }
                            }
                            v
                        }))
                        .unwrap_or_default();
                        // (A closure's body that uses a captured variable it has moved is the
                        // error: not also where the closure captures a variable already moved.)
                        if let Some(c) = cfg.closure {
                            for raw in &found {
                                if raw.kind == ErrorKind::UseOfMoved
                                    && let Some(i) = raw.upvar
                                {
                                    moved_upvars.entry(c).or_default().push(i);
                                }
                            }
                        }
                        let mut found = found;
                        if !moved_upvars.is_empty() {
                            let mut sites: Vec<(NodeId, cfg::Local)> = Vec::new();
                            for b in cfg.reachable() {
                                let mut defs: crate::hash::FastMap<cfg::Local, cfg::Local> = Default::default();
                                for st in &cfg.blocks[b.0 as usize].stmts {
                                    let cfg::StmtKind::Assign(d, rv) = &st.kind else { continue };
                                    if let cfg::Rvalue::CaptureRef(src) = rv
                                        && d.proj.is_empty()
                                    {
                                        defs.insert(d.local, src.local);
                                    }
                                    if let cfg::Rvalue::Aggregate(cfg::AggKind::Closure(c), ops) = rv
                                        && let Some(ups) = moved_upvars.get(c)
                                    {
                                        for &i in ups {
                                            if let Some(cfg::Operand::Use(t)) = ops.get(i as usize)
                                            {
                                                // (A capture by value is the variable itself.)
                                                sites.push((st.node, defs.get(&t.local).copied().unwrap_or(t.local)));
                                            }
                                        }
                                    }
                                }
                            }
                            found.retain(|raw| !(raw.kind == ErrorKind::UseOfMoved && raw.local.is_some_and(|l| sites.contains(&(raw.node, l)))));
                        }
                        for raw in found {
                            let mut d = self.diagnostic_at(ast, raw.node, cfg.krate, raw.kind);
                            // (Two errors at one place, for two fields, are two.)
                            d.col += raw.sub as usize;
                            // (A derive's several moves are made at one place.)
                            if d.code == Code::E0507 {
                                let seen = at_one_place.entry((d.line, d.col)).or_default();
                                if !seen.contains(&raw.node) {
                                    d.col += seen.len();
                                    seen.push(raw.node);
                                }
                            }
                            // (`&&x` returned: the local and the temporary are two errors at one place.)
                            // (A closure that captures two variables, each in error: two.)
                            let who = match d.code {
                                Code::E0515 | Code::E0505 | Code::E0508 if raw.key != 0 => Some(raw.key),
                                Code::E0382 => raw.local.map(|l| l.0 as usize + 1),
                                _ => None,
                            };
                            if let Some(who) = who {
                                let seen = at_one_place_keys.entry((d.line, d.col)).or_default();
                                if !seen.contains(&who) {
                                    d.col += seen.len();
                                    seen.push(who);
                                }
                            }
                            out.push(d);
                        }
                    }
                    solver::shadow::finish();
                    out
                })
                .unwrap()
                .join()
                .unwrap()
        });
        out.sort_by(|a, b| (a.krate, &a.file, a.line, a.col, a.code).cmp(&(b.krate, &b.file, b.line, b.col, b.code)));
        out.dedup();
        out
    }

    /// A diagnostic for `node` of `ast` (in crate `krate`).
    /// Every kind borrow checking reports has a code.
    pub fn diagnostic_at(&self, ast: &Ast<'_>, node: NodeId, krate: u32, kind: ErrorKind) -> Diagnostic {
        let code = kind.code().expect("a diagnostic has a code");
        // (A node a macro made is where its first token was written, if
        // that is in the file calling the macro: what was passed to it, or
        // its own definition there. Otherwise it is at the call. Of a name
        // not found, or a bound, what was passed in is what is at fault.)
        let n = ast.node(node);
        let i = n.first as usize;
        let call = ast.token_origin(i).0;
        let source = self.sources.find(call);
        let given = matches!(code, Code::E0277 | Code::E0425 | Code::E0599)
            .then(|| (i..n.end as usize).find_map(|j| passed_in(ast, j)))
            .flatten();
        // (An expression that starts with what was passed in but goes on in
        // the macro's body (`$this.width`) is where that body is.)
        let own = ((matches!(code, Code::E0503 | Code::E0382) && ast.kind(node) != crate::ast::Kind::PathExpr || code == Code::E0308 && ast.kind(node) == crate::ast::Kind::PathExpr) && passed_in(ast, i).is_some())
            .then(|| (i + 1..n.end as usize).find(|&j| passed_in(ast, j).is_none()).and_then(|j| ast.tokens.get(j).map(|t| t.0)))
            .flatten();
        // (A `ref mut` a macro's body writes is at the call.)
        let at_call = (code == Code::E0596 && ast.kind(node) == crate::ast::Kind::IdentPat && passed_in(ast, i).is_none()).then_some(call);
        let tok = at_call.or(given).or(own).or_else(|| ast.tokens.get(i).map(|t| t.0)).filter(|t| source.is_some_and(|s| s.contains(t))).unwrap_or(call);
        let at = source.map(|s| s.locate(tok));
        let (file, line, col) = at.map_or((String::new(), 0, 0), |l| (l.name, l.line, l.col));
        Diagnostic { krate, file, line, col, code, kind, subject: None }
    }
}

/// The control-flow graphs of a set of bodies, and those that could not be
/// built.
#[derive(Default)]
pub struct CfgResults {
    pub cfgs: Vec<cfg::Cfg>,
    /// The bodies that failed: what they are, and why.
    pub failed: Vec<(DefId, String, String)>,
}

impl CfgResults {
    /// The reasons bodies failed, most common first, each with one such body.
    pub fn reasons(&self) -> Vec<(String, usize, String)> {
        let mut m: std::collections::BTreeMap<String, (usize, String)> = std::collections::BTreeMap::new();
        for (_, name, why) in &self.failed {
            let e = m.entry(why.clone()).or_insert((0, name.clone()));
            e.0 += 1;
        }
        let mut v: Vec<_> = m.into_iter().map(|(why, (n, ex))| (why, n, ex)).collect();
        v.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
        v
    }
}

impl Session {
    /// The control-flow graph of each body of the crates `only` names (and
    /// of the closures in them).
    pub fn cfgs<'s>(
        &'s self,
        crates: &[ParsedCrate<'s>],
        r: &Resolver<'s>,
        tcx: &TyCtxt<'s>,
        res: &TypeckResults,
        only: &[u32],
    ) -> CfgResults {
        // A compiler's stack: the solver recurses deeply on some types.
        std::thread::scope(|sc| {
            std::thread::Builder::new()
                .stack_size(512 << 20)
                .spawn_scoped(sc, || {
                let trace = std::env::var_os("EPITOME_CFG_TRACE").is_some();
        let index = crate::typeck::Index::new(tcx, r);
                let cx = build::Cx { tcx, r, crates, res, index: &index, next_solver: (0..crates.len()).map(|k| self.cfg_of(k).is_some_and(|c| c.is_set("epitome_next_solver"))).collect() };
                let mut owners: Vec<DefId> = res.bodies.iter().copied().filter(|d| only.contains(&r.defs[d.0 as usize].krate)).collect();
                owners.sort();
                let mut out = CfgResults::default();
                for owner in owners {
                    let guarded = |f: &dyn Fn() -> (Result<cfg::Cfg, String>, Vec<NodeId>)| {
                        std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).unwrap_or_else(|_| (Err("a panic".to_string()), Vec::new()))
                    };
                    if trace {
                        eprintln!("cfg: {}", r.def_path(owner));
                    }
                    let (built, mut closures) = guarded(&|| build::build_item(&cx, owner));
                    match built {
                        Ok(c) => out.cfgs.push(c),
                        Err(why) => out.failed.push((owner, r.def_path(owner), why)),
                    }
                    while let Some(n) = closures.pop() {
                        let (built, more) = guarded(&|| build::build_closure(&cx, owner, n));
                        closures.extend(more);
                        match built {
                            Ok(c) => out.cfgs.push(c),
                            Err(why) => out.failed.push((owner, format!("{}::{{closure@{}}}", r.def_path(owner), n.0), why)),
                        }
                    }
                }
                    out
                })
                .unwrap()
                .join()
                .unwrap()
        })
    }

    /// The source of `cfg`'s body, as it is, with what the graph does under
    /// each line it comes from: `bbN:` and its statements, and where it goes.
    /// What came from text that is not this file's (a macro's expansion) is
    /// listed after.
    pub fn annotate_cfg<'s>(&'s self, crates: &[ParsedCrate<'s>], r: &Resolver<'s>, tcx: &TyCtxt<'s>, cfg: &cfg::Cfg) -> String {
        use std::fmt::Write;
        let ast = &crates[cfg.krate as usize].files[cfg.file as usize].ast;
        let no_pos = |_: NodeId| None;
        let show = cfg::Show { tcx, r, at: &no_pos, compilable: false };
        let toks = ast.tokens_of(cfg.node);
        let (Some(first), Some(last)) = (toks.first(), toks.last()) else { return String::new() };
        let Some(src) = self.sources.find(first.0) else { return String::new() };
        let (l0, l1) = (src.locate(first.0).line, src.locate(last.0).line);
        let lines: Vec<&str> = src.text.lines().collect();
        // Where a node is in this source: its first line, or its last (for
        // what a macro made, where it was called).
        let line_of = |n: NodeId, end: bool| -> Option<usize> {
            let node = ast.node(n);
            if node.end <= node.first {
                return None;
            }
            let i = if end { node.end - 1 } else { node.first } as usize;
            let tok = ast.token_origin(i).0;
            src.contains(tok).then(|| src.locate(tok).line)
        };
        let mut notes: std::collections::BTreeMap<usize, Vec<(u32, String)>> = std::collections::BTreeMap::new();
        let mut elsewhere: Vec<(u32, String)> = Vec::new();
        let mut put = |line: Option<usize>, b: u32, text: String| match line.filter(|l| (l0..=l1).contains(l)) {
            Some(l) => notes.entry(l).or_default().push((b, text)),
            None => elsewhere.push((b, text)),
        };
        for b in cfg.reachable_sorted() {
            let data = &cfg.blocks[b.0 as usize];
            for s in &data.stmts {
                // Leaving a scope is at the end of what it is the scope of.
                let end = matches!(s.kind, cfg::StmtKind::StorageDead(_) | cfg::StmtKind::Drop(_));
                put(line_of(s.node, end), b.0, show.stmt_text(cfg, s));
            }
            if let Some((t, node)) = &data.term {
                let end = matches!(t, cfg::Term::Return);
                put(line_of(*node, end), b.0, show.term_text(cfg, t));
            }
        }
        let mut out = String::new();
        let _ = writeln!(out, "// {}: {}", cfg.name, show.legend(cfg));
        for l in l0..=l1 {
            let text = lines.get(l - 1).copied().unwrap_or("");
            let _ = writeln!(out, "{text}");
            let indent: String = text.chars().take_while(|c| c.is_whitespace()).collect();
            let mut prev = None;
            for (b, t) in notes.get(&l).into_iter().flatten() {
                let tag = if prev == Some(*b) { "     ".to_string() } else { format!("bb{b}: ") };
                prev = Some(*b);
                let _ = writeln!(out, "{indent}    //  {tag}{t}");
            }
        }
        if !elsewhere.is_empty() {
            let _ = writeln!(out, "// from elsewhere (macro expansions, and the like):");
            let mut prev = None;
            for (b, t) in &elsewhere {
                let tag = if prev == Some(*b) { "     ".to_string() } else { format!("bb{b}: ") };
                prev = Some(*b);
                let _ = writeln!(out, "//     {tag}{t}");
            }
        }
        out
    }

    /// `cfg` as Rust (see `cfg::Show`); `compilable` initialises its locals.
    pub fn show_cfg<'s>(&'s self, crates: &[ParsedCrate<'s>], r: &Resolver<'s>, tcx: &TyCtxt<'s>, cfg: &cfg::Cfg, compilable: bool) -> String {
        let ast = &crates[cfg.krate as usize].files[cfg.file as usize].ast;
        let at = |n: NodeId| {
            let t = ast.token(n).0;
            self.sources.find(t).map(|s| {
                let l = s.locate(t);
                (l.line, l.col)
            })
        };
        cfg::Show { tcx, r, at: &at, compilable }.cfg(cfg)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::session::{CrateRoot, Options};

    /// `core` from the toolchain's rust-src, if it is installed.
    fn core_src() -> Option<std::path::PathBuf> {
        let out = std::process::Command::new("rustc").args(["--print", "sysroot"]).output().ok()?;
        let root = std::path::PathBuf::from(String::from_utf8(out.stdout).ok()?.trim());
        let core = root.join("lib/rustlib/src/rust/library/core/src/lib.rs");
        core.exists().then_some(core)
    }

    /// Runs `f` on the control-flow graphs of the last of `files` (with
    /// `core`, if given).
    fn with_cfgs<T>(core: Option<std::path::PathBuf>, file: &str, f: impl FnOnce(&Session, &[ParsedCrate], &Resolver, &TyCtxt, &CfgResults) -> T) -> T {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(file);
        let session = Session::new(Options { threads: 4, cfg: Some(crate::cfg::CfgSet::host()), ..Default::default() });
        let mut roots = Vec::new();
        if let Some(c) = core {
            roots.push(CrateRoot::new("core", c));
        }
        let name = path.file_stem().unwrap().to_string_lossy().into_owned();
        roots.push(CrateRoot::new(&name, &path));
        let mut crates = session.parse_crates(roots);
        session.expand(&mut crates);
        let r = session.resolve(&crates);
        let tcx = session.collect_types(&crates, &r);
        let res = session.typeck(&crates, &r, &tcx);
        let last = crates.len() as u32 - 1;
        let out = session.cfgs(&crates, &r, &tcx, &res, &[last]);
        f(&session, &crates, &r, &tcx, &out)
    }

    #[test]
    fn small_bodies_build_and_are_valid() {
        let Some(core) = core_src() else {
            eprintln!("no rust-src: skipped");
            return;
        };
        with_cfgs(Some(core), "tests/borrowck/cfg_small.rs", |session, crates, r, tcx, out| {
            assert!(out.failed.is_empty(), "not built: {:?}", out.failed);
            assert!(out.cfgs.len() >= 12, "{} bodies", out.cfgs.len());
            for c in &out.cfgs {
                c.validate().unwrap_or_else(|e| panic!("{}: {e}", c.name));
            }
            let find = |name: &str| out.cfgs.iter().find(|c| c.name.ends_with(name)).unwrap_or_else(|| panic!("no {name}"));
            let abs = session.show_cfg(crates, r, tcx, find("::abs"), false);
            // `if x < 0`: a comparison, then a branch on it.
            assert!(abs.contains("_1 < 0"), "{abs}");
            assert!(abs.contains("bb = if"), "{abs}");
            // The loop of `sum` goes back to its head.
            let sum = find("::sum");
            let heads: Vec<_> = sum.reachable().into_iter().filter(|b| sum.blocks[b.0 as usize].term.as_ref().is_some_and(|t| t.0.successors().iter().any(|s| s.0 < b.0))).collect();
            assert!(!heads.is_empty(), "no back edge in sum");
            // Every `StorageLive` is matched by a `StorageDead` on the way out.
            let first_big = session.show_cfg(crates, r, tcx, find("::first_big"), false);
            assert!(first_big.matches("StorageLive").count() > 0 && first_big.contains("StorageDead"), "{first_big}");
        });
    }

    /// The annotated source is the source, with notes under its lines.
    #[test]
    fn annotated_source_keeps_the_source() {
        let Some(core) = core_src() else {
            eprintln!("no rust-src: skipped");
            return;
        };
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/borrowck/cfg_small.rs");
        let original = std::fs::read_to_string(&path).unwrap();
        with_cfgs(Some(core), "tests/borrowck/cfg_small.rs", |session, crates, r, tcx, out| {
            for c in out.cfgs.iter().filter(|c| c.closure.is_none()) {
                let text = session.annotate_cfg(crates, r, tcx, c);
                // Taking the notes out leaves lines of the file, in order.
                let kept: Vec<&str> = text.lines().filter(|l| !l.trim_start().starts_with("//  ") && !l.starts_with("// ")).collect();
                assert!(!kept.is_empty(), "{}: nothing", c.name);
                let mut at = 0;
                for l in &kept {
                    let found = original.lines().skip(at).position(|o| o == *l);
                    assert!(found.is_some(), "{}: `{l}` is not the next line of the source", c.name);
                    at += found.unwrap() + 1;
                }
            }
            let find = |name: &str| out.cfgs.iter().find(|c| c.name.ends_with(name)).unwrap();
            let abs = session.annotate_cfg(crates, r, tcx, find("::abs"));
            assert!(abs.contains("pub fn abs(x: i32) -> i32 {"), "{abs}");
            assert!(abs.contains("//  bb0: "), "{abs}");
            assert!(abs.contains("_2 = _1 < 0"), "{abs}");
            // The loop of `sum`: its condition's notes are on its line.
            let sum = session.annotate_cfg(crates, r, tcx, find("::sum"));
            let line = sum.lines().position(|l| l.trim() == "while i < n {").expect("the while line");
            assert!(sum.lines().nth(line + 1).unwrap().contains("//  bb"), "{sum}");
        });
    }

    /// What a file says its errors are: the lines with `//~ E0xxx`.
    fn annotated(path: &std::path::Path) -> Vec<(usize, String)> {
        let text = std::fs::read_to_string(path).unwrap();
        let mut v = Vec::new();
        for (i, l) in text.lines().enumerate() {
            if let Some(rest) = l.split("//~").nth(1) {
                for code in rest.split_whitespace() {
                    let is_code = code.len() == 5 && code.starts_with('E') && code[1..].chars().all(|c| c.is_ascii_digit());
                    if is_code {
                        v.push((i + 1, code.to_string()));
                    }
                }
            }
        }
        v
    }

    /// The errors `borrowck` finds in a file of the tests, and no others than
    /// the file says.
    fn assert_errors_as_annotated(file: &str) {
        let Some(core) = core_src() else {
            eprintln!("no rust-src: skipped");
            return;
        };
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(file);
        let mut want = annotated(&path);
        want.sort();
        let session = Session::new(Options { threads: 4, cfg: Some(crate::cfg::CfgSet::host()), ..Default::default() });
        let mut crates = session.parse_crates(vec![CrateRoot::new("core", core), CrateRoot::new("tested", &path)]);
        session.expand(&mut crates);
        let r = session.resolve(&crates);
        let tcx = session.collect_types(&crates, &r);
        let res = session.typeck(&crates, &r, &tcx);
        let mut got: Vec<(usize, String)> = session.borrowck(&crates, &r, &tcx, &res, &[1]).iter().map(|d| (d.line, d.code.to_string())).collect();
        got.sort();
        assert_eq!(got, want, "{file}: found (left), annotated (right)");
    }

    /// Moves and initialisation: the errors it says, and no others.
    #[test]
    fn moves_and_initialisation() {
        assert_errors_as_annotated("tests/borrowck/moves.rs");
    }

    /// Mutability: the errors it says, and no others.
    #[test]
    fn mutability() {
        assert_errors_as_annotated("tests/borrowck/mutability.rs");
    }

    /// Loans: the conflicts it says, and no others.
    #[test]
    fn loans() {
        assert_errors_as_annotated("tests/borrowck/loans.rs");
    }

    /// Drop check: what a destructor may read must outlive the value.
    #[test]
    fn dropck() {
        assert_errors_as_annotated("tests/borrowck/dropck.rs");
    }

    /// The rendering is Rust: `rustc` takes it (for numbers and references).
    #[test]
    fn rendered_bodies_compile() {
        let Some(core) = core_src() else {
            eprintln!("no rust-src: skipped");
            return;
        };
        let text = with_cfgs(Some(core), "tests/borrowck/cfg_small.rs", |session, crates, r, tcx, out| {
            let mut text = String::from("#![allow(warnings)]\n");
            for c in &out.cfgs {
                text += &session.show_cfg(crates, r, tcx, c, true);
                text.push('\n');
            }
            text
        });
        let dir = std::env::temp_dir().join(format!("epitome-cfg-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let src = dir.join("rendered.rs");
        std::fs::write(&src, &text).unwrap();
        let out = std::process::Command::new("rustc")
            .args(["--edition", "2021", "--crate-type", "lib", "--emit=metadata", "-o"])
            .arg(dir.join("rendered.rmeta"))
            .arg(&src)
            .output();
        let Ok(out) = out else {
            eprintln!("no rustc: skipped");
            return;
        };
        let _ = std::fs::remove_dir_all(&dir).ok();
        assert!(out.status.success(), "rustc says:\n{}\nfor:\n{text}", String::from_utf8_lossy(&out.stderr));
    }

    /// Nearly every body of `core` has one (the rest are those type checking
    /// could not type).
    #[test]
    fn core_bodies_build() {
        let Some(core) = core_src() else {
            eprintln!("no rust-src: skipped");
            return;
        };
        let session = Session::new(Options { threads: 4, cfg: Some(crate::cfg::CfgSet::host()), ..Default::default() });
        let mut crates = session.parse_crates(vec![CrateRoot::new("core", core)]);
        session.expand(&mut crates);
        let r = session.resolve(&crates);
        let tcx = session.collect_types(&crates, &r);
        let res = session.typeck(&crates, &r, &tcx);
        let out = session.cfgs(&crates, &r, &tcx, &res, &[0]);
        let invalid: Vec<_> = out.cfgs.iter().filter_map(|c| c.validate().err().map(|e| format!("{}: {e}", c.name))).take(5).collect();
        assert!(invalid.is_empty(), "invalid: {invalid:?}");
        let total = out.cfgs.len() + out.failed.len();
        assert!(total > 20_000, "{total} bodies");
        assert!(out.cfgs.len() * 1000 >= total * 995, "{} of {total} built; not built: {:?}", out.cfgs.len(), &out.reasons()[..out.reasons().len().min(8)]);
    }
}

/// Whether all of a node came from between the brackets of a macro call (it
/// is the program's own, though a macro passed it on): a declaration in the
/// arguments of `println!`, not one the macro makes.
pub(crate) fn written_by_caller(ast: &Ast<'_>, n: NodeId) -> bool {
    let nd = ast.node(n);
    nd.end > nd.first && (nd.first as usize..nd.end as usize).all(|j| j < ast.original_len as usize || passed_in(ast, j).is_some())
}

/// Token `i`, if a macro's expansion has it from between the brackets of the
/// call it came of.
pub(crate) fn passed_in_token(ast: &Ast<'_>, i: usize) -> bool {
    i < ast.tokens.len() && passed_in(ast, i).is_some()
}

fn passed_in<'a>(ast: &Ast<'a>, i: usize) -> Option<&'a str> {
    let call = ast.origin_of(i) as usize;
    if call == i {
        return None;
    }
    let own = ast.tokens.get(i)?.0.as_ptr() as usize;
    let written = &ast.tokens[call..];
    let mut depth = 0usize;
    let mut open = None;
    for t in written {
        match t.0 {
            "(" | "[" | "{" => {
                open.get_or_insert(t.0.as_ptr() as usize);
                depth += 1;
            }
            ")" | "]" | "}" if depth > 0 => {
                depth -= 1;
                if depth == 0 {
                    return (open? < own && own < t.0.as_ptr() as usize).then_some(ast.tokens[i].0);
                }
            }
            // (Not a call with brackets: a `derive`, say.)
            ";" if depth == 0 => return None,
            _ => {}
        }
    }
    None
}
