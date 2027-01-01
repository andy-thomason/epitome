//! Running procedural macros: libraries built by rustc, loaded and run by
//! the toolchain's own server, `libexec/rust-analyzer-proc-macro-srv`.
//!
//! The server reads one JSON request per line on stdin and answers one per
//! line on stdout. What is here was learnt by running it (its error
//! messages name the fields it wants), for API version 6:
//!
//! - `{"ApiVersionCheck":{}}` → `{"ApiVersionCheck":6}`.
//! - `{"ListMacros":{"dylib_path":P}}` → `{"ListMacros":{"Ok":[[name,
//!   kind], ...]}}`, kind `CustomDerive`, `FuncLike` or `Attr`.
//! - `{"ExpandMacro":{"lib":P, "env":[], "current_dir":D, "macro_body":T,
//!   "macro_name":N, "attributes":T or null}}` → `{"ExpandMacro":{"Ok":T}}`.
//!
//! A token tree `T` is flat: six arrays. `text` holds strings; `ident` is
//! `[span, text, raw]` per identifier; `punct` is `[span, char, joint]`;
//! `literal` is `[span, text, kind, suffix]` (suffix `u32::MAX` for none;
//! kind 0 `true`/`false`, 1 byte, 2 char, 3 integer, 4 float, 5 string,
//! 6 raw string, 7 byte string, 8 raw byte string, 9 C string, 10 raw C
//! string, with a raw string's `#` count in bits 8 and up); `subtree` is
//! `[open span, close span, delimiter, first, end]` per group (delimiter
//! 0 none, 1 `()`, 2 `{}`, 3 `[]`), whose members are `token_tree[first..
//! end]`; a member is `index << 2 | tag`, tag 0 subtree, 1 literal, 2
//! punct, 3 ident. Subtree 0 is the whole input, undelimited.
//!
//! The server's API is unstable and tied to the toolchain that built the
//! libraries, so the server must come from that toolchain.

use crate::error::ErrorKind;
use crate::expand::mbe_delims;
use crate::hash::FastMap;
use crate::json::{Json, nums, obj};
use crate::lexer::Token;
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

/// What kind of procedural macro.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ProcMacroKind {
    Derive,
    FuncLike,
    Attr,
}

/// The server, started when first needed. Requests from all threads go
/// through one process, one at a time.
pub struct Server {
    path: PathBuf,
    process: Mutex<Option<Process>>,
}

struct Process {
    child: Child,
    stdin: ChildStdin,
    stdout: BufReader<ChildStdout>,
}

impl Drop for Process {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

impl Server {
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Server { path: path.into(), process: Mutex::new(None) }
    }

    /// The server of the `rustc` on `PATH`, if it has one.
    pub fn from_rustc() -> Option<PathBuf> {
        let out = Command::new("rustc").args(["--print", "sysroot"]).output().ok()?;
        let sysroot = String::from_utf8(out.stdout).ok()?;
        let path = Path::new(sysroot.trim()).join("libexec/rust-analyzer-proc-macro-srv");
        path.exists().then_some(path)
    }

    /// Sends a request and reads the answer. A server that has failed is
    /// started again for the next request.
    fn request(&self, req: &Json) -> Result<Json, ErrorKind> {
        let mut guard = self.process.lock().unwrap();
        if guard.is_none() {
            let mut child = Command::new(&self.path)
                .env("RUST_ANALYZER_INTERNALS_DO_NOT_USE", "1")
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .stderr(Stdio::null())
                .spawn()
                .map_err(|e| ErrorKind::ProcMacroStart { path: self.path.display().to_string(), error: e.to_string() })?;
            let stdin = child.stdin.take().unwrap();
            let stdout = BufReader::new(child.stdout.take().unwrap());
            *guard = Some(Process { child, stdin, stdout });
        }
        let p = guard.as_mut().unwrap();
        let mut line = req.to_text();
        line.push('\n');
        if p.stdin.write_all(line.as_bytes()).and_then(|_| p.stdin.flush()).is_err() {
            *guard = None;
            return Err(ErrorKind::ProcMacroStopped);
        }
        // The answer is a line of JSON; a macro that prints writes to the
        // same stream, and its lines are passed over.
        loop {
            let mut answer = String::new();
            if !p.stdout.read_line(&mut answer).is_ok_and(|n| n > 0) {
                *guard = None;
                return Err(ErrorKind::ProcMacroStopped);
            }
            if answer.trim_start().starts_with('{')
                && let Ok(json) = Json::parse(&answer)
            {
                return Ok(json);
            }
        }
    }

    /// The procedural macros in a library.
    pub fn list_macros(&self, dylib: &Path) -> Result<Vec<(String, ProcMacroKind)>, ErrorKind> {
        let req = obj(vec![("ListMacros", obj(vec![("dylib_path", Json::String(dylib.display().to_string()))]))]);
        let answer = self.request(&req)?;
        let result = answer.get("ListMacros").ok_or(ErrorKind::ProcMacroBadAnswer("ListMacros"))?;
        if let Some(e) = result.get("Err") {
            return Err(ErrorKind::ProcMacroLoad { lib: dylib.display().to_string(), error: e.to_text() });
        }
        let list = result.get("Ok").and_then(Json::as_array).ok_or(ErrorKind::ProcMacroBadAnswer("ListMacros"))?;
        let mut out = Vec::new();
        for m in list {
            let pair = m.as_array().ok_or(ErrorKind::ProcMacroBadMacro)?;
            let (Some(name), Some(kind)) = (pair[0].as_str(), pair.get(1).and_then(Json::as_str)) else {
                return Err(ErrorKind::ProcMacroBadMacro);
            };
            let kind = match kind {
                "CustomDerive" => ProcMacroKind::Derive,
                "FuncLike" => ProcMacroKind::FuncLike,
                _ => ProcMacroKind::Attr,
            };
            out.push((name.to_string(), kind));
        }
        Ok(out)
    }

