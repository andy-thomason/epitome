//! The compiler as a library: a `Session` holds what all crates of a run
//! share (the source map, the options), and loads crates in parallel.
//!
//! ```no_run
//! use epitome_rustc::session::{CrateRoot, Options, Session};
//! let session = Session::new(Options::default());
//! let mut crates = session.parse_crates(vec![CrateRoot::new("hello", "src/main.rs")]);
//! let stats = session.expand(&mut crates);
//! for f in &crates[0].files {
//!     println!("{} ({} nodes)", f.source.name, f.ast.nodes.len());
//! }
//! ```
//!
//! Parsing a file finds its modules (`mod foo;`), and each module's file is
//! a new job on the pool, so the files of all crates are read and parsed
//! at once, as they are found. The result does not depend on the order the
//! jobs ran in: each file is placed by its position in the text of the
//! crate (`ParsedFile::pos`).

use crate::error::ErrorKind;
use crate::ast::{Ast, Kind, NodeId};
use crate::cfg::{CfgSet, strip};
use crate::hash::FastSet;
use crate::lexer::{Edition, Token};
use crate::parse::parse_str;
use crate::pool;
use crate::source::{Error, Source, SourceMap};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

/// Options for a whole run.
#[derive(Clone, Debug, Default)]
pub struct Options {
    /// Worker threads; 0 means one per core.
    pub threads: usize,
    /// The configuration to strip each file with as it is parsed. Without
    /// one, nothing is stripped and every `mod` whose file exists is
    /// loaded (for parsing everything, whatever the target).
    pub cfg: Option<CfgSet>,
    /// The proc-macro server (`libexec/rust-analyzer-proc-macro-srv` of the
    /// toolchain that built the proc-macro libraries).
    pub proc_macro_server: Option<PathBuf>,
    /// Proc-macro libraries that are hosts built by Epitome itself
    /// (`proc_macro::Host`), which need no server.
    pub proc_macro_hosts: Vec<PathBuf>,
    /// Proc-macro crates compiled and loaded into this process
    /// (`jit::JitHost`), by the path of their source.
    pub proc_macro_jit: JitHosts,
    /// Environment variables `env!` and `option_env!` see before the
    /// process's own (`STD_ENV_ARCH`, which `std` reads).
    pub env: Vec<(String, String)>,
}

/// Macro crates loaded into the compiler, by the path of their source.
#[derive(Clone, Default)]
pub struct JitHosts(pub Vec<(PathBuf, Arc<crate::jit::JitHost>)>);

impl JitHosts {
    pub fn get(&self, lib: &Path) -> Option<&Arc<crate::jit::JitHost>> {
        self.0.iter().find(|(p, _)| p == lib).map(|(_, h)| h)
    }
}

impl std::fmt::Debug for JitHosts {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_list().entries(self.0.iter().map(|(p, _)| p)).finish()
    }
}

/// A crate to load: its name, root file and edition.
#[derive(Clone, Debug)]
pub struct CrateRoot {
    pub name: String,
    pub root: PathBuf,
    pub edition: Edition,
    /// Whether to load the files of `mod foo;` declarations. Off, only the
    /// root file is parsed (for parsing loose files).
    pub follow_modules: bool,
    /// Proc-macro libraries the crate uses, by the name it knows them by
    /// (as `--extern name=lib.so`).
    pub proc_macros: Vec<(String, PathBuf)>,
    /// The configuration for this crate, in place of the session's (as
    /// for a crate compiled with its own `--cfg`).
    pub cfg: Option<CfgSet>,
    /// The other crates this one may use, by name; all the session's if
    /// `None`. Lookups that search every trait (a method whose trait is
    /// not in scope) search only these crates' and its own.
    pub deps: Option<Vec<String>>,
}

impl CrateRoot {
    pub fn new(name: impl Into<String>, root: impl Into<PathBuf>) -> Self {
        CrateRoot {
            name: name.into(),
            root: root.into(),
            edition: Edition::default(),
            follow_modules: true,
            proc_macros: Vec::new(),
            cfg: None,
            deps: None,
        }
    }

    pub fn proc_macro(mut self, name: impl Into<String>, lib: impl Into<PathBuf>) -> Self {
        self.proc_macros.push((name.into(), lib.into()));
        self
    }

    pub fn edition(mut self, edition: Edition) -> Self {
        self.edition = edition;
        self
    }

    pub fn cfg(mut self, cfg: CfgSet) -> Self {
        self.cfg = Some(cfg);
        self
    }

