//! Whether patterns cover every value: a `match`'s arms (E0004), and the
//! patterns that must not fail, of `let`, `for` and parameters (E0005).

use std::collections::BTreeSet;

use super::TypeckResults;
use crate::ast::{Ast, Kind, NodeId};
use crate::borrowck::Diagnostic;
use crate::error::ErrorKind;
use crate::hash::FastSet;
use crate::lower::{parse_char, parse_int, parse_str};
use crate::resolve::{DefId, DefKind, Res, Resolver};
use crate::session::{ParsedCrate, Session, has_attribute};
use crate::ty::{AdtKind, Const, IntTy, Ty, TyCtxt, TyKind, UintTy};

/// What a pattern matches.
#[derive(Debug)]
enum Pat {
    Wild,
    Or(Vec<Pat>),
    /// The one constructor of a tuple, struct or reference.
    Single(Vec<Pat>),
    /// A variant of an enum, of those that must be covered.
    Variant { v: u32, need: std::sync::Arc<Vec<(u32, usize)>>, open: bool, fields: Vec<Pat> },
    /// Integers (and `bool`, `char`), with signed ones offset: those from
    /// `lo` to `hi`, of a type whose values are `domain`.
    Range { lo: u128, hi: u128, domain: &'static [(u128, u128)] },
    Str(Vec<u8>),
    /// An array (of that length) or slice.
    Slice { len: Option<usize>, pre: Vec<Pat>, rest: bool, suf: Vec<Pat> },
}

static WILD: Pat = Pat::Wild;

const BOOL: &[(u128, u128)] = &[(0, 1)];
const CHAR: &[(u128, u128)] = &[(0, 0xD7FF), (0xE000, 0x10FFFF)];

const fn signed(bits: u32) -> (u128, u128) {
    let half = 1u128 << (bits - 1);
    let mid = 1u128 << 127;
    (mid - half, mid + (half - 1))
}

fn domain(kind: TyKind) -> Option<&'static [(u128, u128)]> {
    Some(match kind {
        TyKind::Bool => BOOL,
        TyKind::Char => CHAR,
        TyKind::Uint(u) => match u {
            UintTy::U8 => &[(0, u8::MAX as u128)],
            UintTy::U16 => &[(0, u16::MAX as u128)],
            UintTy::U32 => &[(0, u32::MAX as u128)],
            UintTy::U64 => &[(0, u64::MAX as u128)],
            // (No ranges are ever all of a `usize`.)
            UintTy::U128 | UintTy::Usize => &[(0, u128::MAX)],
        },
        TyKind::Int(i) => match i {
            IntTy::I8 => const { &[signed(8)] },
            IntTy::I16 => const { &[signed(16)] },
            IntTy::I32 => const { &[signed(32)] },
            IntTy::I64 => const { &[signed(64)] },
            IntTy::I128 | IntTy::Isize => &[(0, u128::MAX)],
        },
        _ => return None,
    })
}