    /// Runs macro `name` of `dylib` on `body` (and, for an attribute macro,
    /// the attribute's arguments), and returns the output as source text.
    pub fn expand(
        &self,
        dylib: &Path,
        name: &str,
        body: &[Token],
        attr: Option<&[Token]>,
        current_dir: &Path,
    ) -> Result<String, ErrorKind> {
        let mut fields = vec![
            ("lib", Json::String(dylib.display().to_string())),
            ("env", Json::Array(Vec::new())),
            ("current_dir", Json::String(current_dir.display().to_string())),
            ("macro_body", to_flat(body)),
            ("macro_name", Json::String(name.to_string())),
        ];
        if let Some(a) = attr {
            fields.push(("attributes", to_flat(a)));
        }
        let answer = self.request(&obj(vec![("ExpandMacro", obj(fields))]))?;
        let result = answer.get("ExpandMacro").ok_or(ErrorKind::ProcMacroBadAnswer("ExpandMacro"))?;
        if let Some(e) = result.get("Err") {
            let msg =
                e.as_str().map(str::to_string).or_else(|| e.get("message").and_then(Json::as_str).map(str::to_string));
            return Err(ErrorKind::ProcMacroFailed(msg.unwrap_or_else(|| e.to_text())));
        }
        from_flat(result.get("Ok").ok_or(ErrorKind::ProcMacroBadAnswer("ExpandMacro"))?)
    }
}

// ---- Hosts: proc-macro crates built by Epitome itself ----
//
// A host is an executable Epitome builds from three crates: its own
// `proc_macro` (`proc_macro/proc_macro.rs`), the macro crate, and a `main`
// made by `host_source`. The compiler runs it once per expansion: the
// tokens go in as source text on stdin, and the output comes back in a
// temporary file whose path is an argument. The host shares our stdout and
// stderr, so what a macro prints appears live and in order, as with rustc,
// even if it then panics. `docs/proc-macros.md` follows one through.

/// A procedural macro found in a macro crate's source.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HostMacro {
    /// The name it is used by: the function's, or a derive's.
    pub name: String,
    /// The function that implements it.
    pub func: String,
    pub kind: ProcMacroKind,
}

/// The macros a macro crate defines, from its source text: each
/// `#[proc_macro]`, `#[proc_macro_attribute]` or `#[proc_macro_derive(Name)]`
/// attribute and the `fn` after it.
pub fn scan_macros(src: &str) -> Vec<HostMacro> {
    let mut out = Vec::new();
    let mut pending: Option<(String, ProcMacroKind)> = None;
    for line in src.lines() {
        let mut l = line.trim();
        if l.starts_with("//") {
            continue;
        }
        if let Some(rest) = l.strip_prefix("#[proc_macro_derive(") {
            let name: String = rest.chars().take_while(|c| c.is_alphanumeric() || *c == '_').collect();
            pending = Some((name, ProcMacroKind::Derive));
            // (The function may follow on the same line.)
            l = rest.split_once(")]").map_or("", |x| x.1).trim();
        } else if let Some(rest) = l.strip_prefix("#[proc_macro_attribute]") {
            pending = Some((String::new(), ProcMacroKind::Attr));
            l = rest.trim();
        } else if let Some(rest) = l.strip_prefix("#[proc_macro]") {
            pending = Some((String::new(), ProcMacroKind::FuncLike));
            l = rest.trim();
        }
        if let Some(i) = l.find("fn ")
            && let Some((name, kind)) = pending.take_if(|_| l.starts_with("pub fn ") || l.starts_with("fn "))
        {
            let func: String = l[i + 3..].chars().take_while(|c| c.is_alphanumeric() || *c == '_').collect();
            out.push(HostMacro { name: if name.is_empty() { func.clone() } else { name }, func, kind });
        }
    }
    out
}

/// The source of a host for macro crate `krate`: `expand(name, attr, body)`
/// takes the buffers of `proc_macro::__wire` and gives the output's (the
/// entry a compiler that loads the host into its own process calls), and
/// `main` is the command line round it: `host --list` prints
/// `name<TAB>kind` lines; `host NAME RESULT` reads from stdin the length
/// of the attribute arguments' buffer (a `u32`), that buffer, and the
/// item's, and writes the output's buffer to the file `RESULT`.
pub fn host_source(krate: &str, macros: &[HostMacro], edition: &str) -> String {
    host_source_with(krate, macros, true, edition)
}

