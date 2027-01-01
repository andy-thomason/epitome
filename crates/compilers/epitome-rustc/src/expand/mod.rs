//! Macro expansion: `macro_rules!`, macros 2.0 (`macro m { ... }`), and the
//! built-in macros, across all the crates of a session.
//!
//! Expansion runs in rounds, each in parallel over every file:
//!
//! 1. **Collect** the macro definitions of every file, with where each is
//!    in the crate's text (`ParsedFile::pos` and the token) and in which
//!    module it is visible.
//! 2. **Expand** every call in every file whose macro can be found, and
//!    the calls in what they expand to, up to the recursion limit. Only
//!    the file being expanded is changed, so files are independent jobs.
//! 3. **Load** the files of any `mod` items expansion made.
//!
//! Rounds repeat until one changes nothing: macros made by macros, and
//! modules declared inside `cfg_select!`, take a round each.
//!
//! A call `m!` finds, in order: the last `macro_rules! m` before it in its
//! module or an enclosing one (a module's macros reach its parent after
//! the `mod` item if it has `#[macro_use]`); a macro exported by a crate
//! in its macro prelude (`#[macro_use] extern crate`, and `std` or `core`
//! unless `no_std` or `no_core`); a built-in. A path (`$crate::m!`,
//! `core::m!`, `self::a::m!`) looks in the named crate (its exported
//! macros, then any macro of that name).
//!
//! Macros brought in by `use` are found by name in the crate (or a prelude
//! crate) for now; name resolution will follow the `use` itself.

pub mod asm;
pub mod builtin;
pub mod allocator;
pub mod derive;
pub mod format;
pub mod mbe;

pub(crate) use mbe::match_delims as mbe_delims;

use crate::error::ErrorKind;
use crate::ast::{Ast, Kind, NodeId};
use crate::hash::FastMap;
use crate::lexer::{Edition, Token, lex};
use crate::parse::{Fragment, parse_fragment};
use crate::pool;
use crate::session::{ParsedCrate, ParsedFile, ScopeName, ScopeStep, Session, has_attribute, node_pos};
use crate::source::Error;
use mbe::{Rules, Transcribe};
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

/// How deep expansions may nest, as rustc's default `recursion_limit`.
const RECURSION_LIMIT: usize = 128;

/// Rounds of expansion before giving up.
const MAX_ROUNDS: usize = 64;

/// Text that synthetic tokens are slices of.
static SYNTH: &str = "():::$crate";

fn synth(range: std::ops::Range<usize>) -> Token<'static> {
    Token(&SYNTH[range])
}

/// A local macro's `$crate` is `crate`; but in a macro that the expansion
/// defines (`macro_rules! inner { () => { $crate::S } }`) it stays
/// `$crate`, to mean this crate wherever that macro is used.
fn keep_dollar_crate(tokens: Vec<Token<'_>>) -> Vec<Token<'_>> {
    if !tokens.iter().any(|t| t.0 == "macro_rules") {
        return tokens;
    }
    let dollar_crate = synth(6..11);
    let mut out = Vec::with_capacity(tokens.len());
    for t in tokens {
        if std::ptr::eq(t.0, dollar_crate.0) {
            out.push(synth(5..6));
        }
        out.push(t);
    }
    out
}

/// Whether a token is one expansion made up (a parenthesis around a
/// transcribed expression), not a slice of any source.
pub fn is_synthetic(t: Token) -> bool {
    let p = t.0.as_ptr() as usize;
    let s = SYNTH.as_ptr() as usize;
    p >= s && p < s + SYNTH.len()
}

/// What a macro is.
#[derive(Clone)]
pub enum MacroKind<'s> {
    Rules(Arc<Rules<'s>>),
    /// A procedural macro: its library, and which kind it is.
    Proc(std::path::PathBuf, crate::proc_macro::ProcMacroKind),
    /// A built-in, by its name: `#[rustc_builtin_macro]` on a definition,
    /// or a known name when no definition is found.
    Builtin(&'s str),
}

/// A macro definition.
#[derive(Clone)]
pub struct MacroDef<'s> {
    pub name: &'s str,
    pub krate: usize,
    /// Its file (an index into the crate's files) and item.
    pub file: u32,
    pub node: NodeId,
    /// Where it is in the crate's text.
    pub pos: Vec<u32>,
    /// The module path it is visible in (and below), after `#[macro_use]`.
    pub scope: Vec<ScopeName>,
    /// `#[macro_export]`: at the crate root, for other crates.
    pub exported: bool,
    /// A macro 2.0 (`macro m`), found by path, not by text order.
    pub item: bool,
    /// `#[rustc_macro_transparency = "transparent"]`: its `$crate` is the
    /// call site's crate.
    pub transparent: bool,
    /// `#[unstable(feature = "x")]`: the feature a call needs.
    pub unstable: Option<String>,
    pub kind: MacroKind<'s>,
}

/// What a session's expansion did, for progress reports.
#[derive(Default, Debug)]
pub struct ExpandStats {
    pub rounds: usize,
    pub expanded: usize,
    /// Calls to built-ins that are left for later stages (`format_args!`,
    /// `asm!`).
    pub builtins_left: usize,
    /// Calls whose macro was not found, by name.
    pub unresolved: BTreeMap<String, usize>,
    /// The same, by crate.
    pub unresolved_by_crate: BTreeMap<usize, BTreeMap<String, usize>>,
    /// Calls whose macro was found only by searching for its name (not by
    /// scope, path or import): proc macros of crates outside the session.
    pub found_by_name: BTreeMap<String, usize>,
    pub files_loaded: usize,
    /// Calls expanded in each round.
    pub per_round: Vec<usize>,
    /// Calls expanded in the last round, by macro: what kept the rounds
    /// going if they reached the limit.
    pub last_round: BTreeMap<String, usize>,
}

/// Every macro of the session, indexed for lookup.
struct Macros<'s> {
    defs: Vec<MacroDef<'s>>,
    /// Per crate: name to definitions, in text order.
    by_name: Vec<FastMap<&'s str, Vec<usize>>>,
    /// Per crate: exported name to definition (the last).
    exported: Vec<FastMap<&'s str, usize>>,
    /// Per crate: crates whose exported macros are in scope by name.
    prelude: Vec<Vec<usize>>,
    /// Per crate: the tokens `$crate` becomes in another crate (`::name`).
    crate_path: Vec<Vec<Token<'s>>>,
    /// Definitions by crate, file and item, to match name resolution's.
    by_node: FastMap<(usize, u32, NodeId), usize>,
    /// The crates with proc-macro libraries of their own.
    proc_crates: Vec<usize>,
}

/// The macros each file defines, and the revision of its tree they were
/// found in: by crate and the file's place in it.
type FileDefs<'s> = FastMap<(usize, Vec<u32>), ((usize, u32), Vec<MacroDef<'s>>)>;