/// Whether rows cover every value of `width` columns. `budget` bounds the
/// work.
fn missing(rows: &[Vec<&Pat>], width: usize, budget: &mut u32) -> Option<bool> {
    *budget = budget.checked_sub(1 + rows.len() as u32 / 8)?;
    if rows.is_empty() {
        return Some(true);
    }
    if width == 0 {
        return Some(false);
    }
    // Or-patterns as rows of their own.
    let mut flat: Vec<Vec<&Pat>> = Vec::with_capacity(rows.len());
    let mut stack: Vec<Vec<&Pat>> = rows.to_vec();
    stack.reverse();
    while let Some(row) = stack.pop() {
        match row[0] {
            Pat::Or(alts) => {
                for a in alts.iter().rev() {
                    let mut r = row.clone();
                    r[0] = a;
                    stack.push(r);
                }
            }
            _ => flat.push(row),
        }
        if flat.len() > 4000 {
            return None;
        }
    }
    let rows = flat;
    let defaults = |budget: &mut u32| {
        let d: Vec<Vec<&Pat>> = rows.iter().filter(|r| matches!(r[0], Pat::Wild)).map(|r| r[1..].to_vec()).collect();
        missing(&d, width - 1, budget)
    };
    // The rows whose first matches a constructor of `n` fields.
    fn specialise<'p>(rows: &[Vec<&'p Pat>], n: usize, fields: impl Fn(&'p Pat) -> Option<Vec<&'p Pat>>) -> Vec<Vec<&'p Pat>> {
        let mut out = Vec::new();
        for r in rows {
            let mut head = match r[0] {
                Pat::Wild => vec![&WILD; n],
                p => match fields(p) {
                    Some(f) => f,
                    None => continue,
                },
            };
            head.resize(n, &WILD);
            head.extend_from_slice(&r[1..]);
            out.push(head);
        }
        out
    }
    let Some(head) = rows.iter().map(|r| r[0]).find(|p| !matches!(p, Pat::Wild)) else { return defaults(budget) };
    match head {
        Pat::Wild | Pat::Or(_) => None,
        Pat::Single(f) => {
            let n = f.len();
            let s = specialise(&rows, n, |p| match p {
                Pat::Single(f) => Some(f.iter().collect()),
                _ => None,
            });
            missing(&s, width - 1 + n, budget)
        }
        Pat::Variant { need, open, .. } => {
            let seen: BTreeSet<u32> = rows.iter().filter_map(|r| if let Pat::Variant { v, .. } = r[0] { Some(*v) } else { None }).collect();
            if *open || need.iter().any(|(v, _)| !seen.contains(v)) {
                return defaults(budget);
            }
            for &(v, n) in need.iter() {
                let s = specialise(&rows, n, |p| match p {
                    Pat::Variant { v: w, fields, .. } if *w == v => Some(fields.iter().collect()),
                    _ => None,
                });
                if missing(&s, width - 1 + n, budget)? {
                    return Some(true);
                }
            }
            Some(false)
        }
        Pat::Range { domain, .. } => {
            let mut starts: BTreeSet<u128> = domain.iter().map(|d| d.0).collect();
            for r in &rows {
                if let Pat::Range { lo, hi, .. } = r[0] {
                    starts.insert(*lo);
                    if let Some(n) = hi.checked_add(1) {
                        starts.insert(n);
                    }
                }
            }
            let mut tried: FastSet<Vec<usize>> = FastSet::default();
            for &at in &starts {
                if !domain.iter().any(|d| d.0 <= at && at <= d.1) {
                    continue;
                }
                let covering: Vec<usize> = (0..rows.len())
                    .filter(|&i| match rows[i][0] {
                        Pat::Wild => true,
                        Pat::Range { lo, hi, .. } => *lo <= at && at <= *hi,
                        _ => false,
                    })
                    .collect();
                if !tried.insert(covering.clone()) {
                    continue;
                }
                let s: Vec<Vec<&Pat>> = covering.iter().map(|&i| rows[i][1..].to_vec()).collect();
                if missing(&s, width - 1, budget)? {
                    return Some(true);
                }
            }
            Some(false)
        }
        Pat::Str(_) => defaults(budget),
        Pat::Slice { len, .. } => {
            let lengths: Vec<usize> = match len {
                Some(n) => vec![*n],
                None => {
                    let (mut fixed, mut pre, mut suf) = (0, 0, 0);
                    for r in &rows {
                        if let Pat::Slice { pre: p, rest, suf: s, .. } = r[0] {
                            if *rest {
                                pre = pre.max(p.len());
                                suf = suf.max(s.len());
                            } else {
                                fixed = fixed.max(p.len());
                            }
                        }
                    }
                    (0..=(fixed + 1).max(pre + suf)).collect()
                }
            };
            for l in lengths {
                if l > 64 {
                    return None;
                }
                let mut s = Vec::new();
                for r in &rows {
                    let mut head: Vec<&Pat> = match r[0] {
                        Pat::Wild => vec![&WILD; l],
                        Pat::Slice { pre, rest, suf, .. } if if *rest { pre.len() + suf.len() <= l } else { pre.len() == l } => {
                            let mut h: Vec<&Pat> = pre.iter().collect();
                            h.resize(l - suf.len(), &WILD);
                            h.extend(suf.iter());
                            h
                        }
                        _ => continue,
                    };
                    head.extend_from_slice(&r[1..]);
                    s.push(head);
                }
                if missing(&s, width - 1 + l, budget)? {
                    return Some(true);
                }
            }
            Some(false)
        }
    }
}

/// One file's patterns being read.
#[derive(Clone, Copy)]
struct Reader<'a, 's> {
    tcx: &'a TyCtxt<'s>,
    r: &'a Resolver<'s>,
    crates: &'a [ParsedCrate<'s>],
    res: &'a TypeckResults,
    ast: &'a Ast<'s>,
    k: u32,
    f: u32,
    /// The module of the code being read.
    at: &'a std::cell::Cell<Option<crate::resolve::ModId>>,
    /// Inside a pattern that matched through a smart pointer: its place may hold what is invalid,
    /// so no variant is left out for being empty.
    behind: &'a std::cell::Cell<bool>,
}

impl Reader<'_, '_> {
    fn ty(&self, n: NodeId) -> Option<Ty> {
        self.res.types[self.k as usize][self.f as usize][n.0 as usize]
    }

    /// Whether there are values of `t` (taken to be so where not known).
    fn inhabited(&self, t: Ty, args: &[Ty], depth: u32) -> bool {
        if depth > 6 {
            return true;
        }
        let tcx = self.tcx;
        match tcx.kind(t) {
            TyKind::Never => false,
            TyKind::Tuple(l) => tcx.tys(l).iter().all(|&e| self.inhabited(e, args, depth + 1)),
            TyKind::Array(e, c) => !matches!(tcx.const_of(c), Const::Value(1..)) || self.inhabited(e, args, depth + 1),
            TyKind::Param(p) => args.get(tcx.params[p.0 as usize].index as usize).is_none_or(|&a| self.inhabited(a, &[], depth + 1)),
            TyKind::Adt(d, l) => {
                let Some(adt) = tcx.adts.get(&d) else { return true };
                // (Arguments written in terms of these: not followed.)
                let inner: Vec<Ty> = tcx.tys(l).iter().map(|&a| if let TyKind::Param(p) = tcx.kind(a) { args.get(tcx.params[p.0 as usize].index as usize).copied().unwrap_or(a) } else { a }).collect();
                match adt.kind {
                    AdtKind::Union => true,
                    // (More variants may come.)
                    AdtKind::Enum if self.sealed(d) => true,
                    // (A field of another crate's struct that is not public cannot be seen to be empty.)
                    AdtKind::Struct => adt.variants.iter().any(|v| v.fields.iter().enumerate().all(|(i, f)| self.hidden_field(d, i) || self.inhabited(f.ty, &inner, depth + 1))),
                    _ => adt.variants.iter().any(|v| v.fields.iter().all(|f| self.inhabited(f.ty, &inner, depth + 1))),
                }
            }
            _ => true,
        }
    }