/// `host_source`, without the `main` that runs as an executable (for a host
/// loaded into the compiler, which has no `lang_start` to run it).
pub fn host_source_with(krate: &str, macros: &[HostMacro], with_main: bool, edition: &str) -> String {
    let mut s = String::from(
        "use proc_macro::TokenStream;\nuse std::io::Read;\n\n\
         pub fn expand(name: &str, attr: &[u8], body: &[u8]) -> Vec<u8> {\n\
         \x20   proc_macro::__wire::begin();\n\
         \x20   proc_macro::__wire::set_edition(@YEAR@);\n\
         \x20   let attr: TokenStream = proc_macro::__wire::decode(attr);\n\
         \x20   let body: TokenStream = proc_macro::__wire::decode(body);\n\
         \x20   let out = ",
    )
    .replace("@YEAR@", edition);
    for m in macros {
        let call = match m.kind {
            ProcMacroKind::Attr => format!("{krate}::{}(attr.clone(), body.clone())", m.func),
            _ => format!("{krate}::{}(body.clone())", m.func),
        };
        s.push_str(&format!("if name == \"{}\" {{\n        {call}\n    }} else ", m.name));
    }
    s.push_str("{\n        panic!(\"no such macro\")\n    };\n    proc_macro::__wire::encode(&out)\n}\n\n");
    // The entry for a host loaded into the compiler (`jit`): C's calling
    // convention, the buffers as pointers and lengths, and the result
    // given to `sink`.
    s.push_str(
        "#[unsafe(no_mangle)]\npub extern \"C\" fn epitome_pm_expand(\n\
         \x20   name: *const u8, name_len: usize, attr: *const u8, attr_len: usize, body: *const u8, body_len: usize,\n\
         \x20   sink: extern \"C\" fn(*mut u8, *const u8, usize), ctx: *mut u8,\n) -> u32 {\n\
         \x20   let (name, attr, body) = unsafe {\n\
         \x20       (\n\
         \x20           std::str::from_utf8_unchecked(std::slice::from_raw_parts(name, name_len)),\n\
         \x20           std::slice::from_raw_parts(attr, attr_len),\n\
         \x20           std::slice::from_raw_parts(body, body_len),\n\
         \x20       )\n\
         \x20   };\n\
         \x20   // A panic is caught here, not let out of an `extern \"C\"` function\n\
         \x20   // (its message has been printed): the status says.\n\
         \x20   match std::panic::catch_unwind(|| expand(name, attr, body)) {\n\
         \x20       Ok(out) => {\n\
         \x20           sink(ctx, out.as_ptr(), out.len());\n\
         \x20           0\n\
         \x20       }\n\
         \x20       Err(_) => 1,\n\
         \x20   }\n}\n\n",
    );
    if with_main {
        s.push_str("fn main() {\n    let args: Vec<String> = std::env::args().collect();\n    if args[1] == \"--list\" {\n");
        for m in macros {
            let kind = match m.kind {
                ProcMacroKind::Derive => "CustomDerive",
                ProcMacroKind::FuncLike => "FuncLike",
                ProcMacroKind::Attr => "Attr",
            };
            s.push_str(&format!("        println!(\"{}\\t{kind}\");\n", m.name));
        }
        s.push_str(
            "        return;\n    }\n    let mut input = Vec::new();\n    std::io::stdin().read_to_end(&mut input).unwrap();\n\
             \x20   let len = u32::from_le_bytes([input[0], input[1], input[2], input[3]]) as usize;\n\
             \x20   let out = expand(&args[1], &input[4..4 + len], &input[4 + len..]);\n\
             \x20   std::fs::write(&args[2], out).unwrap();\n}\n",
        );
    }
    s
}

/// Tokens as a buffer of `proc_macro::__wire` for a host. A token's span
/// is `base` plus its place in `tokens` (so 1 or more: 0 is the call site).
/// With `map`, a host in this process also gets where each token is (its
/// file, as pointers to the name and text, and its bytes in it), so that
/// `Span::line`, `source_text` and the rest can say; place 0 is the bytes
/// the tokens cover.
pub fn to_wire(tokens: &[Token], base: u32, map: Option<&crate::source::SourceMap>) -> Vec<u8> {
    let close = mbe_delims(tokens);
    let mut recs: Vec<u32> = Vec::new();
    let mut text = String::new();
    let mut open: Vec<usize> = Vec::new();
    let mut leaf = |recs: &mut Vec<u32>, kind: u32, span: u32, s: &str| {
        recs.extend_from_slice(&[kind, span, text.len() as u32, s.len() as u32]);
        text.push_str(s);
    };
    // Whether token `i` has the next one right after it in the source.
    let glued = |i: usize| -> u32 { (tokens.get(i + 1).is_some_and(|n| tokens[i].touches(*n)) as u32) << 8 };
    let mut skip = 0usize;
    for (i, t) in tokens.iter().enumerate() {
        if skip > 0 {
            skip -= 1;
            continue;
        }
        let span = base + i as u32;
        let c = t.0.as_bytes()[0];
        if crate::expand::is_synthetic(*t) && t.0 == ":" && tokens.get(i + 1).is_some_and(|n| crate::expand::is_synthetic(*n) && n.0 == ":") && tokens.get(i + 2).is_some_and(|n| n.is_ident()) {
            leaf(&mut recs, 2 | glued(i + 2), span, "$crate");
            skip = 2;
            continue;
        }
        // A `$crate` a macro_rules body wrote is one identifier to a proc macro:
        // `crate` (this crate's), or `::name` (another's) as expansion made it.
        if crate::expand::is_synthetic(*t) && t.0 == "crate" {
            leaf(&mut recs, 2 | glued(i), span, "$crate");
            continue;
        }
        if matches!(c, b'(' | b'[' | b'{') && close[i] != usize::MAX {
            let code = match c {
                b'(' => 1,
                b'{' => 2,
                _ => 3,
            };
            recs.extend_from_slice(&[0 | glued(i), span, code, 0]);
            open.push(close[i]);
        } else if matches!(c, b')' | b']' | b'}') && open.last() == Some(&i) {
            open.pop();
            recs.extend_from_slice(&[1 | glued(i), span, 0, 0]);
        } else if t.is_lifetime() {
            recs.extend_from_slice(&[3 | 256, span, '\'' as u32, 1]);
            let name = &t.0[1..];
            match name.strip_prefix("r#") {
                Some(n) => leaf(&mut recs, 5 | glued(i), span, n),
                None => leaf(&mut recs, 2 | glued(i), span, name),
            }
        } else if t.is_literal() {
            leaf(&mut recs, 4 | glued(i), span, t.0);
        } else if t.is_ident() {
            match t.0.strip_prefix("r#") {
                Some(n) => leaf(&mut recs, 5 | glued(i), span, n),
                None => leaf(&mut recs, 2 | glued(i), span, t.0),
            }
        } else {
            // (A delimiter is not punctuation to a macro.)
            let joint = tokens.get(i + 1).is_some_and(|n| {
                n.is_punct() && !matches!(n.0, "(" | "[" | "{" | ")" | "]" | "}") && t.touches(*n)
            });
            recs.extend_from_slice(&[3 | glued(i), span, t.0.chars().next().unwrap() as u32, joint as u32]);
        }
    }
    let mut out = Vec::new();
    out.extend_from_slice(&((recs.len() / 4) as u32).to_le_bytes());
    out.extend_from_slice(&(text.len() as u32).to_le_bytes());
    for w in recs {
        out.extend_from_slice(&w.to_le_bytes());
    }
    out.extend_from_slice(text.as_bytes());
    if let Some(map) = map {
        let mut files: Vec<&crate::source::Source> = Vec::new();
        let mut places: Vec<[u32; 4]> = Vec::new();
        let mut file_of = |src: &crate::source::Source, files: &mut Vec<&crate::source::Source>| -> u32 {
            let found = files.iter().position(|f| std::ptr::eq(*f, src));
            found.unwrap_or_else(|| {
                files.push(unsafe { &*(src as *const crate::source::Source) });
                files.len() - 1
            }) as u32
        };
        for (i, t) in tokens.iter().enumerate() {
            if let Some(src) = map.find(t.0) {
                let f = file_of(src, &mut files);
                let lo = src.offset_of(t.0) as u32;
                places.push([base + i as u32, f, lo, lo + t.0.len() as u32]);
            }
        }
        // The call site: the bytes of the tokens, if they are in one file.
        if let (Some(first), Some(last)) = (places.first().copied(), places.last().copied())
            && first[1] == last[1]
        {
            places.push([0, first[1], first[2], last[3]]);
        }
        if !places.is_empty() {
            while out.len() % 4 != 0 {
                out.push(0);
            }
            out.extend_from_slice(&0x5350_4e31u32.to_le_bytes());
            out.extend_from_slice(&(files.len() as u32).to_le_bytes());
            out.extend_from_slice(&(places.len() as u32).to_le_bytes());
            for f in &files {
                for w in [f.name.as_ptr() as u64, f.name.len() as u64, f.text.as_ptr() as u64, f.text.len() as u64] {
                    out.extend_from_slice(&w.to_le_bytes());
                }
            }
            for p in places {
                for w in p {
                    out.extend_from_slice(&w.to_le_bytes());
                }
            }
        }
    }
    out
}