    pub fn deps(mut self, deps: Vec<String>) -> Self {
        self.deps = Some(deps);
        self
    }

    pub fn follow_modules(mut self, follow: bool) -> Self {
        self.follow_modules = follow;
        self
    }
}

/// One step of a module path: the module's name, and whether its `mod`
/// item has `#[macro_use]` (so its macros stay in scope after it).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ScopeName {
    Mod(Arc<str>),
    /// A block: which source (by address) and which node of its tree.
    Block(usize, u32),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScopeStep {
    pub name: ScopeName,
    pub macro_use: bool,
}

/// One parsed file of a crate.
pub struct ParsedFile<'s> {
    /// Items whose `#[derive]`s have been expanded, so that a later round
    /// does not expand them again.
    pub derived: FastSet<NodeId>,
    pub source: &'s Source,
    pub path: PathBuf,
    /// Whether the file owns its directory (`lib.rs`, `main.rs`, `mod.rs`,
    /// or a `#[path]` file), so that its modules are beside it.
    pub mod_rs: bool,
    pub ast: Ast<'s>,
    /// The module's path from the crate root: `["a", "b"]` for
    /// `crate::a::b`; empty for the root.
    pub module: Vec<String>,
    /// The same path, with each step's `#[macro_use]`.
    pub scope: Vec<ScopeStep>,
    /// Where the file sits in the text of the crate: for each `mod` item
    /// on the way down, the position of its first token in its file (the
    /// token a macro expansion was called from, then the token itself).
    /// Files and macro definitions are ordered by this.
    pub pos: Vec<u32>,
    /// The file holding this module's `mod` item, and that item.
    pub parent: Option<(usize, NodeId)>,
}

/// A crate's files, in text order (the root first, then each module's file
/// after its parent's, in the order of the `mod` items).
pub struct ParsedCrate<'s> {
    pub name: String,
    /// The crates it may use (`CrateRoot::deps`).
    pub deps: Option<Vec<String>>,
    pub edition: Edition,
    pub follow_modules: bool,
    /// The root file's directory, the current directory for proc macros.
    pub dir: PathBuf,
    pub proc_macros: Vec<(String, PathBuf)>,
    /// The names of the macros those libraries define, once listed.
    pub proc_macro_names: Vec<String>,
    pub files: Vec<ParsedFile<'s>>,
    /// Every error found, by file.
    pub errors: Vec<Error<'s>>,
    /// The `mod` items whose files have been loaded (or tried), as the
    /// declaring file's position and the item.
    loaded: FastSet<(Vec<u32>, NodeId)>,
    /// Parent links, by position, for files loaded later.
    parent_pos: Vec<Option<(Vec<u32>, NodeId)>>,
    root_features: std::sync::OnceLock<RootFeatures>,
    /// Whether the crate is checked with the next trait solver (`-Znext-solver`).
    pub next_solver: bool,
}

/// The `#![feature(..)]`s of a crate's root that change type checking.
#[derive(Clone, Copy, Default)]
pub(crate) struct RootFeatures {
    pub deref_patterns: bool,
    pub yeet_expr: bool,
    pub pin_ergonomics: bool,
    pub ref_pat_eat: bool,
    pub ref_pat_structural: bool,
    pub mut_ref: bool,
    pub type_changing_struct_update: bool,
    pub impl_trait_in_bindings: bool,
    pub offset_of_slice: bool,
}

impl ParsedCrate<'_> {
    /// Found once, on first use: after expansion, when the root is settled.
    pub(crate) fn root_features(&self) -> RootFeatures {
        *self.root_features.get_or_init(|| {
            let Some(f) = self.files.first() else { return RootFeatures::default() };
            let a = &f.ast;
            let inner: Vec<String> = a.children(a.root).iter().filter(|&&c| a.kind(c) == Kind::InnerAttribute).map(|&c| a.text(c)).collect();
            let has = |name: &str| inner.iter().any(|t| t.contains(name));
            RootFeatures {
                deref_patterns: has("deref_patterns"),
                yeet_expr: has("yeet_expr"),
                pin_ergonomics: has("pin_ergonomics"),
                ref_pat_eat: inner.iter().any(|t| t.contains("ref_pat_eat_one_layer_2024") && !t.contains("_structural")),
                ref_pat_structural: has("ref_pat_eat_one_layer_2024_structural"),
                mut_ref: has("mut_ref"),
                type_changing_struct_update: has("type_changing_struct_update"),
                impl_trait_in_bindings: has("impl_trait_in_bindings"),
                offset_of_slice: has("offset_of_slice"),
            }
        })
    }
}