    /// Whether field `i` of the struct `d` is one the crate being read cannot see (not `pub`,
    /// in another crate's struct).
    fn hidden_field(&self, d: DefId, i: usize) -> bool {
        let def = &self.r.defs[d.0 as usize];
        let ast = &self.crates[def.krate as usize].files[def.file as usize].ast;
        if def.krate == self.k {
            // (A private field, seen from outside the module of its struct.)
            let (from, Some(at)) = (self.at.get().unwrap_or(self.r.roots[self.k as usize]), def.parent) else { return false };
            let normal = self.r.modules[at.0 as usize].normal;
            let private = ast
                .children(def.node)
                .iter()
                .filter(|&&c| matches!(ast.kind(c), Kind::NamedFields | Kind::TupleFields))
                .flat_map(|&l| ast.children(l).iter().copied().filter(|&c| matches!(ast.kind(c), Kind::FieldDef | Kind::TupleField)).collect::<Vec<_>>())
                .nth(i)
                .is_some_and(|f| ast.child(f, Kind::Visibility).is_none());
            return private && !self.r.visible(crate::resolve::Vis::Restricted(normal), from);
        }
        let fields: Vec<NodeId> = ast
            .children(def.node)
            .iter()
            .filter(|&&c| matches!(ast.kind(c), Kind::NamedFields | Kind::TupleFields))
            .flat_map(|&l| ast.children(l).iter().copied().filter(|&c| matches!(ast.kind(c), Kind::FieldDef | Kind::TupleField)).collect::<Vec<_>>())
            .collect();
        fields.get(i).is_some_and(|&f| !ast.child(f, Kind::Visibility).is_some_and(|v| ast.text(v).trim() == "pub"))
    }

    /// Whether `d` is `#[non_exhaustive]` to the crate being read.
    fn sealed(&self, d: DefId) -> bool {
        let def = &self.r.defs[d.0 as usize];
        def.krate != self.k && has_attribute(&self.crates[def.krate as usize].files[def.file as usize].ast, def.node, "non_exhaustive")
    }

    /// The constructor of variant `v` of the ADT `t` is, with `fields`.
    fn ctor(&self, t: Ty, v: u32, fields: Vec<Pat>) -> Option<Pat> {
        let TyKind::Adt(d, l) = self.tcx.kind(t) else { return None };
        let adt = self.tcx.adts.get(&d)?;
        if adt.kind != AdtKind::Enum {
            return Some(Pat::Single(fields));
        }
        let args = self.tcx.tys(l);
        let need = adt
            .variants
            .iter()
            .enumerate()
            .filter(|(_, x)| self.behind.get() || x.fields.iter().all(|f| self.inhabited(f.ty, &args, 0)))
            .map(|(i, x)| (i as u32, x.fields.len()))
            .collect();
        Some(Pat::Variant { v, need: std::sync::Arc::new(need), open: self.sealed(d), fields })
    }

    /// The variant of `t` that `path` names, and how many fields it has.
    fn variant(&self, t: Ty, node: NodeId, path: NodeId) -> Option<(u32, Vec<&str>)> {
        let TyKind::Adt(d, _) = self.tcx.kind(t) else { return None };
        let adt = self.tcx.adts.get(&d)?;
        let res = self.r.res_of(self.k as usize, self.f as usize, if path == node { node } else { path });
        let v = if adt.kind != AdtKind::Enum {
            // (A constant is not the struct itself.)
            match res {
                Some(Res::Def(x)) if matches!(self.r.defs[x.0 as usize].kind, DefKind::Const | DefKind::AssocConst) => return None,
                _ => 0,
            }
        } else {
            match res {
                Some(Res::Def(x)) if self.r.defs[x.0 as usize].kind == DefKind::Variant => adt.variants.iter().position(|y| y.def == Some(*x))?,
                _ => {
                    let name = if self.ast.kind(path) == Kind::Path {
                        self.ast.token(*self.ast.children(path).iter().rev().find(|&&s| self.ast.kind(s) == Kind::Segment)?).0
                    } else {
                        return None;
                    };
                    adt.variants.iter().position(|y| y.name == name)?
                }
            }
        };
        let names = adt.variants.get(v)?.fields.iter().map(|f| f.name).collect();
        Some((v as u32, names))
    }