/// A host's output: source text, and for each token it lexes to, the span
/// the macro gave it (0 for the call site or a token it made).
pub struct Wire {
    pub text: String,
    pub spans: Vec<u32>,
    /// What the macro emitted (`Diagnostic::emit`).
    pub diagnostics: Vec<WireDiagnostic>,
}

/// A diagnostic from a macro: its level (0 error, 1 warning, 2 note, 3
/// help), message, the spans it points at, and its children.
pub struct WireDiagnostic {
    pub level: u32,
    pub message: String,
    pub spans: Vec<u32>,
    pub children: Vec<WireDiagnostic>,
}

/// The diagnostics after a buffer's text, if there are any.
fn read_diagnostics(bytes: &[u8], at: usize) -> Vec<WireDiagnostic> {
    let at = at.next_multiple_of(4);
    let word = |at: usize| bytes.get(at..at + 4).map(|w| u32::from_le_bytes([w[0], w[1], w[2], w[3]]));
    if word(at) != Some(0x4449_4147) {
        return Vec::new();
    }
    fn one(bytes: &[u8], p: &mut usize) -> Option<WireDiagnostic> {
        let word = |p: &mut usize| -> Option<u32> {
            let w = bytes.get(*p..*p + 4)?;
            *p += 4;
            Some(u32::from_le_bytes([w[0], w[1], w[2], w[3]]))
        };
        let level = word(p)?;
        let len = word(p)? as usize;
        let message = String::from_utf8_lossy(bytes.get(*p..*p + len)?).into_owned();
        *p = (*p + len).next_multiple_of(4);
        let n = word(p)? as usize;
        let mut spans = Vec::new();
        for _ in 0..n {
            spans.push(word(p)?);
        }
        let n = word(p)? as usize;
        let mut children = Vec::new();
        for _ in 0..n {
            children.push(one(bytes, p)?);
        }
        Some(WireDiagnostic { level, message, spans, children })
    }
    let mut p = at + 4;
    let n = word(p).unwrap_or(0) as usize;
    p += 4;
    let mut out = Vec::new();
    for _ in 0..n {
        match one(bytes, &mut p) {
            Some(d) => out.push(d),
            None => break,
        }
    }
    out
}

/// A buffer of `proc_macro::__wire` as text for the lexer, with the spans.
pub fn from_wire(bytes: &[u8]) -> Result<Wire, ErrorKind> {
    let bad = || ErrorKind::BadTokenTree("wire");
    let word = |at: usize| -> Result<u32, ErrorKind> {
        let w = bytes.get(at..at + 4).ok_or_else(bad)?;
        Ok(u32::from_le_bytes([w[0], w[1], w[2], w[3]]))
    };
    let n = word(0)? as usize;
    let text_at = 8 + n * 16;
    let name = |a: u32, b: u32| -> Result<&str, ErrorKind> {
        let start = text_at + a as usize;
        std::str::from_utf8(bytes.get(start..start + b as usize).ok_or_else(bad)?).map_err(|_| bad())
    };
    let mut out = String::new();
    let mut spans = Vec::new();
    let mut stack: Vec<u32> = Vec::new();
    let rec = |r: usize| -> Result<[u32; 4], ErrorKind> {
        let at = 8 + r * 16;
        Ok([word(at)?, word(at + 4)?, word(at + 8)?, word(at + 12)?])
    };
    let mut r = 0;
    while r < n {
        let [kind, span, a, b] = rec(r)?;
        let kind = kind & 0xff;
        match kind {
            0 => {
                stack.push(a);
                if a != 0 {
                    out.push_str(["", "(", "{", "["][a as usize % 4]);
                    out.push(' ');
                    spans.push(span);
                }
            }
            1 => {
                let code = stack.pop().ok_or_else(bad)?;
                if code != 0 {
                    out.push_str(["", ")", "}", "]"][code as usize % 4]);
                    out.push(' ');
                    spans.push(span);
                }
            }
            2 | 5 => {
                if kind == 5 {
                    out.push_str("r#");
                }
                out.push_str(name(a, b)?);
                out.push(' ');
                spans.push(span);
            }
            3 => {
                let ch = char::from_u32(a).unwrap_or('?');
                // A joint `'` before a name is a lifetime, one token.
                if ch == '\'' && b == 1 && r + 1 < n && matches!(rec(r + 1)?[0] & 0xff, 2 | 5) {
                    let [k2, span2, a2, b2] = rec(r + 1)?;
                    let k2 = k2 & 0xff;
                    out.push('\'');
                    if k2 == 5 {
                        out.push_str("r#");
                    }
                    out.push_str(name(a2, b2)?);
                    out.push(' ');
                    spans.push(span2);
                    r += 2;
                    continue;
                }
                out.push(ch);
                if b == 0 {
                    out.push(' ');
                }
                spans.push(span);
            }
            _ => {
                out.push_str(name(a, b)?);
                out.push(' ');
                spans.push(span);
            }
        }
        r += 1;
    }
    let text_len = word(4)? as usize;
    Ok(Wire { text: out.trim_end().to_string(), spans, diagnostics: read_diagnostics(bytes, text_at + text_len) })
}

