//! The C preprocessor.
//!
//! Files are lexed whole into token vectors; the preprocessor walks them,
//! runs directives where a line starts with `#`, and expands macros with
//! hide sets (a token knows which macros it came out of, so it is never
//! expanded by them again). Tokens read ahead of the file, such as a
//! macro's expansion, wait on the `pending` stack.

mod directive;
mod eval;
mod expand;
mod render;
mod token;

pub use render::render;
pub use token::{HideSet, PpToken, lex, lex_line};

use crate::lexer::{Dialect, Kind};
use crate::source::{Diag, FileId, Files, Loc, Severity};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// The language standard, which sets `__STDC_VERSION__` and whether GNU
/// extensions are on.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Std {
    C11,
    C17,
    /// GCC 13's `-std=c2x`: C23 as drafted, `__STDC_VERSION__` 202000L.
    C2x,
    /// C23 as published, `__STDC_VERSION__` 202311L.
    C23,
    Gnu11,
    Gnu17,
    Gnu2x,
    Gnu23,
}

impl Std {
    pub fn parse(s: &str) -> Option<Std> {
        Some(match s {
            "c11" | "c1x" | "iso9899:2011" => Std::C11,
            "c17" | "c18" | "iso9899:2017" | "iso9899:2018" => Std::C17,
            "c2x" => Std::C2x,
            "c23" | "iso9899:2024" => Std::C23,
            "gnu11" | "gnu1x" => Std::Gnu11,
            "gnu17" | "gnu18" => Std::Gnu17,
            "gnu2x" => Std::Gnu2x,
            "gnu23" => Std::Gnu23,
            _ => return None,
        })
    }

    pub fn gnu(self) -> bool {
        matches!(self, Std::Gnu11 | Std::Gnu17 | Std::Gnu2x | Std::Gnu23)
    }

    /// C23, in either of its spellings.
    pub fn c23(self) -> bool {
        matches!(self, Std::C2x | Std::C23 | Std::Gnu2x | Std::Gnu23)
    }

    /// What the lexer does differently: trigraphs in ISO C11 and C17, and C23's tokens.
    pub fn dialect(self) -> Dialect {
        Dialect { c23: self.c23(), trigraphs: matches!(self, Std::C11 | Std::C17) }
    }

    /// `#elifdef` and `#elifndef` are C23's, and GCC takes them in the GNU modes too.
    pub fn elifdef(self) -> bool {
        self.gnu() || self.c23()
    }

    /// `[[gnu::name]]` is known to `__has_attribute` in the GNU modes and in C23.
    pub fn scoped_attributes(self) -> bool {
        self.gnu() || self.c23()
    }

    fn version(self) -> &'static str {
        match self {
            Std::C11 | Std::Gnu11 => "201112L",
            Std::C17 | Std::Gnu17 => "201710L",
            Std::C2x | Std::Gnu2x => "202000L",
            Std::C23 | Std::Gnu23 => "202311L",
        }
    }
}

pub struct Options {
    /// `-I`: searched for both forms of `#include`, first.
    pub include: Vec<PathBuf>,
    /// `-iquote`: searched for `#include "..."` only, after the current directory.
    pub iquote: Vec<PathBuf>,
    /// `-isystem` and the default system directories, after `-I`.
    pub system: Vec<PathBuf>,
    /// `-include`: files processed before the main one.
    pub forced: Vec<PathBuf>,
    pub std: Std,
    /// Define the predefined macros of the target (x86-64 Linux, GCC 13).
    pub predefined: bool,
}