    /// The constant the node `n` names: its initialiser, and the reader of
    /// the file that is in.
    fn initialiser(&self, n: NodeId) -> Option<(Reader<'_, '_>, NodeId)> {
        let tables = &self.res.tables[self.k as usize][self.f as usize];
        let d = match tables.consts.get(&n) {
            Some(&(d, _)) => d,
            None => match self.r.res_of(self.k as usize, self.f as usize, n)? {
                Res::Def(d) => *d,
                _ => return None,
            },
        };
        let def = &self.r.defs[d.0 as usize];
        if !matches!(def.kind, DefKind::Const | DefKind::AssocConst) {
            return None;
        }
        let ast = &self.crates[def.krate as usize].files[def.file as usize].ast;
        let init = *ast.children(def.node).iter().rev().find(|&&c| crate::lower::is_expr(ast.kind(c)))?;
        Some((Reader { ast, k: def.krate, f: def.file, ..*self }, init))
    }

    /// The integer (or `char`) `n` is, a literal or a constant simple
    /// enough to read, in two's complement.
    fn integer(&self, n: NodeId, depth: u32) -> Option<u128> {
        if depth > 8 {
            return None;
        }
        let ast = self.ast;
        let kids = ast.children(n);
        match ast.kind(n) {
            Kind::LitPat | Kind::Paren => self.integer(*kids.first()?, depth + 1),
            Kind::Literal => {
                let tok = ast.token(n).0;
                match tok {
                    "true" => Some(1),
                    "false" => Some(0),
                    _ if tok.starts_with('\'') => parse_char(tok).map(u128::from),
                    _ if tok.starts_with("b'") => parse_char(&tok[1..]).map(u128::from),
                    _ if tok.starts_with(|c: char| c.is_ascii_digit()) => parse_int(tok),
                    _ => None,
                }
            }
            Kind::Unary if ast.text(*kids.first()?) == "-" => Some(self.integer(*kids.get(1)?, depth + 1)?.wrapping_neg()),
            Kind::Binary => {
                let (a, b) = (self.integer(kids[0], depth + 1)?, self.integer(*kids.get(2)?, depth + 1)?);
                match ast.text(kids[1]).as_str() {
                    "+" => Some(a.wrapping_add(b)),
                    "-" => Some(a.wrapping_sub(b)),
                    "*" => Some(a.wrapping_mul(b)),
                    _ => None,
                }
            }
            Kind::PathExpr | Kind::PathPat | Kind::IdentPat | Kind::Path => {
                let named = || {
                    let (other, init) = self.initialiser(n).or_else(|| self.initialiser(*kids.first()?))?;
                    other.integer(init, depth + 1)
                };
                // (A primitive's `MIN` and `MAX` are known by name.)
                // (By its tokens: a macro may have put it together.)
                let text: String = ast.tokens_of(n).iter().map(|t| t.0).collect();
                let mut parts = text.rsplit("::");
                let (which, Some(ty)) = (parts.next()?, parts.next()) else { return named() };
                let (bits, sign) = match ty {
                    "u8" => (8, false),
                    "u16" => (16, false),
                    "u32" => (32, false),
                    "u64" | "usize" => (64, false),
                    "u128" => (128, false),
                    "i8" => (8, true),
                    "i16" => (16, true),
                    "i32" => (32, true),
                    "i64" | "isize" => (64, true),
                    "i128" => (128, true),
                    "char" if which == "MAX" => return Some(0x10FFFF),
                    _ => return named(),
                };
                let max = u128::MAX >> (128 - bits + sign as u32);
                match which {
                    "MAX" => Some(max),
                    "MIN" if sign => Some(!max),
                    "MIN" => Some(0),
                    _ => named(),
                }
            }
            _ => None,
        }
    }