/// Running a host built by Epitome.
pub struct Host;

impl Host {
    /// The macros the host at `exe` defines.
    pub fn list_macros(exe: &Path) -> Result<Vec<(String, ProcMacroKind)>, ErrorKind> {
        let out = Command::new(exe)
            .arg("--list")
            .output()
            .map_err(|e| ErrorKind::ProcMacroStart { path: exe.display().to_string(), error: e.to_string() })?;
        let text = String::from_utf8_lossy(&out.stdout);
        let mut list = Vec::new();
        for line in text.lines() {
            let Some((name, kind)) = line.split_once('\t') else { return Err(ErrorKind::ProcMacroBadMacro) };
            let kind = match kind {
                "CustomDerive" => ProcMacroKind::Derive,
                "FuncLike" => ProcMacroKind::FuncLike,
                _ => ProcMacroKind::Attr,
            };
            list.push((name.to_string(), kind));
        }
        Ok(list)
    }

    /// Runs macro `name` of the host at `exe` on `body` (and an attribute
    /// macro's arguments `attr`), and returns its output. Spans: `attr`'s
    /// tokens are numbered from 1, `body`'s after them.
    pub fn expand(exe: &Path, name: &str, body: &[Token], attr: Option<&[Token]>, dir: &Path) -> Result<Wire, ErrorKind> {
        let attr_wire = attr.map_or_else(|| to_wire(&[], 1, None), |a| to_wire(a, 1, None));
        let body_wire = to_wire(body, 1 + attr.map_or(0, |a| a.len()) as u32, None);
        let mut input = Vec::new();
        input.extend_from_slice(&(attr_wire.len() as u32).to_le_bytes());
        input.extend_from_slice(&attr_wire);
        input.extend_from_slice(&body_wire);
        static COUNTER: AtomicUsize = AtomicUsize::new(0);
        let result = std::env::temp_dir()
            .join(format!("epitome-pm-{}-{}", std::process::id(), COUNTER.fetch_add(1, Ordering::Relaxed)));
        let mut child = Command::new(exe)
            .arg(name)
            .arg(&result)
            .current_dir(dir)
            .stdin(Stdio::piped())
            .spawn()
            .map_err(|e| ErrorKind::ProcMacroStart { path: exe.display().to_string(), error: e.to_string() })?;
        let mut stdin = child.stdin.take().unwrap();
        let writer = std::thread::spawn(move || {
            let _ = stdin.write_all(&input);
        });
        let status = child.wait().map_err(|_| ErrorKind::ProcMacroStopped)?;
        let _ = writer.join();
        let bytes = std::fs::read(&result);
        let _ = std::fs::remove_file(&result);
        match (status.success(), bytes) {
            (true, Ok(bytes)) => from_wire(&bytes),
            _ => Err(ErrorKind::ProcMacroFailed(format!("the macro `{name}` failed ({status})"))),
        }
    }
}

/// Epitome's own `proc_macro` crate, which hosts are built against.
pub const PROC_MACRO_CRATE: &str = include_str!("../proc_macro/proc_macro.rs");

/// The files the crate's `mod`s are in (NFC, for `Ident`), next to it.
pub const PROC_MACRO_FILES: [(&str, &str); 2] =
    [("nfc.rs", include_str!("../proc_macro/nfc.rs")), ("nfc_tables.rs", include_str!("../proc_macro/nfc_tables.rs"))];

/// Writes the crate, `proc_macro.rs`, and its other files into `dir`.
pub fn write_proc_macro_crate(dir: &Path) -> Result<PathBuf, String> {
    let pm = dir.join("proc_macro.rs");
    std::fs::write(&pm, PROC_MACRO_CRATE).map_err(|e| e.to_string())?;
    for (name, text) in PROC_MACRO_FILES {
        std::fs::write(dir.join(name), text).map_err(|e| e.to_string())?;
    }
    Ok(pm)
}

/// The `.rs` files under `dir` (a few levels down, sorted), whose texts
/// make a macro crate's modules.
fn rs_files(dir: &Path, depth: u32, out: &mut Vec<PathBuf>) {
    let Ok(rd) = std::fs::read_dir(dir) else { return };
    let mut entries: Vec<PathBuf> = rd.filter_map(|e| e.ok().map(|e| e.path())).collect();
    entries.sort();
    for p in entries {
        if p.is_dir() && depth < 3 && out.len() < 200 {
            rs_files(&p, depth + 1, out);
        } else if p.extension().is_some_and(|e| e == "rs") {
            out.push(p);
        }
    }
}