impl Session {
    /// Expands every macro call it can in `crates`, loading the files of
    /// any modules that expansion declares.
    pub fn expand<'s>(&'s self, crates: &mut [ParsedCrate<'s>]) -> ExpandStats {
        let mut stats = ExpandStats::default();
        let crate_path: Vec<Vec<Token<'s>>> = crates
            .iter()
            .map(|c| {
                let name = self.add_text("<crate name>", c.name.clone());
                vec![synth(2..3), synth(3..4), Token(name)]
            })
            .collect();
        let crate_index: FastMap<String, usize> = crates.iter().enumerate().map(|(i, c)| (c.name.clone(), i)).collect();
        // Calls that fail are tried again each round (a later round may
        // define what they need), so only the last round's errors count.
        let mut round_errors: Vec<(usize, Error<'s>)> = Vec::new();
        let mut emitted_errors: Vec<(usize, Error<'s>)> = Vec::new();
        let procs = self.list_proc_macros(crates);
        let mut defs_of_files = FileDefs::default();
        let mut strict = false;
        for round in 0..MAX_ROUNDS {
            stats.rounds = round + 1;
            let (mut macros, def_errors) = self.collect_macros(crates, &crate_index, &crate_path, &mut defs_of_files);
            macros.add_proc_macros(&procs);
            if round == 0 {
                // Definitions that failed to compile, reported once.
                for (k, errors) in def_errors {
                    crates[k].errors.extend(errors);
                }
            }
            let deferred = std::sync::atomic::AtomicBool::new(false);
            let results: Mutex<Vec<(usize, FileResult<'s>)>> = Mutex::new(Vec::new());
            let resolver = crate::resolve::module_tree(self, crates);
            let lookups = Lookups::default();
            let editions: Vec<Edition> = crates.iter().map(|c| c.edition).collect();
            // Per crate: the features it enables (`None` for the library's own crates).
            let features: Vec<Option<Vec<String>>> = crates
                .iter()
                .map(|c| {
                    if matches!(c.name.as_str(), "core" | "alloc" | "std" | "proc_macro" | "test" | "panic_unwind" | "panic_abort" | "unwind") {
                        return None;
                    }
                    let mut v = Vec::new();
                    if let Some(file) = c.files.first() {
                        let ast = &file.ast;
                        for &a in ast.children(ast.root) {
                            if ast.kind(a) == Kind::InnerAttribute && ast.child(a, Kind::Path).is_some_and(|p| ast.text(p) == "feature") {
                                v.extend(ast.tokens_of(a).iter().map(|t| t.0.to_string()));
                            }
                        }
                    }
                    Some(v)
                })
                .collect();
            let names: Vec<String> = crates.iter().map(|c| c.name.clone()).collect();
            let dirs: Vec<std::path::PathBuf> = crates.iter().map(|c| c.dir.clone()).collect();
            let jobs: Vec<(usize, usize, &mut ParsedFile<'s>)> = crates
                .iter_mut()
                .enumerate()
                .flat_map(|(k, c)| c.files.iter_mut().enumerate().map(move |(i, f)| (k, i, f)))
                .collect();
            pool::run(self.threads(), jobs, |(k, i, file), _| {
                let mut x = Expander {
                    session: self,
                    macros: &macros,
                    lookups: &lookups,
                    resolver: &resolver,
                    file_index: i as u32,
                    mods: vec![resolver.file_modules[k][i]],
                    krate: k,
                    found_by_name: std::cell::RefCell::new(Vec::new()),
                    segs: Vec::new(),
                    dir: &dirs[k],
                    crate_name: &names[k],
                    edition: editions[k],
                    editions: &editions,
                    features: &features,
                    deferred: &deferred,
                    strict,
                    result: FileResult::default(),
                };
                x.expand_file(file);
                x.result.found_by_name = x.found_by_name.take();
                results.lock().unwrap().push((k, x.result));
            });
            let mut results = results.into_inner().unwrap();
            results.sort_by_key(|r| r.0);
            let mut expanded = 0;
            stats.last_round.clear();
            round_errors.clear();
            for (k, r) in results {
                expanded += r.expanded;
                stats.builtins_left += r.builtins_left;
                for n in r.unresolved {
                    *stats.unresolved.entry(n.to_string()).or_default() += 1;
                    *stats.unresolved_by_crate.entry(k).or_default().entry(n.to_string()).or_default() += 1;
                }
                for n in r.names {
                    *stats.last_round.entry(n.to_string()).or_default() += 1;
                }
                for n in r.found_by_name {
                    *stats.found_by_name.entry(n.to_string()).or_default() += 1;
                }
                round_errors.extend(r.errors.into_iter().map(|e| (k, e)));
                emitted_errors.extend(r.emitted.into_iter().map(|e| (k, e)));
            }
            stats.expanded += expanded;
            stats.per_round.push(expanded);
            let loaded = self.load_new_modules(crates);
            stats.files_loaded += loaded;
            // The same number again and again: calls whose expansions
            // bring the same calls back, which more rounds will not end.
            let stuck = stats.per_round.len() > 12 && stats.per_round.iter().rev().take(8).all(|&n| n == expanded);
            if expanded == 0 && loaded == 0 && !strict && deferred.load(std::sync::atomic::Ordering::Relaxed) {
                // Nothing left but names waiting for an expansion that is not to come.
                strict = true;
                continue;
            }
            if expanded == 0 && loaded == 0 || stuck && loaded == 0 {
                break;
            }
            strict = false;
            // Calls left over are counted again next round; keep only the
            // last round's.
            stats.builtins_left = 0;
            stats.unresolved.clear();
            stats.unresolved_by_crate.clear();
        }
        for (k, e) in round_errors.into_iter().chain(emitted_errors) {
            crates[k].errors.push(e);
        }
        stats
    }

    /// Finds every macro definition, in parallel over files.
    #[allow(clippy::type_complexity)]
    fn collect_macros<'s>(
        &'s self,
        crates: &[ParsedCrate<'s>],
        crate_index: &FastMap<String, usize>,
        crate_path: &[Vec<Token<'s>>],
        known: &mut FileDefs<'s>,
    ) -> (Macros<'s>, Vec<(usize, Vec<Error<'s>>)>) {
        // A file's definitions are found again only if it has changed.
        type Found<'s> = (usize, u32, (usize, u32), Option<Vec<MacroDef<'s>>>, Vec<Error<'s>>);
        let found: Mutex<Vec<Found<'s>>> = Mutex::new(Vec::new());
        let jobs: Vec<(usize, u32, &ParsedFile<'s>)> = crates
            .iter()
            .enumerate()
            .flat_map(|(k, c)| c.files.iter().enumerate().map(move |(i, f)| (k, i as u32, f)))
            .collect();
        let before = &*known;
        pool::run(self.threads(), jobs, |(k, i, f), _| {
            let revision = f.ast.revision();
            let mut errors = Vec::new();
            let defs = before.get(&(k, f.pos.clone())).is_none_or(|x| x.0 != revision).then(|| {
                let mut defs = Vec::new();
                let mut scope = f.scope.clone();
                collect_defs(&f.ast, f.ast.root, (f, k, i, crates[k].edition, self), &mut scope, &mut defs, &mut errors);
                defs
            });
            found.lock().unwrap().push((k, i, revision, defs, errors));
        });
        let mut found = found.into_inner().unwrap();
        // A fixed order, whatever order the jobs ran in.
        found.sort_by_key(|x| (x.0, x.1));
        let mut m = Macros {
            defs: Vec::new(),
            by_name: vec![FastMap::default(); crates.len()],
            exported: vec![FastMap::default(); crates.len()],
            prelude: crates.iter().map(|c| macro_prelude(c, crate_index)).collect(),
            crate_path: crate_path.to_vec(),
            by_node: FastMap::default(),
            proc_crates: Vec::new(),
        };
        let mut errs = Vec::new();
        let mut all: Vec<MacroDef<'s>> = Vec::new();
        for (k, i, revision, defs, errors) in found {
            let pos = crates[k].files[i as usize].pos.clone();
            if let Some(defs) = defs {
                known.insert((k, pos.clone()), (revision, defs));
            }
            // (Loading a module moves the files after it.)
            all.extend(known[&(k, pos)].1.iter().map(|d| MacroDef { file: i, ..d.clone() }));
            if !errors.is_empty() {
                errs.push((k, errors));
            }
        }
        all.sort_by(|a, b| (a.krate, &a.pos).cmp(&(b.krate, &b.pos)));
        for (i, d) in all.iter().enumerate() {
            m.by_node.insert((d.krate, d.file, d.node), i);
            m.by_name[d.krate].entry(d.name).or_default().push(i);
            if d.exported {
                m.exported[d.krate].insert(d.name, i);
            }
        }
        m.defs = all;
        (m, errs)
    }
}

impl<'s> Macros<'s> {
    /// Adds each crate's procedural macros, found by name like a macro
    /// brought in by `use`.
    fn add_proc_macros(&mut self, procs: &[Vec<(&'s str, std::path::PathBuf, crate::proc_macro::ProcMacroKind)>]) {
        for (k, list) in procs.iter().enumerate() {
            if !list.is_empty() {
                self.proc_crates.push(k);
            }
            for (name, lib, kind) in list {
                let i = self.defs.len();
                self.defs.push(MacroDef {
                    name,
                    krate: k,
                    file: u32::MAX,
                    node: NodeId(0),
                    pos: Vec::new(),
                    scope: Vec::new(),
                    exported: false,
                    item: true,
                    transparent: false,
                    unstable: None,
                    kind: MacroKind::Proc(lib.clone(), *kind),
                });
                self.by_name[k].entry(name).or_default().push(i);
            }
        }
    }
}

impl Session {
    /// The procedural macros of each crate's libraries.
    #[allow(clippy::type_complexity)]
    fn list_proc_macros<'s>(
        &'s self,
        crates: &mut [ParsedCrate<'s>],
    ) -> Vec<Vec<(&'s str, std::path::PathBuf, crate::proc_macro::ProcMacroKind)>> {
        let mut cache: FastMap<std::path::PathBuf, Vec<(&'s str, crate::proc_macro::ProcMacroKind)>> =
            FastMap::default();
        let mut out = Vec::new();
        for c in crates.iter_mut() {
            let mut list = Vec::new();
            for (_, lib) in &c.proc_macros {
                let jit = self.options.proc_macro_jit.get(lib);
                let host = self.options.proc_macro_hosts.contains(lib);
                let server = self.proc_macro_server.as_ref();
                if server.is_none() && !host && jit.is_none() {
                    c.errors.push(Error::new("", ErrorKind::NoProcMacroServer));
                    break;
                }
                if !cache.contains_key(lib) {
                    let listed = if let Some(j) = jit {
                        Ok(j.macros.iter().map(|m| (m.name.clone(), m.kind)).collect())
                    } else if host {
                        crate::proc_macro::Host::list_macros(lib)
                    } else {
                        server.unwrap().list_macros(lib)
                    };
                    match listed {
                        Ok(ms) => {
                            let ms = ms.into_iter().map(|(n, k)| (self.add_text("<proc macro>", n), k)).collect();
                            cache.insert(lib.clone(), ms);
                        }
                        Err(e) => {
                            c.errors.push(Error::new("", e));
                            cache.insert(lib.clone(), Vec::new());
                        }
                    }
                }
                list.extend(cache[lib].iter().map(|(n, k)| (*n, lib.clone(), *k)));
            }
            c.proc_macro_names = list.iter().map(|d| d.0.to_string()).collect();
            out.push(list);
        }
        out
    }
}

/// The crates whose exported macros a crate can use by name: those of
/// `#[macro_use] extern crate`, and `std` (or `core` with `no_std`).
fn macro_prelude(c: &ParsedCrate, crate_index: &FastMap<String, usize>) -> Vec<usize> {
    let mut out = Vec::new();
    let Some(root) = c.files.first() else { return out };
    let ast = &root.ast;
    let inner = |name: &str| {
        ast.children(ast.root).iter().any(|&a| {
            ast.kind(a) == Kind::InnerAttribute && ast.child(a, Kind::Path).is_some_and(|p| ast.text(p) == name)
        })
    };
    for &item in ast.children(ast.root) {
        if ast.kind(item) == Kind::ExternCrate && has_attribute(ast, item, "macro_use") {
            let name = ast.child(item, Kind::Name).map(|n| ast.token(n).ident_name());
            if let Some(&i) = name.and_then(|n| crate_index.get(n)) {
                out.push(i);
            }
        }
    }
    if !inner("no_core") {
        let implicit = if inner("no_std") { "core" } else { "std" };
        if let Some(&i) = crate_index.get(implicit).or_else(|| crate_index.get("core")) {
            out.push(i);
        }
    }
    out
}

/// The module path a definition is visible in: its scope, less any
/// trailing `#[macro_use]` modules, whose macros reach their parent.
fn effective_scope(scope: &[ScopeStep]) -> Vec<ScopeName> {
    let mut n = scope.len();
    while n > 0 && scope[n - 1].macro_use {
        n -= 1;
    }
    scope[..n].iter().map(|s| s.name.clone()).collect()
}

fn collect_defs<'s>(
    ast: &Ast<'s>,
    id: NodeId,
    at: (&ParsedFile<'s>, usize, u32, Edition, &Session),
    scope: &mut Vec<ScopeStep>,
    out: &mut Vec<MacroDef<'s>>,
    errors: &mut Vec<Error<'s>>,
) {
    let (file, krate, file_index, crate_edition, session) = at;
    for &k in ast.children(id) {
        match ast.kind(k) {
            Kind::MacroRules | Kind::MacroDef => {
                let Some(name) = ast.child(k, Kind::Name).map(|n| ast.token(n).ident_name()) else { continue };
                let mut pos = file.pos.clone();
                pos.extend(node_pos(ast, k));
                let item = ast.kind(k) == Kind::MacroDef;
                let builtin = ast.children(k).iter().copied().find(|&a| {
                    ast.kind(a) == Kind::Attribute
                        && ast.child(a, Kind::Path).is_some_and(|p| ast.text(p) == "rustc_builtin_macro")
                });
                let kind = if let Some(a) = builtin {
                    // `#[rustc_builtin_macro(core_panic)]` names the
                    // built-in; plain `#[rustc_builtin_macro]` is the
                    // macro's own name.
                    let named = ast
                        .child(a, Kind::TokenTree)
                        .and_then(|tt| ast.tokens_of(tt).get(1).copied())
                        .filter(|t| t.is_ident())
                        .map(|t| t.0);
                    MacroKind::Builtin(named.unwrap_or(name))
                } else {
                    let tts: Vec<NodeId> =
                        ast.children(k).iter().copied().filter(|&c| ast.kind(c) == Kind::TokenTree).collect();
                    // A macro a procedural macro wrote is in that macro's
                    // crate's edition.
                    let edition = tts
                        .first()
                        .and_then(|&t| ast.tokens_of(t).first().copied())
                        .and_then(|t| session.proc_edition_of(t.0))
                        .unwrap_or(crate_edition);
                    let compiled = match tts.as_slice() {
                        // `macro_rules! m { rules }` and `macro m { rules }`.
                        [body] => Rules::compile(inner(ast, *body), edition),
                        // `macro m(args) { body }`: one rule.
                        [args, body] => Rules::compile_one(ast.tokens_of(*args), ast.tokens_of(*body), edition),
                        _ => continue,
                    };
                    match compiled {
                        Ok(r) => MacroKind::Rules(Arc::new(r)),
                        Err(e) => {
                            errors.push(e);
                            continue;
                        }
                    }
                };
                out.push(MacroDef {
                    name,
                    krate,
                    file: file_index,
                    node: k,
                    pos,
                    scope: effective_scope(scope),
                    exported: has_attribute(ast, k, "macro_export"),
                    item,
                    transparent: crate::session::attribute_value(ast, k, "rustc_macro_transparency")
                        .is_some_and(|v| v == "transparent"),
                    unstable: ast
                        .children(k)
                        .iter()
                        .copied()
                        .find(|&a| ast.kind(a) == Kind::Attribute && ast.child(a, Kind::Path).is_some_and(|p| ast.text_is(p, "unstable")))
                        .and_then(|a| ast.tokens_of(a).iter().map(|t| t.0).skip_while(|&w| w != "feature").nth(2).map(|w| w.trim_matches('"').to_string())),
                    kind,
                });
            }
            Kind::Mod => {
                let name = ast.child(k, Kind::Name).map_or("", |n| ast.token(n).ident_name());
                scope.push(ScopeStep { name: ScopeName::Mod(name.into()), macro_use: has_attribute(ast, k, "macro_use") });
                collect_defs(ast, k, at, scope, out, errors);
                scope.pop();
            }
            Kind::Block => {
                scope.push(ScopeStep { name: block_scope(file, k), macro_use: false });
                collect_defs(ast, k, at, scope, out, errors);
                scope.pop();
            }
            Kind::TokenTree => {}
            kind if !kind.is_leaf() => collect_defs(ast, k, at, scope, out, errors),
            _ => {}
        }
    }
}

/// A name for a block's scope, unique in the crate.
fn block_scope(file: &ParsedFile, block: NodeId) -> ScopeName {
    ScopeName::Block(file.source as *const _ as usize, block.0)
}

/// The tokens between a token tree's delimiters.
fn inner<'p, 'a>(ast: &'p Ast<'a>, tt: NodeId) -> &'p [Token<'a>] {
    let t = ast.tokens_of(tt);
    if t.len() >= 2 { &t[1..t.len() - 1] } else { &[] }
}

#[derive(Default)]
struct FileResult<'s> {
    expanded: usize,
    found_by_name: Vec<&'s str>,
    names: Vec<&'s str>,
    builtins_left: usize,
    unresolved: Vec<&'s str>,
    errors: Vec<Error<'s>>,
    /// Errors that macros emitted as they ran: kept whatever the later rounds do.
    emitted: Vec<Error<'s>>,
}

/// Where a call is, which decides what its expansion is parsed as.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Place {
    Items,
    /// Statements; `true` if the call was followed by `;`.
    Stmts(bool),
    Expr,
    Type,
    /// A type in a generic argument list, where a constant can stand too.
    GenericArg,
    Pattern,
}

/// What a macro of one name, written without a path, resolves to from a
/// module of a crate. Neither the module tree nor the definitions change
/// within a round, so the answer holds for it; most names asked for are
/// attributes (`inline`, `stable`), which resolve to nothing after a search
/// of every scope.
type Lookups<'s> = std::sync::RwLock<FastMap<(usize, crate::resolve::ModId, &'s str), Option<crate::resolve::DefId>>>;

struct Expander<'x, 's> {
    session: &'s Session,
    macros: &'x Macros<'s>,
    lookups: &'x Lookups<'s>,
    /// The module tree and imports as the round began.
    resolver: &'x crate::resolve::Resolver<'s>,
    file_index: u32,
    /// The modules the walk is in (file, inline modules, blocks with items).
    mods: Vec<crate::resolve::ModId>,
    krate: usize,
    /// Calls found only by searching for their macro's name.
    found_by_name: std::cell::RefCell<Vec<&'s str>>,
    /// A path's segments, while it is looked up: kept, to be used again.
    segs: Vec<&'s str>,
    /// The crate root's directory.
    dir: &'x std::path::Path,
    crate_name: &'x str,
    edition: Edition,
    /// Every crate's edition, for what other crates' macros write.
    editions: &'x [Edition],
    /// Every crate's enabled features (`None`: the library's own).
    features: &'x [Option<Vec<String>>],
    /// A macro 2.0's own name is waited for (the round after its expansion defines it): set when one was.
    deferred: &'x std::sync::atomic::AtomicBool,
    /// No round is left to wait for.
    strict: bool,
    result: FileResult<'s>,
}

impl<'x, 's> Expander<'x, 's> {
    fn expand_file(&mut self, file: &mut ParsedFile<'s>) {
        let mut scope = file.scope.clone();
        let root = file.ast.root;
        self.walk(file, root, &mut scope, 0);
    }

    /// Expands the calls under `id`.
    fn walk(&mut self, file: &mut ParsedFile<'s>, id: NodeId, scope: &mut Vec<ScopeStep>, depth: usize) {
        let kind = file.ast.kind(id);
        let module = self.resolver.module_of.get(&(self.krate as u32, self.file_index, id)).copied();
        if let Some(m) = module {
            self.mods.push(m);
        }
        let pushed = match kind {
            Kind::Mod if id != file.ast.root => {
                let name = file.ast.child(id, Kind::Name).map_or("", |n| file.ast.token(n).ident_name());
                scope.push(ScopeStep { name: ScopeName::Mod(name.into()), macro_use: has_attribute(&file.ast, id, "macro_use") });
                true
            }
            Kind::Block => {
                scope.push(ScopeStep { name: block_scope(file, id), macro_use: false });
                true
            }
            _ => false,
        };
        // The new children, made only once one of them changes.
        let mut out: Option<Vec<NodeId>> = None;
        for i in 0..file.ast.children(id).len() {
            let k = file.ast.children(id)[i];
            // Attribute macros and derives on an item.
            if let Some(nodes) = self.expand_item_attrs(file, k, kind) {
                let out = out.get_or_insert_with(|| file.ast.children(id)[..i].to_vec());
                let place = if kind == Kind::Block { Place::Stmts(false) } else { Place::Items };
                for n in nodes {
                    if n == k {
                        self.walk_child(file, k, scope, depth);
                        out.push(k);
                    } else {
                        self.walk_new(file, n, place, scope, depth + 1, out);
                    }
                }
                continue;
            }
            let expanded = match self.place_of(&file.ast, kind, k) {
                Some((call, place)) => self.expand_call(file, call, place, scope).map(|nodes| (nodes, place)),
                None => {
                    self.walk_child(file, k, scope, depth);
                    None
                }
            };
            match expanded {
                Some((nodes, place)) => {
                    let out = out.get_or_insert_with(|| file.ast.children(id)[..i].to_vec());
                    for n in nodes {
                        self.walk_new(file, n, place, scope, depth + 1, out);
                    }
                }
                None => {
                    if let Some(out) = &mut out {
                        out.push(k);
                    }
                }
            }
        }
        if let Some(out) = out {
            file.ast.set_children(id, &out);
        }
        if pushed {
            scope.pop();
        }
        if module.is_some() {
            self.mods.pop();
        }
    }

    fn walk_child(&mut self, file: &mut ParsedFile<'s>, k: NodeId, scope: &mut Vec<ScopeStep>, depth: usize) {
        let kind = file.ast.kind(k);
        if !kind.is_leaf()
            && !matches!(kind, Kind::MacroRules | Kind::MacroDef | Kind::Attribute | Kind::InnerAttribute)
        {
            self.walk(file, k, scope, depth);
        }
    }

    /// A node made by an expansion: if it is itself a call, expand it
    /// (one level deeper); otherwise expand the calls inside it.
    fn walk_new(
        &mut self,
        file: &mut ParsedFile<'s>,
        n: NodeId,
        place: Place,
        scope: &mut Vec<ScopeStep>,
        depth: usize,
        out: &mut Vec<NodeId>,
    ) {
        if depth > RECURSION_LIMIT {
            let at = file.ast.token(n).0;
            self.result.errors.push(Error::new(at, ErrorKind::RecursionLimit));
            out.push(n);
            return;
        }
        let call = match file.ast.kind(n) {
            Kind::MacroCall | Kind::TypeMacro | Kind::PatMacro => Some(n),
            Kind::ExprStmt if matches!(place, Place::Stmts(_)) => {
                file.ast.children(n).iter().copied().find(|&c| file.ast.kind(c) == Kind::MacroCall)
            }
            _ => None,
        };
        let inner_place = match (place, file.ast.kind(n)) {
            (Place::Stmts(_), Kind::ExprStmt) => Place::Stmts(true),
            (Place::Stmts(_), Kind::MacroCall) => Place::Stmts(false),
            (p, _) => p,
        };
        if let Some(call) = call
            && let Some(nodes) = self.expand_call(file, call, inner_place, scope)
        {
            for m in nodes {
                self.walk_new(file, m, inner_place, scope, depth + 1, out);
            }
            return;
        }
        // An item an expansion made: its attribute macros and derives see it
        // as it is, before the macros in it are expanded.
        let parent = match place {
            Place::Items => Some(Kind::Mod),
            Place::Stmts(_) => Some(Kind::Block),
            _ => None,
        };
        let derives = file.ast.children(n).iter().any(|&a| file.ast.kind(a) == Kind::Attribute && file.ast.child(a, Kind::Path).is_some_and(|p| file.ast.text(p) == "derive"));
        if let Some(parent) = parent
            && derives
            && let Some(nodes) = self.expand_item_attrs(file, n, parent)
        {
            for m in nodes {
                if m == n {
                    self.walk_child(file, n, scope, depth);
                    out.push(n);
                } else {
                    self.walk_new(file, m, place, scope, depth + 1, out);
                }
            }
            return;
        }
        self.walk_child(file, n, scope, depth);
        out.push(n);
    }

    /// If child `k` of a node of kind `parent` is a macro call, the call
    /// and what its expansion is parsed as.
    fn place_of(&self, ast: &Ast<'s>, parent: Kind, k: NodeId) -> Option<(NodeId, Place)> {
        match ast.kind(k) {
            Kind::TypeMacro if parent == Kind::GenericArgs => Some((k, Place::GenericArg)),
            Kind::TypeMacro => Some((k, Place::Type)),
            Kind::PatMacro => Some((k, Place::Pattern)),
            Kind::MacroCall => Some((
                k,
                match parent {
                    Kind::Crate | Kind::Mod | Kind::Trait | Kind::Impl | Kind::ExternBlock => Place::Items,
                    // A tail call, or `m! { }` as a statement: its value is
                    // kept.
                    Kind::Block => Place::Stmts(false),
                    _ => Place::Expr,
                },
            )),
            // `#[cfg(..)] m! { .. }` as a block's statement (cfg-if writes
            // `#[cfg(..)] $crate::cfg_if! { @__temp_group .. }`): statements,
            // not an expression.
            Kind::AttrExpr if parent == Kind::Block => {
                let attr = |c: NodeId| matches!(ast.kind(c), Kind::Attribute | Kind::DocComment);
                let mut kids = ast.children(k).iter().copied().filter(|&c| !attr(c));
                let call = kids.next().filter(|&c| ast.kind(c) == Kind::MacroCall)?;
                kids.next().is_none().then_some((call, Place::Stmts(false)))
            }
            Kind::ExprStmt if parent == Kind::Block => {
                let call = ast.children(k).iter().copied().find(|&c| ast.kind(c) == Kind::MacroCall)?;
                // `m!(...);`: the statements it gives, with the last one's
                // value dropped (attributes on it, `#[inline] m!();`, are
                // inert).
                let others =
                    ast.children(k).iter().filter(|&&c| !matches!(ast.kind(c), Kind::Attribute | Kind::DocComment));
                (others.count() == 1).then_some((call, Place::Stmts(true)))
            }
            _ => None,
        }
    }

    /// Expands one call. Returns the nodes that replace it, or `None` to
    /// leave it.
    fn expand_call(
        &mut self,
        file: &mut ParsedFile<'s>,
        call: NodeId,
        place: Place,
        scope: &[ScopeStep],
    ) -> Option<Vec<NodeId>> {
        let ast = &file.ast;
        let path = ast.child(call, Kind::Path)?;
        let tt = ast.child(call, Kind::TokenTree)?;
        let segs: Vec<&'s str> = ast
            .children(path)
            .iter()
            .filter(|&&s| ast.kind(s) == Kind::Segment)
            .map(|&s| ast.token(s).ident_name())
            .collect();
        let root = ast.child(path, Kind::PathRoot).map(|n| ast.token(n));
        let name = *segs.last()?;
        let mut pos = file.pos.clone();
        pos.extend(node_pos(ast, call));
        let module = scope;
        let def = self.resolve(&segs, root, &pos, module);
        // A macro marked `#[unstable]`, called (as written) without its feature.
        if let Some(d) = def
            && let Some(feature) = &self.macros.defs[d].unstable
            && ast.is_original(call)
            && self.features[self.krate].as_ref().is_some_and(|f| !f.iter().any(|w| w.trim_matches('"') == feature))
        {
            let at = ast.token(path).0;
            self.result.emitted.push(Error::new(at, ErrorKind::Unstable));
        }
        let input: Vec<Token<'s>> = self.desugar_docs(inner(ast, tt));
        let call_tok = ast.node(call).first as usize;
        let eof = ast.tokens_of(tt).last().map_or(Token(""), |t| Token(&t.0[..0]));
        // `asm!` stays a call; its templates and operands' expressions
        // are added to it, for the later stages.
        let is_asm = match def {
            Some(d) => matches!(&self.macros.defs[d].kind, MacroKind::Builtin(b) if *b == "asm"),
            None => name == "asm",
        };
        if is_asm {
            self.asm_children(file, call, call_tok, &input, &pos, module);
            self.result.builtins_left += 1;
            return None;
        }
        let builtin_name = match def {
            Some(d) => match &self.macros.defs[d].kind {
                MacroKind::Builtin(b) => Some(*b),
                _ => None,
            },
            None => builtin::is_builtin(name).then_some(name),
        };
        let input = match builtin_name {
            Some("env" | "option_env" | "include" | "include_bytes" | "include_str") => {
                self.eager_args(file, call, input, &pos, module, false, 0)
            }
            Some("concat") => self.eager_args(file, call, input, &pos, module, true, 0),
            _ => input,
        };
        let tokens = match def {
            Some(d) => match &self.macros.defs[d].kind {
                MacroKind::Rules(rules) => {
                    let make = |s: String| Token(self.session.add_text("<macro>", s));
                    let dollar_crate = if self.macros.defs[d].krate == self.krate || self.macros.defs[d].transparent {
                        vec![synth(6..11)]
                    } else {
                        self.macros.crate_path[self.macros.defs[d].krate].clone()
                    };
                    let ctx = self.session.next_proc_ctx();
                    let make_ident = |s: String| {
                        let t = self.session.add_text("<macro>", s);
                        self.session.add_proc_hygiene(t, ctx);
                        Token(t)
                    };
                    let mut cx = Transcribe { dollar_crate, make: &make, make_ident: &make_ident, parens: (synth(0..1), synth(1..2)) };
                    match rules.expand(&input, eof, &mut cx) {
                        Ok(t) => keep_dollar_crate(t),
                        Err(msg) => {
                            let at = ast.token(path).0;
                            self.result.errors.push(Error::new(at, ErrorKind::InMacro { name: name.to_string(), inner: Box::new(msg) }));
                            return None;
                        }
                    }
                }
                MacroKind::Builtin(b) => self.builtin(file, call, b, &input, place)?,
                MacroKind::Proc(lib, kind) => {
                    if *kind != crate::proc_macro::ProcMacroKind::FuncLike {
                        let at = ast.token(path).0;
                        self.result.errors.push(Error::new(at, ErrorKind::NotFunctionLike(name.to_string())));
                        return None;
                    }
                    let lib = lib.clone();
                    self.run_proc_macro(file, call, &lib, name, &input, None)?
                }
            },
            None if builtin::is_builtin(name) => self.builtin(file, call, name, &input, place)?,
            // A path written out that names no macro is an error of the
            // program; other names not found (and paths a macro wrote) may
            // be what Epitome does not yet provide.
            None if segs.len() > 1 && ast.is_original(call) => {
                let at = ast.token(path).0;
                let private = self.mods.last().is_some_and(|&m| self.resolver.resolve_macro_as(self.krate as u32, m, &segs, root, true).is_some());
                let kind = if private { ErrorKind::PrivateName } else { ErrorKind::MacroPathNotFound };
                self.result.errors.push(Error::new(at, kind));
                return None;
            }
            None => {
                // (A name an import failed to bind is that import's error, said.)
                let failed = segs.len() == 1
                    && self.mods.last().is_some_and(|&m| {
                        let r = self.resolver;
                        r.failed_imports.iter().any(|&i| {
                            let imp = &r.imports[i];
                            imp.krate == self.krate as u32 && r.modules[imp.module.0 as usize].normal == r.modules[m.0 as usize].normal && matches!(imp.kind, crate::resolve::ImportKind::Single(n) if n == name)
                        })
                    });
                if !failed {
                    self.result.unresolved.push(name);
                }
                return None;
            }
        };
        // What a macro of another crate writes is read in that crate's
        // edition: `std`'s `dyn ::core::fmt::Debug` in a 2015 crate, a 2015
        // crate's `async` (a name) in a 2018 one. (rustc keeps an edition
        // per token; the arguments' tokens are read in it too.)
        let edition = match def {
            Some(d) if self.macros.defs[d].krate != self.krate => self.editions[self.macros.defs[d].krate],
            _ => self.edition,
        };
        // `include!` where an expression or statement goes: the file's
        // first expression, the rest left (`incomplete_include`).
        let mut tokens = tokens;
        if builtin_name == Some("include")
            && !matches!(place, Place::Items)
            && let Some(eof) = tokens.last().map(|t| Token(&t.0[t.0.len()..]))
            && let Some(n) = crate::parse::expr_prefix_len(tokens.clone(), eof, edition)
        {
            tokens.truncate(n);
        }
        let nodes = self.splice(file, call, call_tok, &tokens, place, name, edition)?;
        self.result.expanded += 1;
        self.result.names.push(name);
        Some(nodes)
    }

    /// Runs a procedural macro and lexes what it gives. Errors are
    /// reported at `at`.
    fn run_proc_macro(
        &mut self,
        file: &ParsedFile<'s>,
        at: NodeId,
        lib: &std::path::Path,
        name: &str,
        body: &[Token<'s>],
        attr: Option<&[Token<'s>]>,
    ) -> Option<Vec<Token<'s>>> {
        let jit = self.session.options.proc_macro_jit.get(lib).cloned();
        let host = self.session.options.proc_macro_hosts.iter().any(|h| h == lib);
        let server = self.session.proc_macro_server.as_ref();
        if server.is_none() && !host && jit.is_none() {
            return None;
        }
        let site = file.ast.token(at).0;
        // A macro sees a doc comment as the attribute it stands for.
        let body = mbe::strip_invis(&self.desugar_docs(body));
        let attr = attr.map(|a| mbe::strip_invis(&self.desugar_docs(a)));
        // What a macro gives is text to lex, and, from a host, the span each
        // token has: a token the macro took from its input is that token
        // again, at its place in the user's source.
        let mut diagnostics = Vec::new();
        let result = if let Some(j) = &jit {
            j.expand_tokens(name, &body, attr.as_deref(), &self.session.sources).map(|w| {
                diagnostics = w.diagnostics;
                (w.text, Some(w.spans))
            })
        } else if host {
            crate::proc_macro::Host::expand(lib, name, &body, attr.as_deref(), self.dir).map(|w| {
                diagnostics = w.diagnostics;
                (w.text, Some(w.spans))
            })
        } else {
            server.unwrap().expand(lib, name, &body, attr.as_deref(), self.dir).map(|t| (t, None))
        };
        // What the macro emitted: an error is the compilation's; the rest is
        // shown as rustc shows it.
        for d in &diagnostics {
            let mut message = d.message.clone();
            for c in &d.children {
                message.push_str(&format!("\n  = {}: {}", ["error", "warning", "note", "help"][c.level.min(3) as usize], c.message));
            }
            if d.level == 0 {
                // At the first span it points at, if that is a token of the input.
                let place = d.spans.first().map_or(0, |&s| (s & ((1 << 30) - 1)) as usize);
                let at = place
                    .checked_sub(1)
                    .and_then(|i| attr.iter().flat_map(|a| a.iter()).chain(body.iter()).nth(i))
                    .map_or(site, |t| t.0);
                self.result.emitted.push(Error::new(at, ErrorKind::ProcMacroDiagnostic(message)));
            } else {
                eprintln!("{}: {message}", ["error", "warning", "note", "help"][d.level.min(3) as usize]);
            }
        }
        match result {
            Ok((text, spans)) => match lex_text(self.session, &format!("<{name}!>"), text) {
                Ok(mut t) => {
                    // `$crate`, as a macro wrote it as one identifier, is the `crate` after the `$` the lexer made of it.
                    let mut spans = spans;
                    if t.windows(2).any(|w| w[0].0 == "$" && w[1].0 == "crate") {
                        let keep: Vec<bool> = (0..t.len()).map(|i| !(t[i].0 == "$" && t.get(i + 1).is_some_and(|n| n.0 == "crate"))).collect();
                        if let Some(sp) = spans.as_mut()
                            && sp.len() == t.len()
                        {
                            let mut j = 0;
                            sp.retain(|_| {
                                j += 1;
                                keep[j - 1]
                            });
                        }
                        let mut j = 0;
                        t.retain(|_| {
                            j += 1;
                            keep[j - 1]
                        });
                    }
                    // What the macro wrote is in its crate's edition.
                    let pm_crate = self.macros.defs.iter().find(|d| matches!(&d.kind, MacroKind::Proc(l, _) if l == lib)).map(|d| d.krate);
                    if let (Some(k), Some(first)) = (pm_crate, t.first()) {
                        let text = self.session.sources.find(first.0).map(|s| &s.text[..]);
                        if let Some(text) = text {
                            self.session.add_proc_edition(text, self.editions[k]);
                        }
                    }
                    // Punctuation a macro wrote one character at a time may lex as one token (`>>=`,
                    // a lifetime): one span for each.
                    let spans = spans.map(|sp| {
                        if sp.len() == t.len() {
                            return sp;
                        }
                        let mut out = Vec::with_capacity(t.len());
                        let mut at = 0usize;
                        for tok in t.iter() {
                            let take = if tok.is_lifetime() {
                                2
                            } else if tok.is_punct() && !matches!(tok.0, "(" | "[" | "{" | ")" | "]" | "}") {
                                tok.0.chars().count()
                            } else {
                                1
                            };
                            match sp.get(at) {
                                Some(&x) => out.push(x),
                                None => return sp,
                            }
                            at += take;
                        }
                        if at == sp.len() { out } else { sp }
                    });
                    if let Some(spans) = spans
                        && spans.len() == t.len()
                    {
                        let input: Vec<Token<'s>> = attr.iter().flat_map(|a| a.iter()).chain(body.iter()).copied().collect();
                        // The tokens with hygienic spans share a syntax
                        // context of their own, for this expansion.
                        let ctx = self.session.next_proc_ctx();
                        for (tok, span) in t.iter_mut().zip(spans) {
                            if span >> 30 != 0 {
                                self.session.add_proc_hygiene(tok.0, ctx);
                                if span >> 30 == 2 {
                                    self.session.proc_def_site.lock().unwrap().insert(tok.0.as_ptr() as usize, (tok.0.len(), self.krate));
                                }
                            } else if let Some(from) = (span as usize).checked_sub(1).and_then(|i| input.get(i))
                                && from.0 == tok.0
                            {
                                *tok = *from;
                            }
                        }
                    }
                    Some(t)
                }
                Err(e) => {
                    self.result.errors.push(Error::new(site, ErrorKind::ProcMacroOutput { name: name.to_string(), inner: Box::new(e.kind) }));
                    None
                }
            },
            Err(e) => {
                self.result.errors.push(Error::new(site, ErrorKind::ProcMacro { name: name.to_string(), inner: Box::new(e) }));
                None
            }
        }
    }

    /// The tokens of an item as a macro sees it: printed (so `cfg`
    /// stripping shows), without the attributes in `skip`.
    fn item_tokens(&self, file: &mut ParsedFile<'s>, item: NodeId, skip: &[NodeId]) -> Option<Vec<Token<'s>>> {
        let kids = file.ast.children(item).to_vec();
        let kept: Vec<NodeId> = kids.iter().copied().filter(|k| !skip.contains(k)).collect();
        file.ast.set_children(item, &kept);
        let text = crate::pretty::pretty_node(&file.ast, item);
        file.ast.set_children(item, &kids);
        let printed = lex_text(self.session, "<item>", text).ok()?;
        // Where the tokens printed are the item's own, as written, those are what the macro is given:
        // an error in what it gives back is then where it was written.
        if file.ast.is_original(item) {
            let (first, end) = (file.ast.node(item).first as usize, file.ast.node(item).end as usize);
            let skipped: Vec<(usize, usize)> = skip.iter().map(|&a| (file.ast.node(a).first as usize, file.ast.node(a).end as usize)).collect();
            let own: Vec<Token<'s>> = (first..end).filter(|i| !skipped.iter().any(|&(a, b)| a <= *i && *i < b)).map(|i| file.ast.tokens[i]).collect();
            if own.len() == printed.len() && own.iter().zip(&printed).all(|(a, b)| a.0 == b.0) {
                return Some(own);
            }
        }
        Some(printed)
    }

    /// Expands attribute macros and derives on `item`, a child of a node
    /// of kind `parent`. Returns the nodes that take its place: an
    /// attribute macro's output, or the item followed by what its derives
    /// give. `None` if it has neither.
    fn expand_item_attrs(&mut self, file: &mut ParsedFile<'s>, item: NodeId, parent: Kind) -> Option<Vec<NodeId>> {
        if !is_item(file.ast.kind(item))
            || !matches!(parent, Kind::Crate | Kind::Mod | Kind::Block | Kind::Impl | Kind::Trait)
        {
            return None;
        }
        let place = if parent == Kind::Block { Place::Stmts(false) } else { Place::Items };
        // The last segment of attribute `a`'s path, and all of them.
        fn segments<'a, 's>(ast: &'a Ast<'s>, a: NodeId) -> impl Iterator<Item = &'s str> + 'a {
            ast.child(a, Kind::Path)
                .into_iter()
                .flat_map(|p| ast.children(p))
                .filter(|&&s| ast.kind(s) == Kind::Segment)
                .map(|&s| ast.token(s).ident_name())
        }
        // Most items have no attribute that is a macro, so nothing is
        // listed until one is found.
        let attributes = |ast: &Ast<'s>| {
            ast.children(item).iter().copied().filter(|&a| ast.kind(a) == Kind::Attribute).collect::<Vec<NodeId>>()
        };
        // An attribute macro: the item becomes its output.
        for i in 0..file.ast.children(item).len() {
            let a = file.ast.children(item)[i];
            if file.ast.kind(a) != Kind::Attribute {
                continue;
            }
            let Some(name) = segments(&file.ast, a).last() else { continue };
            if matches!(name, "cfg" | "cfg_attr" | "derive" | "derive_const") {
                continue;
            }
            let built_in = crate::expand::builtin::is_builtin(name);
            let mut segs = std::mem::take(&mut self.segs);
            segs.clear();
            segs.extend(segments(&file.ast, a));
            let found = self.resolve(&segs, None, &[u32::MAX], &[]);
            self.segs = segs;
            // (A built-in attribute is shadowed only by a procedural macro of the name, `#[macro_use]`d.)
            let found = if built_in && !found.is_some_and(|d| matches!(self.macros.defs[d].kind, MacroKind::Proc(..))) && segs_len_one(&file.ast, a) {
                self.macros.by_name[self.krate].get(name).and_then(|v| v.iter().rev().copied().find(|&d| matches!(self.macros.defs[d].kind, MacroKind::Proc(..))))
            } else {
                found
            };
            let Some(d) = found else { continue };
            // A `macro_rules!` attribute of another crate needs `macro_attr` here.
            if matches!(self.macros.defs[d].kind, MacroKind::Rules(_))
                && self.macros.defs[d].krate != self.krate
                && self.features[self.macros.defs[d].krate].is_some()
                && file.ast.is_original(a)
                && self.features[self.krate].as_ref().is_some_and(|f| !f.iter().any(|w| *w == "macro_attr"))
            {
                self.result.emitted.push(Error::new(file.ast.token(a).0, ErrorKind::Unstable));
            }
            // `#[requires(c)]` and `#[ensures(c)]` of `core::contracts`: the contract is type
            // checked, as dead code at the start of the body (it is not run).
            if let MacroKind::Builtin(b) = &self.macros.defs[d].kind
                && matches!(*b, "contracts_requires" | "contracts_ensures")
                && file.ast.kind(item) == Kind::Fn
            {
                let ensures = *b == "contracts_ensures";
                // (Tokens that touch stay so: `->` is two.)
                let join = |ws: &[&str]| {
                    let mut out = String::new();
                    for (i, w) in ws.iter().enumerate() {
                        if i > 0 && ws[i - 1].as_ptr().wrapping_add(ws[i - 1].len()) != w.as_ptr() {
                            out.push(' ');
                        }
                        out.push_str(w);
                    }
                    out
                };
                let args: Vec<&'s str> = file.ast.child(a, Kind::TokenTree).map_or(Vec::new(), |tt| inner(&file.ast, tt).iter().map(|t| t.0).collect());
                let Some(toks) = self.item_tokens(file, item, &[a]) else { continue };
                let words: Vec<&str> = toks.iter().map(|t| t.0).filter(|w| !(w.starts_with("///") || w.starts_with("//!") || w.starts_with("/**") || w.starts_with("/*!"))).collect();
                // The body: the last block.
                let Some(close) = words.len().checked_sub(1).filter(|&c| words[c] == "}") else { continue };
                let mut depth = 0i32;
                let mut open = None;
                for j in (0..=close).rev() {
                    depth += i32::from(words[j] == "}") - i32::from(words[j] == "{");
                    if depth == 0 {
                        open = Some(j);
                        break;
                    }
                }
                let Some(open) = open else { continue };
                // The result type, if written, for `ensures`.
                let mut ret = String::from("_");
                if let Some(arrow) = words[..open].iter().position(|w| *w == "->") {
                    let end = words[arrow..open].iter().position(|w| *w == "where").map_or(open, |e| arrow + e);
                    let text = join(&words[arrow + 1..end]);
                    if !text.contains("impl") {
                        ret = text;
                    }
                }
                let cond = join(&args);
                // (A contract that declares variables (`requires(let y = 1; true)`) shares them with the others: none is checked.)
                let generic = words.iter().position(|w| *w == "fn").and_then(|i| words.get(i + 2)) == Some(&"<");
                let declares = cond.contains(';') || cond.starts_with("let ") || words[..open].contains(&"let") || words.contains(&"_contract_declared");
                let check = if declares || generic {
                    if cond.starts_with("let ") { "let _contract_declared = ();".to_string() } else { String::new() }
                } else if ensures {
                    format!("if false {{ fn __ensures<R, C: ::std::ops::Fn(&R) -> bool + ::std::marker::Copy + 'static>(c: C) -> C {{ c }} let _ = __ensures::<{ret}, _>({{ {cond} }}); }}")
                } else {
                    format!("if false {{ let _: bool = {{ {cond} }}; }}")
                };
                let mut text = join(&words[..=open]);
                text.push(' ');
                text.push_str(&check);
                text.push(' ');
                text.push_str(&join(&words[open + 1..]));
                let Ok(tokens) = lex_builtin_text(self.session, "<contract>", text) else { continue };
                let call_tok = file.ast.node(item).first as usize;
                let nodes = self.splice(file, item, call_tok, &tokens, place, "contracts", self.edition)?;
                self.result.expanded += 1;
                return Some(nodes);
            }
            let MacroKind::Proc(lib, crate::proc_macro::ProcMacroKind::Attr) = &self.macros.defs[d].kind else {
                continue;
            };
            let lib = lib.clone();
            let args: Vec<Token<'s>> =
                file.ast.child(a, Kind::TokenTree).map_or(Vec::new(), |tt| inner(&file.ast, tt).to_vec());
            // A `#[test]` before it has been expanded: the macro does
            // not see it.
            let attrs = attributes(&file.ast);
            let mut skip: Vec<NodeId> = attrs.iter().copied().take_while(|&x| x != a).filter(|&x| segments(&file.ast, x).eq(["test"])).collect();
            skip.push(a);
            let body = self.item_tokens(file, item, &skip)?;
            let tokens = self.run_proc_macro(file, a, &lib, name, &body, Some(&args))?;
            let call_tok = file.ast.node(item).first as usize;
            let nodes = self.splice(file, item, call_tok, &tokens, place, name, self.edition)?;
            self.result.expanded += 1;
            self.result.names.push(name);
            return Some(nodes);
        }
        // Derives: the item, then what each gives.
        if file.derived.contains(&item) {
            return None;
        }
        let derives_something = file.ast.children(item).iter().any(|&a| {
            file.ast.kind(a) == Kind::Attribute
                && matches!(segments(&file.ast, a).last(), Some("global_allocator" | "derive" | "derive_const"))
        });
        if !derives_something {
            return None;
        }
        let attrs = attributes(&file.ast);
        // Each derive: a proc macro's library, or none for a built-in.
        let mut derives: Vec<(Option<std::path::PathBuf>, &'s str, NodeId)> = Vec::new();
        for &a in &attrs {
            // `#[global_allocator]` adds the allocator shim after its static.
            if segments(&file.ast, a).last() == Some("global_allocator") {
                derives.push((None, "global_allocator", a));
                continue;
            }
            // (Also by path, as `libc` writes it: `::core::prelude::v1::derive`.)
            let path: Vec<&str> = segments(&file.ast, a).collect();
            if !matches!(path[..], ["derive" | "derive_const"] | ["core" | "std", "prelude", _, "derive" | "derive_const"]) {
                continue;
            }
            let Some(tt) = file.ast.child(a, Kind::TokenTree) else { continue };
            for path in inner(&file.ast, tt).split(|t| t.0 == ",") {
                let segs: Vec<&'s str> = path.iter().filter(|t| t.is_ident()).map(|t| t.ident_name()).collect();
                let Some(&last) = segs.last() else { continue };
                match self.resolve(&segs, None, &[u32::MAX], &[]).map(|d| &self.macros.defs[d].kind) {
                    Some(MacroKind::Proc(lib, crate::proc_macro::ProcMacroKind::Derive)) => {
                        derives.push((Some(lib.clone()), last, a));
                    }
                    Some(MacroKind::Builtin(b)) if derive::BUILTIN_DERIVES.contains(b) => derives.push((None, b, a)),
                    // Without `core` in the session, the built-ins by name.
                    None if derive::BUILTIN_DERIVES.contains(&last) => derives.push((None, last, a)),
                    _ => {}
                }
            }
        }
        if derives.is_empty() {
            return None;
        }
        file.derived.insert(item);
        let derive_attrs: Vec<NodeId> = derives.iter().map(|d| d.2).collect();
        let body = if derives.iter().any(|d| d.0.is_some()) {
            self.item_tokens(file, item, &derive_attrs)?
        } else {
            Vec::new()
        };
        let mut out = vec![item];
        for (lib, name, a) in derives {
            let tokens = match lib {
                Some(lib) => self.run_proc_macro(file, a, &lib, name, &body, None),
                None => match if name == "global_allocator" { allocator::shim(&file.ast, item) } else { derive::derive(&file.ast, item, name, segments(&file.ast, a).last() == Some("derive_const")) } {
                    Ok(mut text) => {
                        // In 2015 `dyn ::core` is a path starting at `dyn`:
                        // a bare trait object says the same.
                        if self.edition == Edition::E2015 {
                            text = text.replace("dyn ::core::fmt::Debug", "::core::fmt::Debug");
                        }
                        match lex_builtin_text(self.session, &format!("<derive({name})>"), text) {
                        Ok(t) => Some(t),
                        Err(e) => {
                            self.result.errors.push(e);
                            None
                        }
                    }
                    }
                    Err(msg) => {
                        let at = file.ast.token(a).0;
                        self.result.errors.push(Error::new(at, msg));
                        None
                    }
                },
            };
            let Some(tokens) = tokens else { continue };
            let mut call_tok = file.ast.node(item).first as usize;
            // (A move a derive makes of a packed struct's field is at the struct.)
            if derive::is_packed(&file.ast, item)
                && let Some(n) = file.ast.child(item, Kind::Name)
            {
                call_tok = file.ast.node(n).first as usize;
            }
            if let Some(nodes) = self.splice(file, item, call_tok, &tokens, place, name, self.edition) {
                self.result.expanded += 1;
                self.result.names.push(name);
                out.extend(nodes);
            }
        }
        Some(out)
    }

    /// Macro input with each doc comment as the attribute it stands for,
    /// `#[doc = "text"]` (or `# ! [doc = ...]`), as macros see it.
    fn desugar_docs(&self, input: &[Token<'s>]) -> Vec<Token<'s>> {
        if !input.iter().any(|t| t.is_doc_comment()) {
            return input.to_vec();
        }
        let mut out = Vec::with_capacity(input.len());
        for &t in input {
            if !t.is_doc_comment() {
                out.push(t);
                continue;
            }
            let (inner, body) = doc_text(t.0);
            // An ordinary string, as rustc makes it; an inner comment's `#`
            // and `!` are apart.
            let bang = if inner { " !" } else { "" };
            let text = format!("#{bang}[doc = {:?}]", body);
            match lex_text(self.session, "<doc comment>", text) {
                Ok(ts) => out.extend(ts),
                Err(_) => out.push(t),
            }
        }
        out
    }

    /// Adds to `asm!` call `call` (once) its templates, each worked out to
    /// a string literal, then each operand's expressions, parsed: the
    /// call's children become its path, its tokens, the templates and the
    /// expressions, which `expand::asm::parse` of its tokens says the
    /// meaning of. A template may be a macro's call (`concat!`, or a
    /// `macro_rules!` that gives one), expanded now, as rustc does.
    fn asm_children(&mut self, file: &mut ParsedFile<'s>, call: NodeId, call_tok: usize, input: &[Token<'s>], pos: &[u32], module: &[ScopeStep]) {
        let kids: Vec<NodeId> = file.ast.children(call).to_vec();
        if kids.iter().filter(|&&c| !matches!(file.ast.kind(c), Kind::Attribute | Kind::DocComment)).count() > 2 {
            return;
        }
        let Some(asm) = asm::parse(input) else { return };
        let mut templates = Vec::new();
        for t in &asm.templates {
            match self.eager_string(file, call, t, pos, module, 0) {
                Some(s) => templates.push(s),
                None => {
                    let at = file.ast.token(call).0;
                    self.result.errors.push(Error::new(at, ErrorKind::AsmTemplate));
                    return;
                }
            }
        }
        let mut out = kids;
        for s in templates {
            let Ok(tokens) = lex_text(self.session, "<asm!>", format!("\"{s}\"")) else { return };
            let Some(n) = self.graft_expr(file, call, call_tok, &tokens) else { return };
            out.push(n);
        }
        for (i, j) in asm.exprs() {
            let tokens = asm.operands[i].exprs[j].unwrap().to_vec();
            let Some(n) = self.graft_expr(file, call, call_tok, &tokens) else { return };
            out.push(n);
        }
        file.ast.set_children(call, &out);
    }

    /// Parses `tokens` as an expression and adds its nodes to the file.
    fn graft_expr(&mut self, file: &mut ParsedFile<'s>, call: NodeId, call_tok: usize, tokens: &[Token<'s>]) -> Option<NodeId> {
        let eof = tokens.last().map_or(Token(""), |t| Token(&t.0[t.0.len()..]));
        match parse_fragment(tokens.to_vec(), eof, self.edition, Fragment::Expr) {
            Ok(frag) => {
                let offset = file.ast.append_tokens(tokens, call_tok);
                Some(file.ast.graft(&frag, offset))
            }
            Err(e) => {
                let at = file.ast.token(call).0;
                self.result.errors.push(Error::new(at, ErrorKind::InAsm(Box::new(e.kind))));
                None
            }
        }
    }

    /// The text of a string literal `tokens` is, or gives once expanded
    /// (a call of `concat!`, or of a `macro_rules!` macro that gives one),
    /// with its escapes as written.
    fn eager_string(&mut self, file: &ParsedFile<'s>, call: NodeId, tokens: &[Token<'s>], pos: &[u32], module: &[ScopeStep], depth: u32) -> Option<String> {
        if depth > 16 {
            return None;
        }
        if let [t] = tokens
            && t.is_string()
            && !t.0.starts_with('b')
            && !t.0.starts_with('c')
        {
            let v = crate::cfg::string_value(t.0);
            return Some(if t.0.starts_with('r') {
                let q = builtin::quote_text(v);
                q[1..q.len() - 1].to_string()
            } else {
                v.to_string()
            });
        }
        // A number or `true` (`concat!(1, m!())` with `m!()` giving `2`):
        // its text.
        if let [t] = tokens
            && (t.is_number() && !t.0.contains(['e', 'E', '_']) || matches!(t.0, "true" | "false"))
        {
            return Some(t.0.to_string());
        }
        // `path!(..)`.
        let bang = tokens.iter().position(|t| t.0 == "!")?;
        let (open, close) = (tokens.get(bang + 1)?.0, tokens.last()?.0);
        if !matches!((open, close), ("(", ")") | ("[", "]") | ("{", "}")) {
            return None;
        }
        let segs: Vec<&'s str> = tokens[..bang].iter().filter(|t| t.is_ident()).map(|t| t.ident_name()).collect();
        let name = *segs.last()?;
        let root = tokens.first().copied().filter(|t| t.0 == "::" || t.0 == ":");
        let inner = &tokens[bang + 2..tokens.len() - 1];
        let eof = Token(&tokens.last()?.0[..0]);
        let out = match self.resolve(&segs, root, pos, module) {
            Some(d) => match &self.macros.defs[d].kind {
                MacroKind::Rules(rules) => {
                    let make = |s: String| Token(self.session.add_text("<macro>", s));
                    let dollar_crate = if self.macros.defs[d].krate == self.krate || self.macros.defs[d].transparent {
                        vec![synth(6..11)]
                    } else {
                        self.macros.crate_path[self.macros.defs[d].krate].clone()
                    };
                    let ctx = self.session.next_proc_ctx();
                    let make_ident = |s: String| {
                        let t = self.session.add_text("<macro>", s);
                        self.session.add_proc_hygiene(t, ctx);
                        Token(t)
                    };
                    let mut cx = Transcribe { dollar_crate, make: &make, make_ident: &make_ident, parens: (synth(0..1), synth(1..2)) };
                    rules.expand(inner, eof, &mut cx).ok()?
                }
                MacroKind::Builtin(b) => {
                    let b: &str = b;
                    let inner = if b == "concat" {
                        self.eager_args(file, call, inner.to_vec(), pos, module, true, depth + 1)
                    } else {
                        inner.to_vec()
                    };
                    let cx = builtin::Context { session: self.session, file, call, crate_name: self.crate_name, krate: self.krate, edition: self.edition, items: false };
                    builtin::expand(&cx, b, &inner).ok()??
                }
                MacroKind::Proc(..) => return None,
            },
            None if builtin::is_builtin(name) => {
                let inner = if name == "concat" {
                    self.eager_args(file, call, inner.to_vec(), pos, module, true, depth + 1)
                } else {
                    inner.to_vec()
                };
                let cx = builtin::Context { session: self.session, file, call, crate_name: self.crate_name, krate: self.krate, edition: self.edition, items: false };
                builtin::expand(&cx, name, &inner).ok()??
            }
            None => return None,
        };
        self.eager_string(file, call, &out, pos, module, depth + 1)
    }

    /// `env!(m!())`: the first argument (each, with `all`: `concat!(a,
    /// m!())`), if a macro's call that gives a string literal, replaced
    /// by the literal, as rustc expands it eagerly.
    #[allow(clippy::too_many_arguments)]
    fn eager_args(
        &mut self,
        file: &ParsedFile<'s>,
        call: NodeId,
        input: Vec<Token<'s>>,
        pos: &[u32],
        module: &[ScopeStep],
        all: bool,
        depth: u32,
    ) -> Vec<Token<'s>> {
        let mut out = Vec::with_capacity(input.len());
        let mut start = 0;
        let mut nest = 0;
        for i in 0..=input.len() {
            if let Some(t) = input.get(i) {
                match t.0 {
                    "(" | "[" | "{" => nest += 1,
                    ")" | "]" | "}" => nest -= 1,
                    _ => {}
                }
                if nest != 0 || t.0 != "," {
                    continue;
                }
            }
            let arg = &input[start..i];
            let first = start == 0;
            let lit = if (all || first) && arg.iter().any(|t| t.0 == "!") {
                self.eager_string(file, call, arg, pos, module, depth)
                    .and_then(|s| lex_text(self.session, "<eager>", format!("\"{s}\"")).ok())
            } else {
                None
            };
            out.extend(lit.unwrap_or_else(|| arg.to_vec()));
            if let Some(&comma) = input.get(i) {
                out.push(comma);
            }
            start = i + 1;
        }
        out
    }

    /// Runs a built-in; `None` leaves the call as it is.
    fn builtin(
        &mut self,
        file: &ParsedFile<'s>,
        call: NodeId,
        name: &str,
        input: &[Token<'s>],
        place: Place,
    ) -> Option<Vec<Token<'s>>> {
                let cx = builtin::Context { session: self.session, file, call, crate_name: self.crate_name, krate: self.krate, edition: self.edition, items: matches!(place, Place::Items) };
        match builtin::expand(&cx, name, input) {
            Ok(Some(t)) => {
                if name == "view_type" {
                    self.check_view(file, call, input);
                }
                Some(t)
            }
            Ok(None) => {
                self.result.builtins_left += 1;
                None
            }
            Err(e) => {
                self.result.errors.push(e);
                None
            }
        }
    }

    /// `view_type!(S.{ a, b })`: each field it names is one of the struct `S` of this file (E0609).
    fn check_view(&mut self, file: &ParsedFile<'s>, call: NodeId, input: &[Token<'s>]) {
        let Some(at) = builtin::view_split(input) else { return };
        let Some(base) = input[..at].last().map(|t| t.ident_name()) else { return };
        let ast = &file.ast;
        let mut stack = vec![ast.root];
        let mut fields: Option<Vec<&str>> = None;
        while let Some(n) = stack.pop() {
            if ast.kind(n) == Kind::Struct && ast.child(n, Kind::Name).is_some_and(|x| ast.token(x).ident_name() == base) {
                let names: Vec<&str> = ast
                    .child(n, Kind::NamedFields)
                    .map(|l| ast.children(l).iter().filter_map(|&f| ast.child(f, Kind::Name).map(|x| ast.token(x).ident_name())).collect())
                    .unwrap_or_default();
                fields = Some(names);
                break;
            }
            if n == ast.root || ast.kind(n) == Kind::Mod {
                stack.extend(ast.children(n).iter().copied());
            }
        }
        let Some(fields) = fields else { return };
        let inner = &input[at + 2..];
        let mut depth = 0;
        for (i, t) in inner.iter().enumerate() {
            match t.0 {
                "{" | "(" | "[" => depth += 1,
                "}" | ")" | "]" => depth -= 1,
                _ => {}
            }
            let starts = i == 0 || inner[i - 1].0 == ",";
            if depth == 0 && starts && t.is_ident() && !fields.contains(&t.ident_name()) {
                let at = ast.token(call).0;
                self.result.emitted.push(Error::new(at, ErrorKind::FieldNotFound));
            }
        }
    }

    /// Parses `tokens` as what `place` needs (in `edition`), adds them and
    /// their nodes to the file, and returns the nodes that replace the call.
    #[allow(clippy::too_many_arguments)]
    fn splice(
        &mut self,
        file: &mut ParsedFile<'s>,
        call: NodeId,
        call_tok: usize,
        tokens: &[Token<'s>],
        place: Place,
        name: &str,
        edition: Edition,
    ) -> Option<Vec<NodeId>> {
        let fragment = match place {
            Place::Items => Fragment::Items,
            Place::Stmts(_) => Fragment::Stmts,
            Place::Expr => Fragment::Expr,
            Place::Type => Fragment::Type,
            Place::GenericArg => Fragment::GenericArg,
            Place::Pattern => Fragment::Pattern,
        };
        let eof = tokens.last().map_or(Token(""), |t| Token(&t.0[t.0.len()..]));
        let frag = match parse_fragment(tokens.to_vec(), eof, edition, fragment) {
            Ok(f) => f,
            Err(e) => {
                let at = file.ast.token(call).0;
                self.result.errors.push(Error::new(at, ErrorKind::Expanding { name: name.to_string(), inner: Box::new(e.kind) }));
                return None;
            }
        };
        let offset = file.ast.append_tokens(tokens, call_tok);
        let root = file.ast.graft(&frag, offset);
        let nodes = self.place_nodes(file, root, place);
        // What a macro gives is configured like any other code.
        Some(match self.session.cfg_of(self.krate) {
            Some(cfg) => {
                let eof = Token(&file.source.text[file.source.text.len()..]);
                let (kept, errors) = crate::cfg::strip_new(&mut file.ast, &nodes, &cfg, self.edition, eof);
                self.result.errors.extend(errors);
                kept
            }
            None => nodes,
        })
    }

    /// The nodes that replace a call, from the root of its parsed
    /// expansion.
    fn place_nodes(&mut self, file: &mut ParsedFile<'s>, root: NodeId, place: Place) -> Vec<NodeId> {
        let ast = &mut file.ast;
        match place {
            Place::Items => ast.children(root).to_vec(),
            Place::Stmts(semi) => {
                let mut stmts = ast.children(root).to_vec();
                // `m!();` giving nothing is still a statement: a block-like
                // one before it is not the block's value.
                if semi && stmts.is_empty() {
                    let n = *ast.node(root);
                    stmts.push(ast.push(Kind::EmptyStmt, n.first as usize, n.first as usize, &[]));
                }
                if semi && let Some(&last) = stmts.last() {
                    let k = ast.kind(last);
                    let is_stmt = matches!(
                        k,
                        Kind::LetStmt | Kind::ExprStmt | Kind::EmptyStmt | Kind::MacroCall | Kind::MacroRules
                    ) || is_item(k);
                    if !is_stmt {
                        let n = *ast.node(last);
                        let wrapped = ast.push(Kind::ExprStmt, n.first as usize, n.end as usize, &[last]);
                        *stmts.last_mut().unwrap() = wrapped;
                    }
                }
                stmts
            }
            Place::Expr => {
                let k = ast.kind(root);
                if mbe::is_operand(k) {
                    vec![root]
                } else {
                    // Keep the expansion one expression wherever it is.
                    let n = *ast.node(root);
                    vec![ast.push(Kind::Paren, n.first as usize, n.end as usize, &[root])]
                }
            }
            Place::Type | Place::GenericArg | Place::Pattern => vec![root],
        }
    }

    /// Finds the macro a call names; `root` is its path's leading `::`.
    /// `Resolver::resolve_macro` from `here`, remembered for a name alone.
    fn resolve_in(&self, here: crate::resolve::ModId, segs: &[&'s str], root: Option<Token<'s>>) -> Option<crate::resolve::DefId> {
        let krate = self.krate as u32;
        let ([name], None) = (segs, root) else { return self.resolver.resolve_macro(krate, here, segs, root) };
        let key = (self.krate, here, *name);
        if let Some(&d) = self.lookups.read().unwrap().get(&key) {
            return d;
        }
        let d = self.resolver.resolve_macro(krate, here, segs, root);
        self.lookups.write().unwrap().insert(key, d);
        d
    }

    fn resolve(&self, segs: &[&'s str], root: Option<Token<'s>>, pos: &[u32], module: &[ScopeStep]) -> Option<usize> {
        let rooted = root.is_some();
        let m = self.macros;
        let name = *segs.last()?;
        let def_site_name = segs.len() == 1 && self.session.proc_def_site.lock().unwrap().contains_key(&(name.as_ptr() as usize));
        if segs.len() == 1 && !rooted && !def_site_name {
            // Text order: the last definition before the call in this
            // module or an enclosing one.
            if let Some(v) = m.by_name[self.krate].get(name) {
                let found = v.iter().rev().copied().find(|&d| {
                    let def = &m.defs[d];
                    !def.item
                        && def.pos.as_slice() < pos
                        && def.scope.len() <= module.len()
                        && def.scope.iter().zip(module).all(|(n, step)| *n == step.name)
                });
                if found.is_some() {
                    return found;
                }
            }
            for &k in &m.prelude[self.krate] {
                if let Some(&d) = m.exported[k].get(name) {
                    return Some(d);
                }
            }
        }
        // By path and imports, as name resolution sees the module tree; a
        // call written in a macro 2.0's body, where that macro is.
        let call_site = *self.mods.last()?;
        let def_site = self.resolver.def_site_module(segs[0]);
        // (A name a proc macro wrote with `Span::def_site()` is not seen
        // from the call's block: it resolves from the crate root.)
        let call_site = if def_site_name { self.resolver.roots[self.krate] } else { call_site };
        let mut first = None;
        let ctx = if segs.len() == 1 { self.resolver.ctx_of(segs[0]) } else { 0 };
        for here in def_site.into_iter().chain([call_site]) {
            if let Some(d) = self.resolve_in(here, segs, root) {
                let def = &self.resolver.defs[d.0 as usize];
                if let Some(&i) = m.by_node.get(&(def.krate as usize, def.file, def.node)) {
                    // A name a macro 2.0's body writes finds first what an expansion
                    // of that body defined by it, where it is called.
                    if ctx == 0 || self.resolver.ctx_of(m.defs[i].name) == ctx {
                        return Some(i);
                    }
                    first.get_or_insert(i);
                }
            }
        }
        if let Some(i) = first {
            if !self.strict && !self.mods.is_empty() && def_site.is_some() {
                self.deferred.store(true, std::sync::atomic::Ordering::Relaxed);
                return None;
            }
            return Some(i);
        }
        // Proc macros of crates outside the session (`hello::echo!`, or
        // `echo!` after `use hello::echo`) are found by name.
        let proc_in = |k: usize| -> Option<usize> {
            m.by_name[k].get(name)?.iter().rev().copied().find(|&d| matches!(m.defs[d].kind, MacroKind::Proc(..)))
        };
        // Anything else is left for the next round, whose module tree has
        // the imports this round's expansions made.
        let found = proc_in(self.krate).or_else(|| {
            // Those of a crate this one depends on, that crate's own
            // (`pub use macros_lib::hello;`) or re-exported.
            m.proc_crates.iter().copied().filter(|&k| k != self.krate).find(|&k| {
                self.resolver.extern_prelude(self.krate as u32, &self.resolver.crate_names[k]).is_some()
                    && (segs.len() == 1 || segs[0] == self.resolver.crate_names[k] || segs[0] == "$crate")
            }).and_then(proc_in)
        });
        if found.is_some() {
            self.found_by_name.borrow_mut().push(name);
        }
        found
    }
}

/// Whether a doc comment is inner (`//!`, `/*!`), and its text: what
/// follows `///` or `//!`, or what is between `/**` and `*/`.
fn doc_text(c: &str) -> (bool, &str) {
    let inner = c.starts_with("//!") || c.starts_with("/*!");
    let body = if c.starts_with("//") { &c[3..] } else { &c[3..c.len() - 2] };
    (inner, body)
}

fn is_item(k: Kind) -> bool {
    use Kind::*;
    matches!(
        k,
        Fn | Struct
            | Union
            | Enum
            | Trait
            | TraitAlias
            | Impl
            | Mod
            | Use
            | Const
            | Static
            | TypeAlias
            | ExternCrate
            | ExternBlock
            | MacroDef
    )
}

/// Lexes text made during expansion, keeping it in the session.
pub(crate) fn lex_text<'s>(session: &'s Session, name: &str, text: String) -> Result<Vec<Token<'s>>, Error<'s>> {
    let text = session.add_text(name, text);
    lex(text)
}

/// `lex_text` for a file `include!`d.
pub(crate) fn lex_included_text<'s>(session: &'s Session, name: &str, text: String) -> Result<Vec<Token<'s>>, Error<'s>> {
    let text = session.add_text(name, text);
    crate::lexer::lex_included(text)
}

/// `lex_text` for code a built-in macro or derive wrote
/// (`Session::builtin_texts`).
pub(crate) fn lex_builtin_text<'s>(
    session: &'s Session,
    name: &str,
    text: String,
) -> Result<Vec<Token<'s>>, Error<'s>> {
    lex(session.add_builtin_text(name, text))
}

/// Whether attribute `a`'s path is one name.
fn segs_len_one(ast: &Ast<'_>, a: NodeId) -> bool {
    ast.child(a, Kind::Path).is_some_and(|p| ast.children(p).iter().filter(|&&s| ast.kind(s) == Kind::Segment).count() == 1)
}