pub struct Session {
    pub sources: SourceMap,
    pub options: Options,
    pub(crate) proc_macro_server: Option<crate::proc_macro::Server>,
    /// Files read by `include!` (and later `include_str!`), which are
    /// sources of the compilation as much as module files are.
    pub included: Mutex<Vec<PathBuf>>,
    /// The text ranges (start and end addresses) of the code
    /// `format_args!` expands to, which resolves as if written in
    /// `core::fmt` (as rustc reaches `fmt::rt` through lang items).
    pub format_texts: Mutex<Vec<(usize, usize)>>,
    /// The text ranges of the code built-in macros and derives write
    /// (`format_args!`'s too), whose `::core::x` names the crate `core`
    /// in a 2015 crate as in any other, as `$crate` would.
    pub builtin_texts: Mutex<Vec<(usize, usize)>>,
    /// Tokens a procedural macro gave `Span::mixed_site()` (or `def_site`):
    /// their start and end addresses, and the number of the expansion that
    /// made them, the syntax context they share for local variables.
    pub proc_hygiene: Mutex<Vec<(usize, usize, u32)>>,
    /// The text a procedural macro gave, and the edition of the macro's crate.
    pub proc_editions: Mutex<Vec<(usize, usize, crate::lexer::Edition)>>,
    /// Tokens a procedural macro gave `Span::def_site()`, by start address: their
    /// length and the crate the macro was called in. (Paths and
    /// macro names among them resolve from that crate's root, not where
    /// the call is.)
    pub proc_def_site: Mutex<std::collections::HashMap<usize, (usize, usize)>>,
    proc_ctxs: std::sync::atomic::AtomicU32,
    /// Each crate's configuration where it has its own
    /// (`CrateRoot::cfg`), by index in `parse_crates`.
    crate_cfgs: Mutex<Vec<Option<Arc<CfgSet>>>>,
    session_cfg: Option<Arc<CfgSet>>,
}

/// Reading and parsing one file.
struct Job<'s> {
    krate: usize,
    path: PathBuf,
    pos: Vec<u32>,
    module: Vec<String>,
    scope: Vec<ScopeStep>,
    mod_rs: bool,
    edition: Edition,
    follow: bool,
    /// The parent's position and `mod` item, and the item's name for
    /// errors.
    decl: Option<(Vec<u32>, NodeId, &'s str)>,
}

/// What a job produced.
struct Done<'s> {
    krate: usize,
    file: Option<ParsedFile<'s>>,
    parent: Option<(Vec<u32>, NodeId)>,
    errors: Vec<Error<'s>>,
    /// `mod` items this job queued files for.
    loaded: Vec<(Vec<u32>, NodeId)>,
}

/// The position of a node in its file's text order: the token its
/// expansion was called from, then its own first token.
pub fn node_pos(ast: &Ast, id: NodeId) -> [u32; 2] {
    let first = ast.node(id).first as usize;
    [ast.origin_of(first), first as u32]
}

impl Session {
    pub fn new(options: Options) -> Self {
        let proc_macro_server = options.proc_macro_server.as_ref().map(crate::proc_macro::Server::new);
        let session_cfg = options.cfg.clone().map(Arc::new);
        Session {
            sources: SourceMap::new(),
            options,
            proc_macro_server,
            included: Mutex::new(Vec::new()),
            format_texts: Mutex::new(Vec::new()),
            builtin_texts: Mutex::new(Vec::new()),
            proc_hygiene: Mutex::new(Vec::new()),
            proc_editions: Mutex::new(Vec::new()),
            proc_def_site: Mutex::new(Default::default()),
            proc_ctxs: std::sync::atomic::AtomicU32::new(0),
            crate_cfgs: Mutex::new(Vec::new()),
            session_cfg,
        }
    }

    pub(crate) fn threads(&self) -> usize {
        if self.options.threads == 0 { pool::default_threads() } else { self.options.threads }
    }

    /// Adds text made during the compilation to the source map, and
    /// returns it for the life of the session.
    pub fn add_text(&self, name: &str, text: String) -> &str {
        &self.sources.add(Source::new(name, text)).text
    }

    /// Notes that `t` was written by procedural macro expansion `id` with
    /// hygienic names (see `proc_hygiene`).
    pub(crate) fn next_proc_ctx(&self) -> u32 {
        self.proc_ctxs.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
    }

    /// Notes that the text `t` was written by a macro of a crate of `edition`.
    pub(crate) fn add_proc_edition(&self, t: &str, edition: crate::lexer::Edition) {
        let start = t.as_ptr() as usize;
        self.proc_editions.lock().unwrap().push((start, start + t.len(), edition));
    }