/// Builds the proc-macro crate whose root file is `src` (named `name`, in
/// `edition`) into a host, by running `compiler` (an `epitome-rustc`) on
/// our `proc_macro` crate, the macro crate and a generated `main`, in
/// `cwd` (where rust-src is found from). The host is kept in a cache, named
/// by a hash of everything that went into it, so a crate unchanged since
/// last time is not built again.
/// The directory a host (executable or compiled for loading) made of the
/// compiler, our `proc_macro` crate and the macro crate's files is kept
/// in.
pub fn host_dir(src: &Path, name: &str, edition: &str) -> Result<PathBuf, String> {
    let compiler = std::env::current_exe().unwrap_or_else(|_| PathBuf::from("epitome-rustc"));
    host_dir_for(&compiler, src, name, edition)
}

fn host_dir_for(compiler: &Path, src: &Path, name: &str, edition: &str) -> Result<PathBuf, String> {
    // What the host is made of: the compiler, our crate, and the macro
    // crate's files.
    let mut key = Vec::new();
    key.extend_from_slice(PROC_MACRO_CRATE.as_bytes());
    for (_, text) in PROC_MACRO_FILES {
        key.extend_from_slice(text.as_bytes());
    }
    key.extend_from_slice(format!("\0{name}\0{edition}\0").as_bytes());
    if let Ok(m) = std::fs::metadata(compiler) {
        let age = m.modified().ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map_or(0, |d| d.as_nanos());
        key.extend_from_slice(format!("{}:{age}\0", m.len()).as_bytes());
    }
    let mut files = Vec::new();
    rs_files(src.parent().unwrap_or(Path::new(".")), 0, &mut files);
    if !files.iter().any(|f| f == src) {
        files.push(src.to_path_buf());
    }
    for f in &files {
        key.extend_from_slice(f.to_string_lossy().as_bytes());
        key.extend_from_slice(&std::fs::read(f).unwrap_or_default());
    }
    let dir = std::env::temp_dir().join("epitome-hosts").join(format!("{:016x}", crate::hash::fnv(&key)));
    std::fs::create_dir_all(&dir).map_err(|e| format!("cannot make `{}`: {e}", dir.display()))?;
    Ok(dir)
}

pub fn build_host(compiler: &Path, src: &Path, name: &str, edition: &str, cwd: Option<&Path>) -> Result<PathBuf, String> {
    let text = std::fs::read_to_string(src).map_err(|e| format!("cannot read `{}`: {e}", src.display()))?;
    let macros = scan_macros(&text);
    if macros.is_empty() {
        return Err(format!("`{}` defines no procedural macros", src.display()));
    }
    let dir = host_dir_for(compiler, src, name, edition)?;
    let exe = dir.join("host");
    if exe.exists() {
        return Ok(exe);
    }
    std::fs::create_dir_all(&dir).map_err(|e| format!("cannot make `{}`: {e}", dir.display()))?;
    let pm = write_proc_macro_crate(&dir)?;
    let main = dir.join("host_main.rs");
    std::fs::write(&main, host_source(name, &macros, edition)).map_err(|e| e.to_string())?;
    // Built under another name and renamed, so that a host seen is a whole one.
    let tmp = dir.join(format!("host.{}.tmp", std::process::id()));
    let mut cmd = Command::new(compiler);
    if let Some(c) = cwd {
        cmd.current_dir(c);
    }
    let out = cmd
        .args(["--std", "--edition", "2024", "--crate-edition"])
        .arg(format!("{name}={edition}"))
        .arg(&pm)
        .args(["--crate-name", name])
        .arg(src)
        .arg(&main)
        .arg("-o")
        .arg(&tmp)
        .output()
        .map_err(|e| format!("cannot run `{}`: {e}", compiler.display()))?;
    if !out.status.success() {
        let _ = std::fs::remove_file(&tmp);
        return Err(format!("building the host of `{}` failed:\n{}", src.display(), String::from_utf8_lossy(&out.stderr).trim()));
    }
    std::fs::rename(&tmp, &exe).map_err(|e| e.to_string())?;
    Ok(exe)
}

/// A flat token tree being built.
#[derive(Default)]
struct Flat {
    subtree: Vec<u32>,
    literal: Vec<u32>,
    punct: Vec<u32>,
    ident: Vec<u32>,
    token_tree: Vec<u32>,
    text: Vec<String>,
    texts: FastMap<String, u32>,
}

impl Flat {
    fn text(&mut self, s: &str) -> u32 {
        if let Some(&i) = self.texts.get(s) {
            return i;
        }
        let i = self.text.len() as u32;
        self.text.push(s.to_string());
        self.texts.insert(s.to_string(), i);
        i
    }

    fn json(self) -> Json {
        obj(vec![
            ("subtree", nums(&self.subtree)),
            ("literal", nums(&self.literal)),
            ("punct", nums(&self.punct)),
            ("ident", nums(&self.ident)),
            ("token_tree", nums(&self.token_tree)),
            ("text", Json::Array(self.text.into_iter().map(Json::String).collect())),
        ])
    }
}

