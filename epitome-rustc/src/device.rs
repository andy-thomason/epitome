//! Code for other machines in the same program. A function marked
//! `#[epitome::target("riscv64")]` (a kernel) is compiled for that machine,
//! with everything it calls, in a pass of its own over the same source:
//! `core` and `alloc` from rust-src with the machine's `cfg`, then the
//! program's crate again. Monomorphisation starts from the kernels, so
//! code only the host uses (`std`'s, `println!`) is never type checked or
//! lowered there, and may name what the machine does not have.
//!
//! A kernel is named by its path on both sides (`kernel_symbol`), and is
//! external in the machine's module.
//!
//! A kernel for `gfx950` (an AMD MI355X) is not compiled: it is an `asm!` (its parameters
//! its operands), whose text is assembled with the machine's description (`gfx950_image`), and the host launches it on
//! the emulator, `libepitome_emu_launch`, which the program is linked with.

use crate::ast::{Ast, Kind, NodeId};
use crate::cfg::CfgSet;
use crate::lexer::Edition;
use crate::lower::{Lowered, Target};
use crate::mono::Item;
use crate::resolve::{DefId, DefKind, Resolver};
use crate::session::{CrateRoot, Options, ParsedCrate, Session};
use std::path::Path;

/// A machine kernels may be compiled for.
#[derive(Clone, Debug)]
pub struct Machine {
    /// Its name in `#[epitome::target(..)]`.
    pub name: &'static str,
    pub cfg: CfgSet,
    pub target: Target,
}

/// The machine called `name`, if there is one.
pub fn machine(name: &str) -> Option<Machine> {
    match name {
        "riscv64" => Some(Machine { name: "riscv64", cfg: CfgSet::riscv64_none(), target: Target::riscv64_none() }),
        _ => None,
    }
}

/// The machine `#[epitome::target("name")]` on item `node` names.
pub fn kernel_target(ast: &Ast, node: NodeId) -> Option<String> {
    let (_, a) = crate::session::attributes(ast, node).find(|(n, _)| n == "epitome::target")?;
    let tt = ast.child(a, Kind::TokenTree)?;
    let lit = ast.tokens_of(tt).iter().find(|t| t.0.starts_with('"'))?;
    Some(crate::cfg::string_value(lit.0).to_string())
}

/// A kernel's symbol, from its path (`prog::add` is `kernel.prog.add`).
pub fn kernel_symbol(path: &str) -> String {
    let safe: String = path.chars().map(|c| if c.is_ascii_alphanumeric() || c == '_' { c } else { '.' }).collect();
    format!("kernel.{}", safe.replace("..", "."))
}

/// `__epitome_launch` (a `#[no_mangle]` function), where a crate of the
/// session defines it: what a host's call of a kernel calls.
pub fn launch_hook(r: &Resolver, crates: &[ParsedCrate]) -> Option<DefId> {
    (0..r.defs.len() as u32).map(DefId).find(|&d| {
        let def = &r.defs[d.0 as usize];
        def.name == "__epitome_launch"
            && def.kind == DefKind::Fn
            && crate::session::has_attribute(&crates[def.krate as usize].files[def.file as usize].ast, def.node, "no_mangle")
    })
}

/// The kernels of crate `k`, with the machine each is for.
pub fn kernels(r: &Resolver, crates: &[ParsedCrate], k: u32) -> Vec<(DefId, String)> {
    (0..r.defs.len() as u32)
        .map(DefId)
        .filter_map(|d| {
            let def = &r.defs[d.0 as usize];
            if def.krate != k || !matches!(def.kind, DefKind::Fn) {
                return None;
            }
            let ast = &crates[def.krate as usize].files[def.file as usize].ast;
            kernel_target(ast, def.node).map(|t| (d, t))
        })
        .collect()
}