    /// The pattern a constant of type `t` with value `e` is.
    fn value_pat(&self, e: NodeId, t: Ty, depth: u32) -> Option<Pat> {
        if depth > 8 {
            return None;
        }
        let ast = self.ast;
        if let Some(domain) = domain(self.tcx.kind(t)) {
            let v = self.integer(e, depth)?;
            let v = if matches!(self.tcx.kind(t), TyKind::Int(_)) { v.wrapping_add(1 << 127) } else { v };
            return Some(Pat::Range { lo: v, hi: v, domain });
        }
        // (Matched through the reference already.)
        if !matches!(self.tcx.kind(t), TyKind::Ref(..)) && ast.kind(e) == Kind::Borrow {
            return self.value_pat(*ast.children(e).last()?, t, depth + 1);
        }
        if let TyKind::Tuple(l) = self.tcx.kind(t)
            && ast.kind(e) == Kind::Tuple
        {
            let tys = self.tcx.tys(l);
            let fields: Vec<Pat> = ast.children(e).iter().zip(&tys).map(|(&c, &ft)| self.value_pat(c, ft, depth + 1)).collect::<Option<_>>()?;
            return (fields.len() == tys.len()).then_some(Pat::Single(fields));
        }
        if let TyKind::Adt(d, _) = self.tcx.kind(t) {
            let adt = self.tcx.adts.get(&d)?;
            match ast.kind(e) {
                Kind::PathExpr => {
                    if let Some((other, init)) = self.initialiser(e) {
                        return other.value_pat(init, t, depth + 1);
                    }
                    let (v, f) = self.variant(t, e, *ast.children(e).first()?)?;
                    return if f.is_empty() { self.ctor(t, v, Vec::new()) } else { None };
                }
                // `Opcode(1)`, `Some(North)`.
                Kind::Call => {
                    let callee = *ast.children(e).first()?;
                    let (v, names) = self.variant(t, callee, *ast.children(callee).first()?)?;
                    let given = ast.child(e, Kind::Args).map(|a| ast.children(a))?;
                    if given.len() != names.len() {
                        return None;
                    }
                    let TyKind::Adt(_, l) = self.tcx.kind(t) else { return None };
                    let (params, targs) = (self.tcx.all_params(d), self.tcx.tys(l));
                    if params.len() != targs.len() {
                        return None;
                    }
                    let fields: Vec<Pat> = given
                        .iter()
                        .zip(&adt.variants.get(v as usize)?.fields)
                        .map(|(&c, f)| self.value_pat(c, crate::ty::collect::subst(self.tcx, f.ty, &params, &targs), depth + 1))
                        .collect::<Option<_>>()?;
                    return self.ctor(t, v, fields);
                }
                Kind::StructExpr if adt.kind == AdtKind::Struct => {
                    let mut fields = Vec::new();
                    for def in &adt.variants.first()?.fields {
                        let init = ast.children(e).iter().copied().find(|&c| {
                            ast.kind(c) == Kind::FieldInit && ast.children(c).first().is_some_and(|&n| ast.token(n).ident_name() == def.name)
                        })?;
                        fields.push(self.value_pat(*ast.children(init).last()?, def.ty, depth + 1)?);
                    }
                    return Some(Pat::Single(fields));
                }
                _ => return None,
            }
        }
        match (self.tcx.kind(t), ast.kind(e)) {
            (TyKind::Ref(_, inner), Kind::Borrow) => Some(Pat::Single(vec![self.value_pat(*ast.children(e).last()?, inner, depth + 1)?])),
            (TyKind::Array(elem, _) | TyKind::Slice(elem), Kind::Array) => {
                let pre: Vec<Pat> = ast.children(e).iter().map(|&c| self.value_pat(c, elem, depth + 1)).collect::<Option<_>>()?;
                let len = matches!(self.tcx.kind(t), TyKind::Array(..)).then_some(pre.len());
                Some(Pat::Slice { len, pre, rest: false, suf: Vec::new() })
            }
            _ => None,
        }
    }

    /// The pattern the constant named at `n`, matched against `t`, is: for
    /// one not read, none of the values of a type with very many.
    fn const_pat(&self, n: NodeId, t: Ty) -> Option<Pat> {
        let named = || {
            let domain = domain(self.tcx.kind(t))?;
            let v = self.integer(n, 0)?;
            let v = if matches!(self.tcx.kind(t), TyKind::Int(_)) { v.wrapping_add(1 << 127) } else { v };
            Some(Pat::Range { lo: v, hi: v, domain })
        };
        let read = named().or_else(|| self.initialiser(n).and_then(|(other, init)| other.value_pat(init, t, 0)));
        read.or_else(|| match self.tcx.kind(t) {
            TyKind::Int(IntTy::I8) | TyKind::Uint(UintTy::U8) => None,
            TyKind::Int(_) | TyKind::Uint(_) | TyKind::Float(_) | TyKind::Str | TyKind::Slice(_) => Some(Pat::Or(Vec::new())),
            TyKind::Ref(_, inner) if matches!(self.tcx.kind(inner), TyKind::Str | TyKind::Slice(_)) => Some(Pat::Or(Vec::new())),
            _ => None,
        })
    }

    /// The pattern a string or byte string literal is, against `t`.
    fn string(&self, token: &str, t: Ty) -> Option<Pat> {
        let bytes = parse_str(token)?;
        let of_bytes = |len: Option<usize>| Pat::Slice {
            len,
            pre: bytes.iter().map(|&b| Pat::Range { lo: b as u128, hi: b as u128, domain: &[(0, 255)] }).collect(),
            rest: false,
            suf: Vec::new(),
        };
        let array = |t: Ty| match self.tcx.kind(t) {
            TyKind::Array(..) => Some(of_bytes(Some(bytes.len()))),
            TyKind::Slice(_) => Some(of_bytes(None)),
            _ => None,
        };
        if token.starts_with('b') {
            if let TyKind::Ref(_, inner) = self.tcx.kind(t) {
                return Some(Pat::Single(vec![array(inner)?]));
            }
            // (Matched through the reference already.)
            if let Some(p) = array(t) {
                return Some(p);
            }
        }
        Some(Pat::Str(bytes))
    }