/// A literal's kind code, contents and suffix, from its text.
fn literal_parts(t: &str) -> (u32, &str, Option<&str>) {
    let b = t.as_bytes();
    // Quoted forms: the prefix, `r` and `#`s, then the quote.
    let (prefix_len, raw) = match b {
        [b'b' | b'c', b'r', ..] => (2, true),
        [b'r', ..] => (1, true),
        [b'b' | b'c', b'"' | b'\'', ..] => (1, false),
        _ => (0, false),
    };
    if matches!(b.get(prefix_len), Some(b'"' | b'\'' | b'#')) || raw {
        let hashes = t[prefix_len..].bytes().take_while(|&c| c == b'#').count();
        let open = prefix_len + hashes;
        let quote = b[open];
        let close = if quote == b'"' {
            let pat: String = std::iter::once('"').chain(std::iter::repeat_n('#', hashes)).collect();
            if raw {
                t[open + 1..].find(&pat).map_or(t.len(), |k| open + 1 + k)
            } else {
                // The closing quote: the last `"` (the suffix has none).
                t.rfind('"').unwrap_or(t.len())
            }
        } else {
            t.rfind('\'').unwrap_or(t.len())
        };
        let content = &t[open + 1..close];
        let after = (close + 1 + if raw { hashes } else { 0 }).min(t.len());
        let suffix = (after < t.len()).then(|| &t[after..]);
        let kind = match (&t[..prefix_len], quote, raw) {
            ("", b'\'', _) => 2,
            ("b", b'\'', _) => 1,
            ("", _, false) => 5,
            ("r", _, true) => 6 | (hashes as u32) << 8,
            ("b", _, false) => 7,
            ("br", _, true) => 8 | (hashes as u32) << 8,
            ("c", _, false) => 9,
            (_, _, _) => 10 | (hashes as u32) << 8,
        };
        return (kind, content, suffix);
    }
    // A number: the digits, then any suffix.
    let radix_prefix = t.len() > 1 && b[0] == b'0' && matches!(b[1], b'x' | b'o' | b'b');
    let end = if radix_prefix {
        const SUFFIXES: [&str; 12] =
            ["i8", "i16", "i32", "i64", "i128", "isize", "u8", "u16", "u32", "u64", "u128", "usize"];
        SUFFIXES.iter().find(|s| t.ends_with(*s)).map_or(t.len(), |s| t.len() - s.len())
    } else {
        let mut i = 0;
        while i < b.len() && (b[i].is_ascii_digit() || b[i] == b'_') {
            i += 1;
        }
        if i < b.len() && b[i] == b'.' {
            i += 1;
            while i < b.len() && (b[i].is_ascii_digit() || b[i] == b'_') {
                i += 1;
            }
        }
        if i < b.len() && matches!(b[i], b'e' | b'E') {
            let mut j = i + 1;
            if j < b.len() && matches!(b[j], b'+' | b'-') {
                j += 1;
            }
            if j < b.len() && b[j].is_ascii_digit() {
                i = j;
                while i < b.len() && (b[i].is_ascii_digit() || b[i] == b'_') {
                    i += 1;
                }
            }
        }
        i
    };
    let digits = &t[..end];
    let suffix = (end < t.len()).then(|| &t[end..]);
    let float = !radix_prefix && (digits.contains('.') || digits.contains(['e', 'E']))
        || matches!(suffix, Some("f32" | "f64" | "f16" | "f128"));
    (if float { 4 } else { 3 }, digits, suffix)
}

/// A literal's text from its kind code, contents and suffix.
fn literal_text(kind: u32, content: &str, suffix: &str) -> String {
    let hashes = "#".repeat((kind >> 8) as usize);
    let body = match kind & 0xff {
        0 | 3 | 4 => content.to_string(),
        1 => format!("b'{content}'"),
        2 => format!("'{content}'"),
        5 => format!("\"{content}\""),
        6 => format!("r{hashes}\"{content}\"{hashes}"),
        7 => format!("b\"{content}\""),
        8 => format!("br{hashes}\"{content}\"{hashes}"),
        9 => format!("c\"{content}\""),
        _ => format!("cr{hashes}\"{content}\"{hashes}"),
    };
    body + suffix
}

/// Our tokens as a flat token tree. Spans are token indices (the whole
/// input's span is the token count).
fn to_flat(tokens: &[Token]) -> Json {
    let close = mbe_delims(tokens);
    let mut f = Flat::default();
    // Groups are numbered and laid out breadth first: each group's members
    // follow those of the groups numbered before it.
    let mut queue: Vec<(usize, usize, u32, u32)> = vec![(0, tokens.len(), 0, tokens.len() as u32)];
    f.subtree.extend([tokens.len() as u32, tokens.len() as u32, 0, 0, 0]);
    let mut q = 0;
    while q < queue.len() {
        let (start, end, delim, open_span) = queue[q];
        let _ = (delim, open_span);
        let first = f.token_tree.len() as u32;
        let mut i = start;
        while i < end {
            let t = tokens[i];
            let span = i as u32;
            let c = t.0.as_bytes()[0];
            if matches!(c, b'(' | b'[' | b'{') && close[i] != usize::MAX {
                let index = (f.subtree.len() / 5) as u32;
                let kind = match c {
                    b'(' => 1,
                    b'{' => 2,
                    _ => 3,
                };
                f.subtree.extend([span, close[i] as u32, kind, 0, 0]);
                f.token_tree.push(index << 2);
                queue.push((i + 1, close[i], kind, span));
                i = close[i] + 1;
                continue;
            }
            if t.is_lifetime() {
                let p = (f.punct.len() / 3) as u32;
                f.punct.extend([span, '\'' as u32, 1]);
                f.token_tree.push(p << 2 | 2);
                let name = &t.0[1..];
                let (raw, name) = match name.strip_prefix("r#") {
                    Some(n) => (1, n),
                    None => (0, name),
                };
                let x = (f.ident.len() / 3) as u32;
                let text = f.text(name);
                f.ident.extend([span, text, raw]);
                f.token_tree.push(x << 2 | 3);
            } else if t.is_literal() {
                let (kind, content, suffix) = literal_parts(t.0);
                let l = (f.literal.len() / 4) as u32;
                let text = f.text(content);
                let suffix = suffix.map_or(u32::MAX, |s| f.text(s));
                f.literal.extend([span, text, kind, suffix]);
                f.token_tree.push(l << 2 | 1);
            } else if t.is_ident() {
                let (raw, name) = match t.0.strip_prefix("r#") {
                    Some(n) => (1, n),
                    None => (0, t.0),
                };
                let x = (f.ident.len() / 3) as u32;
                let text = f.text(name);
                f.ident.extend([span, text, raw]);
                f.token_tree.push(x << 2 | 3);
            } else {
                // (A delimiter is not punctuation to a macro.)
                let joint = tokens.get(i + 1).is_some_and(|n| i + 1 < end && n.is_punct() && !matches!(n.0, "(" | "[" | "{") && t.touches(*n));
                let p = (f.punct.len() / 3) as u32;
                f.punct.extend([span, t.0.chars().next().unwrap() as u32, joint as u32]);
                f.token_tree.push(p << 2 | 2);
            }
            i += 1;
        }
        let last = f.token_tree.len() as u32;
        let at = q * 5;
        f.subtree[at + 3] = first;
        f.subtree[at + 4] = last;
        q += 1;
    }
    f.json()
}