/// Compiles the kernels of the crate whose root is `program` for
/// `machine`: lowered into one module, `core`'s and `alloc`'s functions at
/// optimisation level 2 and the program's at `level`. An error if a kernel
/// or what it calls in the program's crate cannot be lowered.
pub fn compile(program: &Path, name: &str, edition: Edition, machine: &Machine, threads: usize, level: &str) -> Result<Lowered, String> {
    let library = crate::sysroot::rust_src().ok_or("no rust-src: `rustup component add rust-src`")?;
    let session = Session::new(Options { threads, cfg: Some(machine.cfg.clone()), ..Default::default() });
    let roots = vec![
        crate::sysroot::library_crate(&library, "core"),
        crate::sysroot::library_crate(&library, "alloc"),
        CrateRoot::new(name, program).edition(edition),
    ];
    let mut crates = session.parse_crates(roots);
    if let Some(c) = crates.iter().find(|c| c.files.is_empty()) {
        let errors: Vec<String> = c.errors.iter().map(|e| e.render_in(&session.sources)).collect();
        return Err(format!("for {}: {}", machine.name, errors.join("")));
    }
    session.expand(&mut crates);
    let r = session.resolve(&crates);
    let tcx = session.collect_types(&crates, &r);
    let index = crate::typeck::Index::new(&tcx, &r);
    let mut res = crate::typeck::TypeckResults::empty(&crates);
    let k = crates.len() as u32 - 1;
    let empty = tcx.list(Vec::new());
    let roots: Vec<Item> = kernels(&r, &crates, k).into_iter().filter(|(_, t)| t == machine.name).map(|(d, _)| Item::Fn(d, empty)).collect();
    if roots.is_empty() {
        return Err(format!("no kernels for {}", machine.name));
    }
    let mono = session.collect_mono_items_lazily(&crates, &r, &tcx, &index, &mut res, roots);
    let mut lowered = session.lower(&crates, &r, &tcx, &index, &res, &mono, machine.target);
    let own: Vec<String> = lowered
        .failures
        .iter()
        .filter(|f| match f.item {
            Item::Fn(d, _) | Item::Closure(_, d, _) | Item::Static(d) | Item::Const(d, _) => r.defs[d.0 as usize].krate == k,
            _ => false,
        })
        .map(|f| format!("could not lower {} for {}: {}", f.name, machine.name, f.why))
        .collect();
    if !own.is_empty() {
        return Err(own.join("\n"));
    }
    lowered.set_opt_levels(&r, |c| Some(if c == k { level.to_string() } else { "2".to_string() }));
    Ok(lowered)
}

/// The image of a program's `#[epitome::target("gfx950")]` kernels. A gfx950 kernel is
/// written as an `asm!`: its templates, joined by newlines, are
/// the kernel's code, assembled with the machine's description; the kernel's arguments
/// are in the kernel argument segment `s[4:5]` points to, one 8-byte word each (three for
/// a slice: its address in the machine's memory, its length, its element size), and
/// `v0` holds the lane's number. The kernels are laid out one after another, each at an
/// address of 256 bytes' alignment, and named by `kernel_symbol`.
pub fn gfx950_image(
    r: &Resolver,
    tcx: &crate::ty::TyCtxt,
    crates: &[ParsedCrate],
    k: u32,
) -> Result<epitome_codegen::flat::FlatImage, String> {
    use epitome_codegen::{abi::Syntax, assembler::Assembler, object::SectionKind, target::Target};
    let target = Target::gfx950();
    const BASE: u64 = 0x1_0000;
    let mut bytes = Vec::new();
    let mut symbols = Vec::new();
    for (d, machine) in kernels(r, crates, k) {
        if machine != "gfx950" {
            continue;
        }
        let def = &r.defs[d.0 as usize];
        let ast = &crates[def.krate as usize].files[def.file as usize].ast;
        let path = crate::mono::item_path(r, tcx, d);
        let text = kernel_asm(ast, def.node).map_err(|e| format!("kernel {path}: {e}"))?;
        let asm = Assembler::new(&target).assemble(&format!("{text}\n"), Some(Syntax::Elf)).map_err(|e| format!("kernel {path}: {e}\n{text}"))?;
        let code = asm
            .object
            .sections
            .iter()
            .find(|s| s.kind == SectionKind::Text)
            .map(|s| s.data.clone())
            .ok_or_else(|| format!("kernel {path}: no code"))?;
        while !bytes.len().is_multiple_of(256) {
            bytes.push(0);
        }
        symbols.push((kernel_symbol(&path), BASE + bytes.len() as u64));
        bytes.extend(code);
    }
    Ok(epitome_codegen::flat::FlatImage { base: BASE, bytes, symbols })
}