    /// The edition of the procedural macro that wrote the text `t` is in.
    pub(crate) fn proc_edition_of(&self, t: &str) -> Option<crate::lexer::Edition> {
        let at = t.as_ptr() as usize;
        self.proc_editions.lock().unwrap().iter().find(|&&(a, b, _)| a <= at && at < b).map(|x| x.2)
    }

    pub(crate) fn add_proc_hygiene(&self, t: &str, id: u32) {
        let start = t.as_ptr() as usize;
        self.proc_hygiene.lock().unwrap().push((start, start + t.len(), id));
    }

    /// Adds code a built-in macro or derive wrote (see `builtin_texts`).
    pub(crate) fn add_builtin_text(&self, name: &str, text: String) -> &str {
        let t = self.add_text(name, text);
        let start = t.as_ptr() as usize;
        self.builtin_texts.lock().unwrap().push((start, start + t.len()));
        t
    }

    /// Adds code `format_args!` expands to (see `format_texts`).
    pub(crate) fn add_format_text(&self, text: String) -> &str {
        let t = self.add_builtin_text("<format_args!>", text);
        let start = t.as_ptr() as usize;
        self.format_texts.lock().unwrap().push((start, start + t.len()));
        t
    }

    /// The configuration to strip crate `krate`'s code with, if any.
    pub fn cfg_of(&self, krate: usize) -> Option<Arc<CfgSet>> {
        self.crate_cfgs.lock().unwrap().get(krate).cloned().flatten().or_else(|| self.session_cfg.clone())
    }

    /// Loads and parses crates, all at once.
    pub fn parse_crates(&self, roots: Vec<CrateRoot>) -> Vec<ParsedCrate<'_>> {
        *self.crate_cfgs.lock().unwrap() = roots.iter().map(|r| r.cfg.clone().map(Arc::new)).collect();
        let mut crates: Vec<ParsedCrate> = roots
            .iter()
            .map(|r| ParsedCrate {
                name: r.name.clone(),
                deps: r.deps.clone(),
                edition: r.edition,
                follow_modules: r.follow_modules,
                dir: r.root.parent().map_or_else(PathBuf::new, Path::to_path_buf),
                proc_macros: r.proc_macros.clone(),
                proc_macro_names: Vec::new(),
                files: Vec::new(),
                errors: Vec::new(),
                loaded: FastSet::default(),
                parent_pos: Vec::new(),
                root_features: Default::default(),
                next_solver: r.cfg.as_ref().is_some_and(|c| c.is_set("epitome_next_solver")),
            })
            .collect();
        let jobs = roots
            .iter()
            .enumerate()
            .map(|(k, r)| Job {
                krate: k,
                path: r.root.clone(),
                pos: Vec::new(),
                module: Vec::new(),
                scope: Vec::new(),
                mod_rs: true,
                edition: r.edition,
                follow: r.follow_modules,
                decl: None,
            })
            .collect();
        self.load(&mut crates, jobs);
        crates
    }

    /// Runs file jobs (and the jobs for the modules they find), and puts
    /// the files in their crates in text order.
    fn load<'s>(&'s self, crates: &mut [ParsedCrate<'s>], jobs: Vec<Job<'s>>) {
        if jobs.is_empty() {
            return;
        }
        let done: Mutex<Vec<Done>> = Mutex::new(Vec::new());
        pool::run(self.threads(), jobs, |job, queue| {
            let result = self.parse_job(job, queue);
            done.lock().unwrap().push(result);
        });
        let mut done = done.into_inner().unwrap();
        done.sort_by(|a, b| {
            let pa = a.file.as_ref().map(|f| &f.pos);
            let pb = b.file.as_ref().map(|f| &f.pos);
            (a.krate, pa).cmp(&(b.krate, pb))
        });
        let mut changed = vec![false; crates.len()];
        for d in done {
            let c = &mut crates[d.krate];
            c.errors.extend(d.errors);
            c.loaded.extend(d.loaded);
            if let Some(f) = d.file {
                c.files.push(f);
                c.parent_pos.push(d.parent);
                changed[d.krate] = true;
            }
        }
        for (c, changed) in crates.iter_mut().zip(changed) {
            if changed {
                c.sort_files();
            }
        }
    }

    fn parse_job<'s>(&'s self, job: Job<'s>, queue: &pool::Queue<Job<'s>>) -> Done<'s> {
        let parent = job.decl.as_ref().map(|(k, n, _)| (k.clone(), *n));
        let mut done = Done { krate: job.krate, file: None, parent, errors: Vec::new(), loaded: Vec::new() };
        let text = match std::fs::read_to_string(&job.path) {
            Ok(t) => t,
            Err(e) => {
                let at = job.decl.as_ref().map_or("", |d| d.2);
                done.errors.push(Error::new(at, ErrorKind::CannotRead { path: job.path.display().to_string(), error: e.to_string() }));
                return done;
            }
        };
        let source = self.sources.add(Source::new(job.path.display().to_string(), crate::lexer::normalize_names(text)));
        let mut ast = match parse_str(&source.text, job.edition) {
            Ok(ast) => ast,
            Err(e) => {
                done.errors.push(e);
                return done;
            }
        };
        if let Some(cfg) = self.cfg_of(job.krate) {
            let eof = Token(&source.text[source.text.len()..]);
            done.errors.extend(strip(&mut ast, &cfg, job.edition, eof));
        }
        let file = ParsedFile {
            derived: FastSet::default(),
            source,
            path: job.path,
            mod_rs: job.mod_rs,
            ast,
            module: job.module,
            scope: job.scope,
            pos: job.pos,
            parent: None,
        };
        if job.follow {
            let (jobs, errors) = module_jobs(job.krate, &file, job.edition, &FastSet::default(), &|_| None);
            done.errors.extend(errors);
            for j in jobs {
                done.loaded.push((file.pos.clone(), j.decl.as_ref().unwrap().1));
                queue.push(j);
            }
        }
        done.file = Some(file);
        done
    }

    /// Loads the files of `mod` items that are new since the last load
    /// (made by macro expansion). Returns how many files were loaded.
    pub fn load_new_modules<'s>(&'s self, crates: &mut [ParsedCrate<'s>]) -> usize {
        let mut jobs = Vec::new();
        for (k, c) in crates.iter_mut().enumerate() {
            if !c.follow_modules {
                continue;
            }
            let included = self.included.lock().unwrap().clone();
            let included_dir = |t: &str| {
                let p = PathBuf::from(&self.sources.find(t)?.name);
                included.contains(&p).then(|| p.parent().unwrap_or(Path::new("")).to_path_buf())
            };
            for f in &c.files {
                let (js, errors) = module_jobs(k, f, c.edition, &c.loaded, &included_dir);
                c.errors.extend(errors);
                jobs.extend(js);
            }
            for j in &jobs {
                if j.krate == k
                    && let Some((p, n, _)) = &j.decl
                {
                    c.loaded.insert((p.clone(), *n));
                }
            }
        }
        let before: usize = crates.iter().map(|c| c.files.len()).sum();
        self.load(crates, jobs);
        crates.iter().map(|c| c.files.len()).sum::<usize>() - before
    }
}