    /// The number a literal (perhaps negated) pattern is, offset.
    fn number(&self, n: NodeId, t: Ty) -> Option<u128> {
        let ast = self.ast;
        let offset = |v: u128, neg: bool| match self.tcx.kind(t) {
            TyKind::Int(_) => Some(if neg { (1u128 << 127).wrapping_sub(v) } else { (1u128 << 127).wrapping_add(v) }),
            _ if neg => None,
            _ => Some(v),
        };
        let literal = |l: NodeId| {
            let tok = ast.token(l).0;
            match self.tcx.kind(t) {
                TyKind::Bool => Some((tok == "true") as u128),
                TyKind::Char => parse_char(tok).map(u128::from),
                _ if tok.starts_with("b'") => parse_char(&tok[1..]).map(u128::from),
                TyKind::Int(_) | TyKind::Uint(_) => parse_int(tok),
                _ => None,
            }
        };
        match ast.kind(n) {
            Kind::LitPat => self.number(*ast.children(n).first()?, t),
            Kind::Literal => offset(literal(n)?, false),
            Kind::Unary => offset(literal(*ast.children(n).get(1)?)?, true),
            _ => {
                let v = self.integer(n, 0)?;
                Some(if matches!(self.tcx.kind(t), TyKind::Int(_)) { v.wrapping_add(1 << 127) } else { v })
            }
        }
    }

    /// Pattern `p`; `None` for one not understood.
    fn pat(&self, p: NodeId) -> Option<Pat> {
        let derefs = self.res.tables[self.k as usize][self.f as usize].pat_derefs.get(&p).copied().unwrap_or(0);
        let smart = self.res.tables[self.k as usize][self.f as usize].pat_smart.contains(&p);
        let was = self.behind.replace(self.behind.get() || smart || derefs > 0);
        let inner = self.inner(p);
        self.behind.set(was);
        let mut out = inner?;
        if smart {
            out = Pat::Single(vec![out]);
        }
        for _ in 0..derefs {
            out = Pat::Single(vec![out]);
        }
        Some(out)
    }

    fn inner(&self, p: NodeId) -> Option<Pat> {
        let ast = self.ast;
        let kids = ast.children(p).to_vec();
        let named = self.r.res_of(self.k as usize, self.f as usize, p).is_some();
        Some(match ast.kind(p) {
            Kind::WildPat | Kind::RestPat => Pat::Wild,
            Kind::IdentPat if !named => match kids.iter().find(|&&c| !matches!(ast.kind(c), Kind::Keyword | Kind::Name)) {
                Some(&sub) if ast.kind(sub) != Kind::RestPat => self.pat(sub)?,
                _ => Pat::Wild,
            },
            Kind::IdentPat => {
                let t = self.ty(p)?;
                match self.variant(t, p, p) {
                    Some((v, f)) => self.ctor(t, v, f.iter().map(|_| Pat::Wild).collect())?,
                    None => self.const_pat(p, t)?,
                }
            }
            Kind::PathPat => {
                let t = self.ty(p)?;
                match self.variant(t, p, *kids.first()?) {
                    Some((v, f)) if f.is_empty() => self.ctor(t, v, Vec::new())?,
                    _ => self.const_pat(p, t).or_else(|| self.const_pat(*kids.first()?, t))?,
                }
            }
            Kind::ParenPat | Kind::GuardPat => {
                if ast.kind(p) == Kind::GuardPat {
                    return None;
                }
                self.pat(*kids.first()?)?
            }
            Kind::OrPat => Pat::Or(kids.iter().map(|&k| self.pat(k)).collect::<Option<_>>()?),
            Kind::RefPat => Pat::Single(vec![self.pat(*kids.last()?)?]),
            Kind::TuplePat => {
                let TyKind::Tuple(l) = self.tcx.kind(self.ty(p)?) else { return None };
                Pat::Single(self.positional(&kids, self.tcx.tys(l).len())?)
            }
            Kind::TupleStructPat => {
                let t = self.ty(p)?;
                let (v, f) = self.variant(t, p, *kids.first()?)?;
                let fields = self.positional(&kids[1..], f.len())?;
                self.ctor(t, v, fields)?
            }
            Kind::StructPat => {
                let t = self.ty(p)?;
                let (v, names) = self.variant(t, p, *kids.first()?)?;
                let mut fields: Vec<Pat> = names.iter().map(|_| Pat::Wild).collect();
                for &f in &kids[1..] {
                    if ast.kind(f) != Kind::FieldPat {
                        continue;
                    }
                    let fk = ast.children(f).iter().copied().filter(|&c| !matches!(ast.kind(c), Kind::Attribute)).collect::<Vec<_>>();
                    let (name, sub) = match fk[..] {
                        [n, sub] => (ast.token(n).ident_name(), sub),
                        [sub] => (ast.token(ast.child(sub, Kind::Name)?).ident_name(), sub),
                        _ => return None,
                    };
                    let i = names.iter().position(|&x| x == name)?;
                    fields[i] = self.pat(sub)?;
                }
                self.ctor(t, v, fields)?
            }
            Kind::LitPat => {
                let t = self.ty(p)?;
                let lit = *kids.first()?;
                if ast.kind(lit) == Kind::Literal && ast.token(lit).0.contains('"') {
                    self.string(ast.token(lit).0, t)?
                } else if matches!(self.tcx.kind(t), TyKind::Float(_)) {
                    Pat::Str(ast.text(lit).into_bytes())
                } else {
                    let v = self.number(lit, t)?;
                    Pat::Range { lo: v, hi: v, domain: domain(self.tcx.kind(t))? }
                }
            }
            Kind::RangePat => {
                let t = self.ty(p)?;
                if matches!(self.tcx.kind(t), TyKind::Float(_)) {
                    return Some(Pat::Str(Vec::new()));
                }
                let domain = domain(self.tcx.kind(t))?;
                let at = kids.iter().position(|&c| ast.kind(c) == Kind::Op)?;
                // The type's own ends: those of a `usize` and `isize` are
                // past any value that can be written, so only a half-open
                // range reaches them.
                let (bottom, top) = (domain.first()?.0, domain.last()?.1);
                // (An end of a `usize` range not read reaches no further
                // than the type.)
                let sized = matches!(self.tcx.kind(t), TyKind::Uint(UintTy::Usize) | TyKind::Int(IntTy::Isize));
                let lo = match kids[..at].first() {
                    Some(&l) => self.number(l, t).or(sized.then_some(bottom))?,
                    None => bottom,
                };
                let hi = match kids.get(at + 1) {
                    Some(&h) => {
                        let h = self.number(h, t).or(sized.then_some(top))?;
                        if ast.text(kids[at]) == ".." { h.checked_sub(1)? } else { h }
                    }
                    None => top,
                };
                if lo > hi {
                    return None;
                }
                Pat::Range { lo, hi, domain }
            }
            Kind::SlicePat => {
                let len = match self.tcx.kind(self.ty(p)?) {
                    TyKind::Array(_, c) => match self.tcx.const_of(c) {
                        Const::Value(n) => Some(n as usize),
                        _ => return None,
                    },
                    TyKind::Slice(_) => None,
                    _ => return None,
                };
                let is_rest = |c: NodeId| ast.kind(c) == Kind::RestPat || ast.kind(c) == Kind::IdentPat && ast.children(c).iter().any(|&x| ast.kind(x) == Kind::RestPat);
                let at = kids.iter().position(|&c| is_rest(c));
                let (pre, suf) = match at {
                    Some(i) => (&kids[..i], &kids[i + 1..]),
                    None => (&kids[..], &kids[..0]),
                };
                let pre: Vec<Pat> = pre.iter().map(|&k| self.pat(k)).collect::<Option<_>>()?;
                let suf: Vec<Pat> = suf.iter().map(|&k| self.pat(k)).collect::<Option<_>>()?;
                if len.is_some_and(|n| pre.len() + suf.len() > n) {
                    return None;
                }
                Pat::Slice { len, pre, rest: at.is_some(), suf }
            }
            Kind::NeverPat => Pat::Wild,
            _ => return None,
        })
    }