/// A flat token tree as source text: tokens separated by spaces, except
/// after a joint punctuation character.
fn from_flat(tree: &Json) -> Result<String, ErrorKind> {
    let get = |k: &'static str| tree.get(k).and_then(Json::as_u32s).ok_or(ErrorKind::BadTokenTree(k));
    let subtree = get("subtree")?;
    let literal = get("literal")?;
    let punct = get("punct")?;
    let ident = get("ident")?;
    let token_tree = get("token_tree")?;
    let text: Vec<&str> = tree
        .get("text")
        .and_then(Json::as_array)
        .ok_or(ErrorKind::BadTokenTree("text"))?
        .iter()
        .map(|t| t.as_str().unwrap_or(""))
        .collect();
    let txt = |i: u32| text.get(i as usize).copied().unwrap_or("");
    let mut out = String::new();
    #[allow(clippy::type_complexity)]
    fn group(
        s: usize,
        out: &mut String,
        subtree: &[u32],
        token_tree: &[u32],
        f: &dyn Fn(u32, &mut String, &dyn Fn(usize, &mut String)),
    ) {
        let (kind, first, end) = (subtree[s * 5 + 2], subtree[s * 5 + 3], subtree[s * 5 + 4]);
        let (open, close) = match kind {
            1 => ("(", ")"),
            2 => ("{", "}"),
            3 => ("[", "]"),
            _ => ("", ""),
        };
        out.push_str(open);
        for &m in &token_tree[first as usize..end as usize] {
            f(m, out, &|sub, out| group(sub, out, subtree, token_tree, f));
        }
        out.push_str(close);
        out.push(' ');
    }
    let member = |m: u32, out: &mut String, sub: &dyn Fn(usize, &mut String)| {
        let i = (m >> 2) as usize;
        match m & 3 {
            0 => sub(i, out),
            1 => {
                let (content, kind, suffix) = (literal[i * 4 + 1], literal[i * 4 + 2], literal[i * 4 + 3]);
                let suffix = if suffix == u32::MAX { "" } else { txt(suffix) };
                out.push_str(&literal_text(kind, txt(content), suffix));
                out.push(' ');
            }
            2 => {
                out.push(char::from_u32(punct[i * 3 + 1]).unwrap_or('?'));
                if punct[i * 3 + 2] == 0 {
                    out.push(' ');
                }
            }
            _ => {
                if ident[i * 3 + 2] != 0 {
                    out.push_str("r#");
                }
                out.push_str(txt(ident[i * 3 + 1]));
                out.push(' ');
            }
        }
    };
    if subtree.len() < 5 {
        return Err(ErrorKind::BadTokenTree("root"));
    }
    group(0, &mut out, &subtree, &token_tree, &member);
    Ok(out.trim_end().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lexer::lex;

    #[test]
    fn literals() {
        assert_eq!(literal_parts("1u8"), (3, "1", Some("u8")));
        assert_eq!(literal_parts("1.5e3f32"), (4, "1.5e3", Some("f32")));
        assert_eq!(literal_parts("0xffu64"), (3, "0xff", Some("u64")));
        assert_eq!(literal_parts("0x1e5"), (3, "0x1e5", None));
        assert_eq!(literal_parts("'a'"), (2, "a", None));
        assert_eq!(literal_parts("b'\\n'"), (1, "\\n", None));
        assert_eq!(literal_parts("\"a\\\"b\"suf"), (5, "a\\\"b", Some("suf")));
        assert_eq!(literal_parts("r##\"a\"#b\"##"), (6 | 2 << 8, "a\"#b", None));
        assert_eq!(literal_parts("br\"x\""), (8, "x", None));
        assert_eq!(literal_parts("c\"x\""), (9, "x", None));
        for t in ["1u8", "1.5e3f32", "0xffu64", "'a'", "b'\\n'", "\"a\\\"b\"suf", "r##\"a\"#b\"##", "cr#\"x\"#"] {
            let (k, c, s) = literal_parts(t);
            assert_eq!(literal_text(k, c, s.unwrap_or("")), t);
        }
    }

    #[test]
    fn wire_round_trip_keeps_spans() {
        let src = "impl X for Y { fn f(&'a self) -> [u8; 2] { a >> b'x' + 1.0 } } r#match 'r#b";
        let toks = lex(src).unwrap();
        let wire = from_wire(&to_wire(&toks, 5, None)).unwrap();
        let again: Vec<&str> = lex(&wire.text).unwrap().into_iter().map(|t| t.0).collect();
        let orig: Vec<&str> = toks.iter().map(|t| t.0).collect();
        assert_eq!(again, orig);
        // Each token is numbered from the base, in order.
        let want: Vec<u32> = (5..5 + toks.len() as u32).collect();
        assert_eq!(wire.spans, want);
        // `>>` is joint, so it prints as one run.
        assert!(wire.text.contains(">> ") || wire.text.contains(">>b"), "{}", wire.text);
    }

    #[test]
    fn flat_round_trip() {
        let src = "impl X for Y { fn f(&'a self) -> [u8; 2] { a => b'x' + 1.0 } } r#match";
        let toks = lex(src).unwrap();
        let flat = to_flat(&toks);
        let back = from_flat(&flat).unwrap();
        let again: Vec<&str> = lex(&back).unwrap().into_iter().map(|t| t.0).collect();
        let orig: Vec<&str> = toks.iter().map(|t| t.0).collect();
        assert_eq!(again, orig);
        assert!(back.contains("=>"), "{back}");
    }
}