impl<'s> ParsedCrate<'s> {
    /// Puts the files in text order and links each to its parent.
    fn sort_files(&mut self) {
        let mut order: Vec<usize> = (0..self.files.len()).collect();
        order.sort_by(|&a, &b| self.files[a].pos.cmp(&self.files[b].pos));
        let mut files: Vec<Option<ParsedFile<'s>>> = std::mem::take(&mut self.files).into_iter().map(Some).collect();
        let mut parents: Vec<Option<(Vec<u32>, NodeId)>> = std::mem::take(&mut self.parent_pos);
        let mut sorted = Vec::with_capacity(files.len());
        let mut sorted_parents = Vec::with_capacity(files.len());
        for i in order {
            sorted.push(files[i].take().unwrap());
            sorted_parents.push(parents[i].take());
        }
        let index: crate::hash::FastMap<Vec<u32>, usize> =
            sorted.iter().enumerate().map(|(i, f)| (f.pos.clone(), i)).collect();
        for (f, p) in sorted.iter_mut().zip(&sorted_parents) {
            f.parent = p.as_ref().and_then(|(pp, n)| index.get(pp).map(|&i| (i, *n)));
        }
        self.files = sorted;
        self.parent_pos = sorted_parents;
    }
}

/// The jobs for a file's out-of-line modules not yet in `loaded`, and
/// errors for modules with no file.
fn module_jobs<'s>(
    krate: usize,
    file: &ParsedFile<'s>,
    edition: Edition,
    loaded: &FastSet<(Vec<u32>, NodeId)>,
    included_dir: &dyn Fn(&str) -> Option<PathBuf>,
) -> (Vec<Job<'s>>, Vec<Error<'s>>) {
    let ast = &file.ast;
    let file_dir = file.path.parent().unwrap_or(Path::new("")).to_path_buf();
    let children_dir =
        if file.mod_rs { file_dir.clone() } else { file_dir.join(file.path.file_stem().unwrap_or_default()) };
    let mut found = Vec::new();
    scan_modules(ast, ast.root, &file_dir, &children_dir, true, included_dir, &mut found);
    let mut jobs = Vec::new();
    let mut errors = Vec::new();
    for m in found {
        if loaded.contains(&(file.pos.clone(), m.item)) {
            continue;
        }
        let mut pos = file.pos.clone();
        pos.extend(node_pos(ast, m.item));
        let mut module = file.module.clone();
        let mut scope = file.scope.clone();
        for step in &m.inline {
            if let ScopeName::Mod(n) = &step.name {
                module.push(n.to_string());
            }
            scope.push(step.clone());
        }
        module.push(m.name.to_string());
        scope.push(ScopeStep { name: ScopeName::Mod(m.name.into()), macro_use: has_attribute(ast, m.item, "macro_use") });
        let decl = Some((file.pos.clone(), m.item, m.name));
        match m.file {
            Ok((path, mod_rs)) => {
                jobs.push(Job { krate, path, pos, module, scope, mod_rs, edition, follow: true, decl });
            }
            // Reported in the module's place, as if it were a file that
            // failed.
            Err(Some(message)) => errors.push(Error::new(m.name, message)),
            // Missing, but under `cfg`: left to cfg evaluation.
            Err(None) => {}
        }
    }
    (jobs, errors)
}