    fn positional(&self, pats: &[NodeId], n: usize) -> Option<Vec<Pat>> {
        let rest = pats.iter().position(|&c| self.ast.kind(c) == Kind::RestPat);
        let mut out: Vec<Pat> = (0..n).map(|_| Pat::Wild).collect();
        for (i, &p) in pats.iter().enumerate() {
            if Some(i) == rest {
                continue;
            }
            let at = match rest {
                Some(r) if i > r => n.checked_sub(pats.len() - i)?,
                _ => i,
            };
            *out.get_mut(at)? = self.pat(p)?;
        }
        Some(out)
    }

    /// Whether some value is matched by none of `pats`. `unknown` says
    /// some pattern was not understood, which might have covered it.
    fn uncovered(&self, pats: &[NodeId]) -> bool {
        let read: Vec<Option<Pat>> = pats.iter().map(|&p| self.pat(p)).collect();
        let rows: Vec<Vec<&Pat>> = read.iter().flatten().map(|p| vec![p]).collect();
        let mut budget = 200_000;
        read.iter().all(Option::is_some) && missing(&rows, 1, &mut budget) == Some(true)
    }

    /// The pattern among the children of `n`.
    fn pattern_of(&self, n: NodeId) -> Option<NodeId> {
        self.ast.children(n).iter().copied().find(|&c| crate::lower::is_pattern(self.ast.kind(c)))
    }
}