impl Default for Options {
    fn default() -> Options {
        Options {
            include: Vec::new(),
            iquote: Vec::new(),
            system: ["/usr/lib/gcc/x86_64-linux-gnu/13/include", "/usr/local/include", "/usr/include/x86_64-linux-gnu", "/usr/include"].iter().map(PathBuf::from).collect(),
            forced: Vec::new(),
            std: Std::Gnu17,
            predefined: true,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Builtin {
    File,
    Line,
    Counter,
    Date,
    Time,
    IncludeLevel,
    BaseFile,
}

#[derive(Debug)]
pub(crate) struct Macro {
    pub name: Arc<str>,
    pub func: bool,
    /// The named parameters, not counting the variadic one.
    pub params: Vec<Arc<str>>,
    pub variadic: bool,
    /// `__VA_ARGS__`, or the name given to `args...`.
    pub va_name: Arc<str>,
    pub body: Vec<PpToken>,
    pub builtin: Option<Builtin>,
}

impl Macro {
    /// Which parameter `t` names: the variadic one is `params.len()`.
    pub fn param_index(&self, t: &PpToken) -> Option<usize> {
        if !self.func || t.kind != Kind::Ident {
            return None;
        }
        if let Some(p) = self.params.iter().position(|p| **p == *t.text) {
            return Some(p);
        }
        if self.variadic && *t.text == *self.va_name {
            return Some(self.params.len());
        }
        None
    }
}

struct Frame {
    toks: Arc<Vec<PpToken>>,
    pos: usize,
    /// The file as it was found, which is what `__FILE__` says.
    name: Arc<str>,
    canon: Option<PathBuf>,
    /// Which search directory it was found in, for `#include_next`.
    dir_idx: Option<usize>,
    /// Added to a physical line to give the presumed one (`#line`).
    line_delta: i64,
    /// The physical line of the last `Newline` read.
    last_nl: u32,
}

struct Cond {
    taken: bool,
    seen_else: bool,
    /// How many files were open when it began.
    frame: usize,
    loc: Loc,
}

pub struct Preprocessor {
    opts: Options,
    pub files: Files,
    macros: HashMap<Arc<str>, Arc<Macro>>,
    frames: Vec<Frame>,
    /// Tokens waiting to be read; the next one is the last.
    pending: Vec<PpToken>,
    conds: Vec<Cond>,
    pub diags: Vec<Diag>,
    once: HashSet<PathBuf>,
    guards: HashMap<PathBuf, Option<Arc<str>>>,
    cache: HashMap<PathBuf, (FileId, Arc<Vec<PpToken>>)>,
    pushed: HashMap<Arc<str>, Vec<Option<Arc<Macro>>>>,
    counter: u32,
    /// False while expanding a macro argument on its own: no reading from files.
    file_enabled: bool,
    /// Expanding an `#if` line: `defined` and `__has_*` are operators.
    in_if: bool,
    base_file: Arc<str>,
    /// `-I` then system directories, canonicalized, to tell which one a directory is.
    canon_dirs: Vec<PathBuf>,
    has: HashMap<(String, String), String>,
    out: Vec<PpToken>,
    /// An expansion to nothing passes its leading space (and line start) to the next token.
    carry_space: bool,
    carry_bol: bool,
}

const PREDEFINED: &str = include_str!("../predef/gcc13-x86_64-linux.h");
const HAS_TABLE: &str = include_str!("../predef/has.txt");

impl Preprocessor {
    pub fn new(opts: Options) -> Preprocessor {
        let mut pp = Preprocessor {
            opts,
            files: Files::default(),
            macros: HashMap::new(),
            frames: Vec::new(),
            pending: Vec::new(),
            conds: Vec::new(),
            diags: Vec::new(),
            once: HashSet::new(),
            guards: HashMap::new(),
            cache: HashMap::new(),
            pushed: HashMap::new(),
            counter: 0,
            file_enabled: true,
            in_if: false,
            base_file: "".into(),
            canon_dirs: Vec::new(),
            has: HashMap::new(),
            out: Vec::new(),
            carry_space: false,
            carry_bol: false,
        };
        pp.canon_dirs = pp.opts.include.iter().chain(pp.opts.system.iter()).map(|d| std::fs::canonicalize(d).unwrap_or_else(|_| d.clone())).collect();
        for l in HAS_TABLE.lines() {
            let f: Vec<&str> = l.split_whitespace().collect();
            if f.len() == 3 && !l.starts_with('#') {
                pp.has.insert((f[0].to_string(), f[1].to_string()), f[2].to_string());
            }
        }
        for (n, b) in [
            ("__FILE__", Builtin::File),
            ("__LINE__", Builtin::Line),
            ("__COUNTER__", Builtin::Counter),
            ("__DATE__", Builtin::Date),
            ("__TIME__", Builtin::Time),
            ("__INCLUDE_LEVEL__", Builtin::IncludeLevel),
            ("__BASE_FILE__", Builtin::BaseFile),
        ] {
            let name: Arc<str> = n.into();
            pp.macros.insert(name.clone(), Arc::new(Macro { name, func: false, params: vec![], variadic: false, va_name: "__VA_ARGS__".into(), body: vec![], builtin: Some(b) }));
        }
        if pp.opts.predefined {
            for l in PREDEFINED.lines() {
                if let Some(rest) = l.strip_prefix("#define ") {
                    pp.define_text(rest);
                }
            }
            let std = pp.opts.std;
            pp.undef("__STDC_VERSION__");
            pp.define_text(&format!("__STDC_VERSION__ {}", std.version()));
            if std.c23() {
                pp.define_text("__CHAR8_TYPE__ unsigned char");
                pp.define_text("__GCC_ATOMIC_CHAR8_T_LOCK_FREE 2");
            }
            if !std.gnu() {
                pp.define_text("__STRICT_ANSI__ 1");
                pp.undef("linux");
                pp.undef("unix");
            }
        }
        pp
    }

    pub fn options(&self) -> &Options {
        &self.opts
    }

    /// `-D`: `NAME`, `NAME=VALUE` or `NAME(ARGS)=VALUE`.
    pub fn define(&mut self, spec: &str) {
        match spec.split_once('=') {
            Some((n, v)) => self.define_text(&format!("{} {}", n, v)),
            None => self.define_text(&format!("{} 1", spec)),
        }
    }

    pub fn undef(&mut self, name: &str) {
        self.macros.remove(name);
    }

    fn define_text(&mut self, text: &str) {
        let id = self.files.add("<command line>");
        let toks = lex_line(text, id, self.opts.std.dialect());
        self.define_macro(&toks, Loc { file: id, line: 1 });
    }

    pub fn is_defined(&self, name: &str) -> bool {
        self.macros.contains_key(name) || matches!(name, "__has_include" | "__has_include_next" | "__has_attribute" | "__has_c_attribute" | "__has_cpp_attribute" | "__has_builtin")
    }

    pub(crate) fn error(&mut self, loc: Loc, msg: impl Into<String>) {
        self.diags.push(Diag { sev: Severity::Error, loc, msg: msg.into() });
    }

    pub(crate) fn warn(&mut self, loc: Loc, msg: impl Into<String>) {
        self.diags.push(Diag { sev: Severity::Warning, loc, msg: msg.into() });
    }

    pub fn has_errors(&self) -> bool {
        self.diags.iter().any(|d| d.sev == Severity::Error)
    }

    /// Preprocess a file on disk; the result is the output token stream.
    pub fn preprocess_file(&mut self, path: &Path) -> Vec<PpToken> {
        match std::fs::read(path) {
            Ok(bytes) => {
                self.base_file = path.to_string_lossy().as_ref().into();
                let text = String::from_utf8_lossy(&bytes).into_owned();
                self.run(&path.to_string_lossy(), &text, std::fs::canonicalize(path).ok())
            }
            Err(e) => {
                let id = self.files.add(&path.to_string_lossy());
                self.error(Loc { file: id, line: 0 }, format!("cannot read {}: {}", path.display(), e));
                Vec::new()
            }
        }
    }

    pub fn preprocess_str(&mut self, name: &str, text: &str) -> Vec<PpToken> {
        self.base_file = name.into();
        self.run(name, text, None)
    }

    fn run(&mut self, name: &str, text: &str, canon: Option<PathBuf>) -> Vec<PpToken> {
        let id = self.files.add(name);
        let toks = Arc::new(lex(text, id, self.opts.std.dialect()));
        self.frames.push(Frame { toks, pos: 0, name: name.into(), canon, dir_idx: None, line_delta: 0, last_nl: 0 });
        let forced = self.opts.forced.clone();
        for f in forced.iter().rev() {
            let p = f.to_string_lossy().into_owned();
            self.push_file(f.clone(), None, Loc { file: id, line: 0 }, &p);
        }
        self.out.clear();
        while let Some(t) = self.next_output() {
            self.out.push(t);
        }
        std::mem::take(&mut self.out)
    }

    /// Macro definitions as `#define` lines, sorted by name (what `-dM` prints).
    pub fn macro_defs(&self) -> Vec<String> {
        let mut v: Vec<String> = self
            .macros
            .values()
            .filter(|m| m.builtin.is_none())
            .map(|m| {
                let mut s = format!("#define {}", m.name);
                if m.func {
                    let mut ps: Vec<String> = m.params.iter().map(|p| p.to_string()).collect();
                    if m.variadic {
                        ps.push(if &*m.va_name == "__VA_ARGS__" { "...".into() } else { format!("{}...", m.va_name) });
                    }
                    s.push_str(&format!("({})", ps.join(", ")));
                }
                if !m.body.is_empty() {
                    s.push(' ');
                    for (i, t) in m.body.iter().enumerate() {
                        if i > 0 && t.space {
                            s.push(' ');
                        }
                        s.push_str(&t.text);
                    }
                }
                s
            })
            .collect();
        v.sort();
        v
    }

    /// The next token of the file (or of what is pending), with directives
    /// carried out. `raw` is for macro arguments: no directives, and the end
    /// of the file ends the arguments.
    pub(crate) fn read_file(&mut self, raw: bool) -> Option<PpToken> {
        loop {
            let Some(fr) = self.frames.last_mut() else { return None };
            if fr.pos >= fr.toks.len() {
                if raw {
                    return None;
                }
                self.pop_frame();
                continue;
            }
            let mut t = fr.toks[fr.pos].clone();
            fr.pos += 1;
            t.loc.line = (t.loc.line as i64 + fr.line_delta).max(0) as u32;
            if !raw && t.bol && t.is_hash() {
                if let Some(p) = self.directive(t) {
                    return Some(p);
                }
                continue;
            }
            return Some(t);
        }
    }

    fn pop_frame(&mut self) {
        self.frames.pop();
        let depth = self.frames.len();
        while let Some(c) = self.conds.last() {
            if c.frame <= depth {
                break;
            }
            let loc = c.loc;
            self.conds.pop();
            self.error(loc, "unterminated conditional directive");
        }
    }
}