/// An out-of-line module found in a file.
struct FoundModule<'s> {
    item: NodeId,
    name: &'s str,
    /// Inline modules between the file and this one.
    inline: Vec<ScopeStep>,
    /// The module's file and whether it owns its directory; or why there
    /// is none (`None` when it may be configured away).
    file: Result<(PathBuf, bool), Option<ErrorKind>>,
}

/// Finds the `mod name;` items under `node` (the file's root or an inline
/// module) and works out their files, as the Reference's module rules
/// say: `dir/name.rs` or `dir/name/mod.rs`, or a `#[path]`, which is
/// relative to the file's own directory outside inline modules and to the
/// inline modules' directory inside them.
fn scan_modules<'s>(
    ast: &Ast<'s>,
    node: NodeId,
    file_dir: &Path,
    dir: &Path,
    top: bool,
    included_dir: &dyn Fn(&str) -> Option<PathBuf>,
    out: &mut Vec<FoundModule<'s>>,
) {
    scan_into(ast, node, file_dir, dir, top, included_dir, &mut Vec::new(), out);
}

#[allow(clippy::too_many_arguments)]
fn scan_into<'s>(
    ast: &Ast<'s>,
    node: NodeId,
    file_dir: &Path,
    dir: &Path,
    top: bool,
    included_dir: &dyn Fn(&str) -> Option<PathBuf>,
    inline: &mut Vec<ScopeStep>,
    out: &mut Vec<FoundModule<'s>>,
) {
    for &item in ast.children(node) {
        if ast.kind(item) != Kind::Mod {
            continue;
        }
        let Some(name_node) = ast.child(item, Kind::Name) else { continue };
        let name = ast.token(name_node).ident_name();
        let path_attr = attribute_value(ast, item, "path");
        let configured = has_attribute(ast, item, "cfg") || has_attribute(ast, item, "cfg_attr");
        let is_inline = ast.tokens_of(item).last().is_some_and(|t| t.0 == "}");
        if is_inline {
            // `#[path]` on it, or `#![path]` in it.
            let sub = match path_attr.or_else(|| inner_attribute_value(ast, item, "path")) {
                Some(p) => dir.join(p),
                None => dir.join(name),
            };
            inline.push(ScopeStep { name: ScopeName::Mod((&*name).into()), macro_use: has_attribute(ast, item, "macro_use") });
            scan_into(ast, item, file_dir, &sub, false, included_dir, inline, out);
            inline.pop();
            continue;
        }
        // A `mod` written in a file `include!` brought in: beside that
        // file.
        let included = if top { included_dir(name) } else { None };
        let (file_dir, dir) = match &included {
            Some(d) => (d.as_path(), d.as_path()),
            None => (file_dir, dir),
        };
        let file = if let Some(p) = path_attr {
            let path = if top { file_dir.join(p) } else { dir.join(p) };
            if path.exists() || !configured { Ok((path, true)) } else { Err(None) }
        } else {
            let flat = dir.join(format!("{name}.rs"));
            let nested = dir.join(name).join("mod.rs");
            match (flat.exists(), nested.exists()) {
                (true, false) => Ok((flat, false)),
                (false, true) => Ok((nested, true)),
                (true, true) => {
                    Err(Some(ErrorKind::ModuleInTwoFiles { name: name.to_string(), flat: flat.display().to_string(), nested: nested.display().to_string() }))
                }
                (false, false) if configured => Err(None),
                (false, false) => Err(Some(ErrorKind::ModuleFileMissing {
                    name: name.to_string(),
                    flat: flat.display().to_string(),
                    nested: nested.display().to_string(),
                })),
            }
        };
        out.push(FoundModule { item, name, inline: inline.clone(), file });
    }
}