/// The text of the one `asm!` in function `node`'s body, with its operands bound: its
/// templates joined by newlines, after a prologue that loads each `in` operand from the
/// kernel argument segment into scalar registers (from `s16` up: `s0` to `s15` are the
/// kernel's own, but for `s[4:5]`, the segment's address, and `s6` to `s8`, the block's id). An operand is `in(sgpr32)` or
/// `in(sgpr64)` of a parameter (`n`; of a slice `p.as_ptr()`, `p.as_mut_ptr()`, its address
/// in the machine's memory, or `p.len()`; of a `u64` parameter, a device buffer's address, `DeviceBuf::addr`), or `const` of an integer; the template names it
/// as `{}`, `{0}` or `{name}`. The launch's own values are `{block_id_x}` (and `_y`, `_z`:
/// registers `s6` to `s8`) and `{grid_dim_x}` (the grid's size in blocks) and `{block_dim_x}` (a
/// block's in threads), each loaded into a register of its own.
fn kernel_asm(ast: &Ast, node: NodeId) -> Result<String, String> {
    fn find(ast: &Ast, n: NodeId, out: &mut Vec<NodeId>) {
        for &c in ast.children(n) {
            if ast.kind(c) == Kind::MacroCall {
                let name = ast.children(ast.children(c)[0]).iter().rev().find(|&&s| ast.kind(s) == Kind::Segment).map_or("", |&s| ast.token(s).0);
                if name == "asm" {
                    out.push(c);
                    continue;
                }
            }
            find(ast, c, out);
        }
    }
    let mut calls = Vec::new();
    find(ast, node, &mut calls);
    let [call] = calls[..] else {
        return Err(format!("a gfx950 kernel is one `asm!`, and this has {}", calls.len()));
    };
    let kids = ast.children(call);
    let tokens = ast.tokens_of(kids[1]);
    let inner = tokens.get(1..tokens.len().saturating_sub(1)).ok_or("`asm!` without arguments")?;
    let asm = crate::expand::asm::parse(inner).ok_or("`asm!` arguments not understood")?;
    let nt = asm.templates.len();
    let templates = kids.get(2..2 + nt).ok_or("`asm!` whose templates expansion did not parse")?;
    let mut lines = Vec::new();
    for &t in templates {
        let bytes = crate::lower::parse_str(ast.token(t).0).ok_or("an `asm!` template that is not a string")?;
        lines.push(String::from_utf8(bytes).map_err(|_| "an `asm!` template not UTF-8")?);
    }
    let body = lines.join("\n");

    // The parameters: each a word of the kernel argument segment, a slice three.
    let mut params: Vec<(String, u64, bool)> = Vec::new();
    let mut word = 0u64;
    if let Some(ps) = ast.child(node, Kind::Params) {
        for &p in ast.children(ps) {
            if ast.kind(p) != Kind::Param {
                continue;
            }
            let toks: Vec<&str> = ast.tokens_of(p).iter().map(|t| t.0).collect();
            let colon = toks.iter().position(|&t| t == ":").ok_or("a parameter without a type")?;
            let name = toks[..colon].iter().rev().find(|t| **t != "mut").ok_or("a parameter without a name")?;
            let ty = &toks[colon + 1..];
            let slice = ty.first() == Some(&"&") && (ty.contains(&"[") || ty.contains(&"str"));
            params.push((name.to_string(), word, slice));
            word += if slice { 3 } else { 1 };
        }
    }
    let param = |n: &str| params.iter().find(|p| p.0 == n).ok_or(format!("`{n}` is not a parameter of the kernel"));

    // Each operand: what the template puts for it, and what loads it.
    let mut prologue = Vec::new();
    let mut shown: Vec<String> = Vec::new();
    let mut next = 16u32;
    for op in &asm.operands {
        let expr: String = op.exprs.first().copied().flatten().map(|t| t.iter().map(|t| t.0).collect()).unwrap_or_default();
        match op.dir {
            crate::expand::asm::Dir::Const => {
                shown.push(expr);
            }
            crate::expand::asm::Dir::In => {
                let class: String = op.spec.iter().map(|t| t.0).collect();
                let wide = match class.as_str() {
                    "sgpr64" => true,
                    "sgpr32" => false,
                    _ => return Err(format!("operand class `{class}`: only `sgpr32` and `sgpr64` so far")),
                };
                let (name, member) = match expr.split_once('.') {
                    Some((n, m)) => (n.to_string(), Some(m.to_string())),
                    None => (expr.clone(), None),
                };
                let (_, w, slice) = param(&name)?.clone();
                let at = match (slice, member.as_deref()) {
                    (false, None) => w,
                    (true, Some("as_ptr()" | "as_mut_ptr()")) => w,
                    (true, Some("len()")) => w + 1,
                    (true, None) => return Err(format!("`{name}` is a slice: say `{name}.as_ptr()`, `{name}.as_mut_ptr()` or `{name}.len()`")),
                    (_, Some(m)) => return Err(format!("operand `{expr}`: `.{m}` is not understood")),
                };
                if wide {
                    next = next.next_multiple_of(2);
                    prologue.push(format!("s_load_dwordx2 s[{}:{}], s[4:5], {:#x}", next, next + 1, 8 * at));
                    shown.push(format!("s[{}:{}]", next, next + 1));
                    next += 2;
                } else {
                    prologue.push(format!("s_load_dword s{next}, s[4:5], {:#x}", 8 * at));
                    shown.push(format!("s{next}"));
                    next += 1;
                }
                if next > 100 {
                    return Err("operands need more than the scalar registers there are".into());
                }
            }
            _ => return Err("only `in` and `const` operands in a gfx950 kernel so far".into()),
        }
    }
    // The template's `{}`, `{0}`, `{name}`.
    let mut out = String::new();
    let (mut chars, mut implicit) = (body.chars().peekable(), 0usize);
    let mut hidden: std::collections::HashMap<String, String> = std::collections::HashMap::new();
    while let Some(c) = chars.next() {
        match c {
            '{' if chars.peek() == Some(&'{') => {
                chars.next();
                out.push('{');
            }
            '}' if chars.peek() == Some(&'}') => {
                chars.next();
                out.push('}');
            }
            '{' => {
                let mut key = String::new();
                for c in chars.by_ref() {
                    if c == '}' {
                        break;
                    }
                    key.push(c);
                }
                let key = key.split(':').next().unwrap_or("").trim().to_string();
                let i = if key.is_empty() {
                    implicit += 1;
                    implicit - 1
                } else if let Ok(i) = key.parse::<usize>() {
                    i
                } else if let Some(i) = asm.operands.iter().position(|o| o.name == Some(key.as_str())) {
                    i
                } else {
                    // The launch's own values: the block's id is in `s6` to `s8` as the wave starts;
                    // the grid's and block's sizes are the words after the arguments in the segment.
                    let at = |c: &str| ["x", "y", "z"].iter().position(|d| *d == c);
                    let text = match key.rsplit_once('_') {
                        Some(("block_id", c)) if at(c).is_some() => format!("s{}", 6 + at(c).unwrap()),
                        Some((k @ ("grid_dim" | "block_dim"), c)) if at(c).is_some() => {
                            let w = word + if k == "grid_dim" { 0 } else { 3 } + at(c).unwrap() as u64;
                            match hidden.get(&key) {
                                Some(r) => r.clone(),
                                None => {
                                    let r = format!("s{next}");
                                    prologue.push(format!("s_load_dword {r}, s[4:5], {:#x}", 8 * w));
                                    next += 1;
                                    hidden.insert(key.clone(), r.clone());
                                    r
                                }
                            }
                        }
                        _ => return Err(format!("`{{{key}}}` names no operand (the launch's own are block_id_x/y/z, grid_dim_x/y/z and block_dim_x/y/z)")),
                    };
                    out.push_str(&text);
                    continue;
                };
                out.push_str(shown.get(i).ok_or(format!("`{{{key}}}`: there is no such operand"))?);
            }
            c => out.push(c),
        }
    }
    if prologue.is_empty() {
        return Ok(out);
    }
    prologue.push("s_waitcnt 112".to_string());
    Ok(format!("{}\n{out}", prologue.join("\n")))
}