impl Session {
    /// The patterns of the crates `only` that do not cover what they must.
    pub fn pattern_diagnostics(&self, crates: &[ParsedCrate<'_>], r: &Resolver<'_>, tcx: &TyCtxt<'_>, res: &TypeckResults, only: &[u32]) -> Vec<Diagnostic> {
        let mut out = Vec::new();
        // (Where a type is wrong, what covers it is not known.)
        let wrong = super::wrong_nodes(res);
        for &k in only {
            for (f, file) in crates[k as usize].files.iter().enumerate() {
                let ast = &file.ast;
                let at = std::cell::Cell::new(None);
                let behind = std::cell::Cell::new(false);
                let reader = Reader { tcx, r, crates, res, ast, k, f: f as u32, at: &at, behind: &behind };
                let none = FastSet::default();
                let here = wrong.get(&(k, f as u32)).unwrap_or(&none);
                let sound = |n: NodeId| !super::unsafety::spoilt(ast, n, here);
                // (A binding that shadows a struct or variant (E0530) is mismatched, but only it is wrong:
                // the rest of the function is judged.)
                let fn_wrong: crate::hash::FastSet<NodeId> = here
                    .iter()
                    .copied()
                    .filter(|&e| ast.kind(e) != Kind::IdentPat || !res.errors.iter().any(|x| x.0 == k && x.1 == f as u32 && x.2 == e) || res.errors.iter().any(|x| x.0 == k && x.1 == f as u32 && x.2 == e && x.3 != ErrorKind::MismatchedTypes))
                    .collect();
                let fn_sound = |n: NodeId| !super::unsafety::spoilt(ast, n, &fn_wrong);
                let mut stack = vec![(ast.root, None)];
                while let Some((n, inherited)) = stack.pop() {
                    let here_mod = r.module_of.get(&(k, f as u32, n)).copied().or(inherited);
                    at.set(here_mod);
                    let kids = ast.children(n);
                    if matches!(ast.kind(n), Kind::MacroRules | Kind::MacroDef | Kind::TokenTree | Kind::Attribute)
                        || ast.kind(n) == Kind::Fn && !fn_sound(n)
                    {
                        continue;
                    }
                    stack.extend(kids.iter().map(|&c| (c, here_mod)));
                    match ast.kind(n) {
                        Kind::Match => {
                            let Some(&scrut) = kids.first() else { continue };
                            let Some(st) = reader.ty(scrut) else { continue };
                            let arms: Vec<NodeId> = kids[1..].iter().copied().filter(|&a| ast.kind(a) == Kind::MatchArm).collect();
                            if tcx.has_error(st) || tcx.has_infer(st) || !sound(scrut) || !arms.iter().all(|&a| reader.pattern_of(a).is_some_and(|p| sound(p) && reader.ty(p).is_some())) {
                                continue;
                            }
                            let bad = if arms.is_empty() {
                                sound(scrut) && reader.inhabited(st, &[], 0) && !matches!(tcx.kind(st), TyKind::Param(_) | TyKind::Projection(..))
                            } else {
                                let pats: Vec<NodeId> = arms
                                    .iter()
                                    .filter(|&&a| !ast.children(a).iter().any(|&c| ast.kind(c) == Kind::Guard))
                                    .filter_map(|&a| reader.pattern_of(a))
                                    .filter(|&p| ast.kind(p) != Kind::GuardPat)
                                    .collect();
                                if pats.is_empty() { reader.inhabited(st, &[], 0) } else { reader.uncovered(&pats) }
                            };
                            if bad {
                                out.push(self.diagnostic_at(ast, scrut, k, ErrorKind::NonExhaustive));
                            }
                        }
                        Kind::LetStmt | Kind::For | Kind::Param | Kind::ClosureParam => {
                            let Some(p) = reader.pattern_of(n) else { continue };
                            // (`let ... else` may fail.)
                            if ast.kind(n) == Kind::LetStmt && kids.iter().filter(|&&c| crate::lower::is_expr(ast.kind(c))).count() > 1 {
                                continue;
                            }
                            if reader.ty(p).is_some_and(|t| !tcx.has_error(t)) && sound(n) && reader.uncovered(&[p]) {
                                out.push(self.diagnostic_at(ast, p, k, ErrorKind::Refutable));
                            }
                        }
                        Kind::Binary if kids.len() == 3 && ast.text(kids[1]) == "=" && sound(n) => {
                            // A destructuring assignment of a variant that is not the only one.
                            let lhs = kids[0];
                            let (path, n_fields) = match ast.kind(lhs) {
                                Kind::PathExpr => (lhs, Some(0)),
                                Kind::Call => match ast.children(lhs).first() {
                                    Some(&c) if ast.kind(c) == Kind::PathExpr => (c, Some(ast.children(lhs).len() - 1)),
                                    _ => continue,
                                },
                                _ => continue,
                            };
                            let Some(nf) = n_fields else { continue };
                            let Some(t) = reader.ty(lhs) else { continue };
                            if tcx.has_error(t) {
                                continue;
                            }
                            let Some((v, f)) = reader.variant(t, path, ast.children(path).first().copied().unwrap_or(path)) else { continue };
                            if f.len() != nf || !matches!(tcx.kind(t), TyKind::Adt(d, _) if tcx.adts.get(&d).is_some_and(|a| a.kind == AdtKind::Enum)) {
                                continue;
                            }
                            let Some(p) = reader.ctor(t, v, f.iter().map(|_| Pat::Wild).collect()) else { continue };
                            let rows = vec![vec![&p]];
                            let mut budget = 200_000;
                            if missing(&rows, 1, &mut budget) == Some(true) {
                                out.push(self.diagnostic_at(ast, lhs, k, ErrorKind::Refutable));
                            }
                        }
                        _ => {}
                    }
                }
            }
        }
        out.sort_by(|a, b| (a.krate, &a.file, a.line, a.col).cmp(&(b.krate, &b.file, b.line, b.col)));
        out.dedup();
        out
    }
}