/// The attributes of an item, as (name, node).
/// A native library a crate links with: `#[link(name = "m")]` on an
/// `extern` block, and its `kind` (`"static"`, `"framework"`, ...).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NativeLib {
    pub name: String,
    pub kind: Option<String>,
}

impl Session {
    /// The errors with a rustc code that loading and expanding crates
    /// `only` found, as the checkers give theirs.
    pub fn early_diagnostics(&self, crates: &[ParsedCrate], only: &[u32]) -> Vec<crate::borrowck::Diagnostic> {
        only.iter()
            .flat_map(|&k| crates[k as usize].errors.iter().map(move |e| (k, e)))
            .filter_map(|(k, e)| {
                let code = e.kind.code()?;
                let at = self.sources.find(e.at)?.locate(e.at);
                Some(crate::borrowck::Diagnostic { krate: k, file: at.name, line: at.line, col: at.col, code, kind: e.kind.clone(), subject: None })
            })
            .collect()
    }

    /// The native libraries the `extern` blocks of `crates` link with, each
    /// once: the last crate's (the program's) first, then those it uses;
    /// those whose own `cfg(..)` does not hold left out.
    pub fn native_libs(&self, crates: &[ParsedCrate]) -> Vec<NativeLib> {
        let mut out = Vec::new();
        for c in crates.iter().rev() {
            for f in &c.files {
                let ast = &f.ast;
                let mut stack = vec![ast.root];
                while let Some(n) = stack.pop() {
                    if ast.kind(n) == Kind::ExternBlock {
                        for (name, a) in attributes(ast, n) {
                            if name == "link"
                                && let Some(lib) = self.link_attribute(ast, a)
                                && !out.contains(&lib)
                            {
                                out.push(lib);
                            }
                        }
                    }
                    stack.extend(ast.children(n).iter().rev());
                }
            }
        }
        out
    }

    /// The library `#[link(name = "..", kind = "..", cfg(..))]` names, if
    /// it names one and its `cfg` holds.
    fn link_attribute(&self, ast: &Ast, a: NodeId) -> Option<NativeLib> {
        let tt = ast.child(a, Kind::TokenTree)?;
        let toks = ast.tokens_of(tt);
        let inner = toks.get(1..toks.len().checked_sub(1)?)?;
        let (mut name, mut kind) = (None, None);
        // Each `key = "value"` or `cfg(..)`, between commas outside
        // brackets.
        let mut depth = 0;
        let mut start = 0;
        for i in 0..=inner.len() {
            match inner.get(i).map(|t| t.0) {
                Some("(" | "[" | "{") => depth += 1,
                Some(")" | "]" | "}") => depth -= 1,
                Some(",") | None if depth == 0 => {
                    let part = &inner[start..i];
                    start = i + 1;
                    match part {
                        [Token("cfg"), Token("("), cond @ .., Token(")")] => {
                            if let Some(cfg) = &self.options.cfg
                                && !cfg.eval(cond, Token("")).unwrap_or(false)
                            {
                                return None;
                            }
                        }
                        [Token(key), Token("="), Token(value)] => {
                            let v = crate::cfg::string_value(value).to_string();
                            match *key {
                                "name" => name = Some(v),
                                "kind" => kind = Some(v),
                                _ => {}
                            }
                        }
                        _ => {}
                    }
                }
                _ => {}
            }
        }
        Some(NativeLib { name: name?, kind })
    }
}

pub(crate) fn attributes<'p>(ast: &'p Ast, item: NodeId) -> impl Iterator<Item = (String, NodeId)> + 'p {
    ast.children(item).iter().copied().filter(move |&a| ast.kind(a) == Kind::Attribute).filter_map(move |a| {
        let path = ast.child(a, Kind::Path)?;
        Some((ast.text(path), a))
    })
}

/// The first attribute of `item` whose path reads `name`.
fn attribute_named(ast: &Ast, item: NodeId, name: &str) -> Option<NodeId> {
    ast.children(item).iter().copied().find(|&a| {
        ast.kind(a) == Kind::Attribute && ast.child(a, Kind::Path).is_some_and(|p| ast.text_is(p, name))
    })
}

pub(crate) fn has_attribute(ast: &Ast, item: NodeId, name: &str) -> bool {
    attribute_named(ast, item, name).is_some()
}

/// The string in `#[name = "value"]`, without quotes.
/// `#![name = "value"]` among `item`'s inner attributes: the value.
fn inner_attribute_value(ast: &Ast, item: NodeId, name: &str) -> Option<String> {
    let a = ast.children(item).iter().copied().find(|&a| {
        ast.kind(a) == Kind::InnerAttribute && ast.child(a, Kind::Path).is_some_and(|p| ast.text(p) == name)
    })?;
    let value = *ast.children(a).last()?;
    if ast.kind(value) != Kind::Literal {
        return None;
    }
    let t = ast.token(value).0;
    let body = t.trim_start_matches('r').trim_matches('#');
    Some(body.strip_prefix('"')?.strip_suffix('"')?.to_string())
}

pub(crate) fn attribute_value(ast: &Ast, item: NodeId, name: &str) -> Option<String> {
    let a = attribute_named(ast, item, name)?;
    let value = *ast.children(a).last()?;
    if ast.kind(value) != Kind::Literal {
        return None;
    }
    let t = ast.token(value).0;
    let body = t.trim_start_matches('r').trim_matches('#');
    Some(body.strip_prefix('"')?.strip_suffix('"')?.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Writes files under a fresh directory in the system's temporary
    /// directory, and returns it.
    fn tree(name: &str, files: &[(&str, &str)]) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("epitome-rustc-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        for (path, text) in files {
            let p = dir.join(path);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(p, text).unwrap();
        }
        dir
    }

    fn modules(c: &ParsedCrate) -> Vec<String> {
        c.files.iter().map(|f| format!("{} {}", f.module.join("::"), f.parent.map_or(-1, |p| p.0 as i64))).collect()
    }

    #[test]
    fn follows_modules_in_tree_order() {
        let dir = tree(
            "mods",
            &[
                ("src/lib.rs", "mod a; mod b; mod c { mod d; } #[path = \"other.rs\"] mod e;"),
                ("src/a.rs", "mod x;"),
                ("src/a/x.rs", "fn f() {}"),
                ("src/b/mod.rs", "mod y;"),
                ("src/b/y.rs", ""),
                ("src/c/d.rs", ""),
                ("src/other.rs", "mod z;"),
                ("src/z.rs", ""),
            ],
        );
        for threads in [1, 4] {
            let s = Session::new(Options { threads, ..Default::default() });
            let crates = s.parse_crates(vec![CrateRoot::new("t", dir.join("src/lib.rs"))]);
            let c = &crates[0];
            assert!(c.errors.is_empty(), "{}", c.errors[0].render_in(&s.sources));
            assert_eq!(modules(c), [" -1", "a 0", "a::x 1", "b 0", "b::y 3", "c::d 0", "e 0", "e::z 6"]);
        }
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn missing_modules() {
        let dir = tree("missing", &[("src/main.rs", "#[cfg(windows)] mod w; mod gone;")]);
        let s = Session::new(Options::default());
        let crates = s.parse_crates(vec![CrateRoot::new("t", dir.join("src/main.rs"))]);
        let c = &crates[0];
        assert_eq!(c.files.len(), 1);
        assert_eq!(c.errors.len(), 1);
        let msg = c.errors[0].render_in(&s.sources);
        assert!(msg.contains("main.rs:1:28: error: no file for module `gone`"), "{msg}");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn several_crates_at_once() {
        let dir = tree("many", &[("a/lib.rs", "mod m;"), ("a/m.rs", ""), ("b/lib.rs", "fn (")]);
        let s = Session::new(Options { threads: 3, ..Default::default() });
        let crates =
            s.parse_crates(vec![CrateRoot::new("a", dir.join("a/lib.rs")), CrateRoot::new("b", dir.join("b/lib.rs"))]);
        assert_eq!(crates[0].files.len(), 2);
        assert!(crates[0].errors.is_empty());
        assert_eq!(crates[1].files.len(), 0);
        assert_eq!(crates[1].errors.len(), 1);
        let _ = std::fs::remove_dir_all(dir);
    }
}
