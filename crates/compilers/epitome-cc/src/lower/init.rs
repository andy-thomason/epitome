//! Initializers, global variables, compound literals and builtins.
//!
//! One walk (`Walker`) turns an initializer into stores at offsets in an
//! object, following C: designators, brace elision, strings in char arrays,
//! unions. Two backends do the stores (`Sink`): code that stores into a stack
//! object, and a byte image with address relocations for a global.

use super::ctype::{Member, TyKind};
use super::expr::{Lv, Val, decode};
use super::stmt::Fx;
use super::{CTy, Ent, Lowerer, Res, Storage};
use crate::ast::{Kind, NodeId};
use crate::pp::Sym;
use epitome_ir::module::{ConstKind, Constant, ConstId, Global, GlobalId, ICmpPred, Linkage, Module, Value};

/// Where a global initializer's address points.
#[derive(Clone)]
enum Target {
    Global(GlobalId),
}

trait Sink {
    fn types(&mut self) -> &mut super::CTypes;
    fn lowerer(&mut self) -> &mut Lowerer<'_>;
    /// Store the scalar expression `e`, converted to `ty`, at `off`; `bits` is `(bit offset, width)` for a bit-field.
    fn scalar(&mut self, off: u64, ty: CTy, bits: Option<(u32, u32)>, e: NodeId) -> Res;
    /// Store a string's bytes (and as many NULs as fit) in the char array at `off`.
    fn string(&mut self, off: u64, size: u64, bytes: &[u8]) -> Res;
    /// Copy a struct value `e` of type `ty` to `off`.
    fn copy(&mut self, off: u64, ty: CTy, e: NodeId) -> Res;
    /// The type of expression `e`.
    fn type_of(&mut self, e: NodeId) -> Res<CTy>;
    fn fail<T>(&self, e: NodeId, msg: &str) -> Res<T>;
}

/// The items of an initializer list left to take.
struct Cursor {
    items: Vec<NodeId>,
    pos: usize,
}

impl Cursor {
    fn peek(&self) -> Option<NodeId> {
        self.items.get(self.pos).copied()
    }
}

struct Walker<'s, S: Sink> {
    s: &'s mut S,
    ast: &'s crate::ast::Ast,
}

impl<'s, S: Sink> Walker<'s, S> {
    /// Initialize the object of type `ty` at `off` from `init`: an expression or a braced list.
    fn init(&mut self, off: u64, ty: CTy, init: NodeId) -> Res {
        let ast = self.ast;
        if ast.kind(init) == Kind::InitList {
            let mut cur = Cursor { items: ast.children(init).to_vec(), pos: 0 };
            return self.fill(off, ty, &mut cur, true);
        }
        let k = self.s.types().kind(ty).clone();
        match k {
            TyKind::Array(e, n) => {
                // A char array from a string literal.
                if ast.kind(init) == Kind::StringLit && self.s.types().is_integer(e) {
                    let (kind, units) = string_literal(ast, init).map_err(|m| self.s.fail::<()>(init, &m).unwrap_err())?;
                    let w = kind.width();
                    if self.s.types().size_of(e) == Some(w) {
                        let mut bytes = string_data(kind, &units);
                        bytes.truncate(bytes.len() - w as usize);
                        let size = n.map_or(bytes.len() as u64 + w, |n| n * w);
                        return self.s.string(off, size, &bytes);
                    }
                }
                self.s.fail(init, "an array needs a braced initializer")
            }
            TyKind::Record(_) => {
                let t = self.s.type_of(init)?;
                if self.s.types().same_or_equivalent_record(t, ty) {
                    return self.s.copy(off, ty, init);
                }
                self.s.fail(init, "a struct needs a braced initializer or a value of its own type")
            }
            _ => self.s.scalar(off, ty, None, init),
        }
    }

    /// Fill the aggregate (or scalar, for `int x = {1}`) of type `ty` at `off` from the items of `cur`.
    fn fill(&mut self, off: u64, ty: CTy, cur: &mut Cursor, braced: bool) -> Res {
        let k = self.s.types().kind(ty).clone();
        match k {
            TyKind::Array(e, n) => {
                let esize = self.s.types().size_of(e).unwrap_or(1);
                // `char s[] = { "abc" }`: the string, in braces.
                if braced && esize == 1 {
                    if let Some(item) = cur.peek() {
                        let v = self.value_of(item);
                        if self.designation(item).is_none() && self.ast.kind(v) == Kind::StringLit {
                            cur.pos += 1;
                            return self.init(off, ty, v);
                        }
                    }
                }
                let mut i: u64 = 0;
                while let Some(item) = cur.peek() {
                    if let Some(d) = self.designation(item) {
                        if !braced {
                            break;
                        }
                        let next = self.next_position(ty, d)?;
                        self.designated(off, ty, cur, d)?;
                        if let Some(n) = next {
                            i = n;
                        }
                        continue;
                    }
                    if n.map_or(false, |n| i >= n) {
                        if braced {
                            return self.s.fail(item, "excess elements in the initializer");
                        }
                        break;
                    }
                    self.element(off + i * esize, e, cur)?;
                    i += 1;
                }
                Ok(())
            }
            TyKind::Record(id) => {
                let rec = self.s.types().records[id as usize].clone();
                let members: Vec<Member> = rec.members.clone().unwrap_or_default();
                let mut i = 0usize;
                while let Some(item) = cur.peek() {
                    if let Some(d) = self.designation(item) {
                        if !braced {
                            break;
                        }
                        let next = self.next_position(ty, d)?;
                        self.designated(off, ty, cur, d)?;
                        // A member found through an anonymous member: no more positional items.
                        i = next.map_or(members.len(), |n| n as usize);
                        continue;
                    }
                    // Unnamed bit-fields and padding are skipped; a union takes only its first member.
                    while i < members.len() && members[i].name.is_none() && members[i].bits.is_some() {
                        i += 1;
                    }
                    if i >= members.len() || (rec.union && i >= 1) {
                        if braced {
                            return self.s.fail(item, "excess elements in the initializer");
                        }
                        break;
                    }
                    let m = members[i].clone();
                    if let Some(b) = m.bits {
                        self.bitfield(off + m.offset, m.ty, b, cur)?;
                    } else {
                        self.element(off + m.offset, m.ty, cur)?;
                    }
                    i += 1;
                }
                Ok(())
            }
            _ => {
                // A scalar in braces, or the next item of an enclosing list.
                let Some(item) = cur.peek() else { return Ok(()) };
                if self.ast.kind(item) == Kind::InitList {
                    cur.pos += 1;
                    let mut sub = Cursor { items: self.ast.children(item).to_vec(), pos: 0 };
                    return self.fill(off, ty, &mut sub, true);
                }
                cur.pos += 1;
                self.s.scalar(off, ty, None, self.value_of(item))?;
                // `int x = { 1, 2 }`: a scalar's braces hold one initializer.
                if braced {
                    if let Some(extra) = cur.peek() {
                        return self.s.fail(extra, "excess elements in a scalar initializer");
                    }
                }
                Ok(())
            }
        }
    }

    fn value_of(&self, item: NodeId) -> NodeId {
        // An `InitItem` wraps its initializer (and a designation).
        match self.ast.kind(item) {
            Kind::InitItem => *self.ast.children(item).last().unwrap(),
            _ => item,
        }
    }

    fn designation(&self, item: NodeId) -> Option<NodeId> {
        if self.ast.kind(item) == Kind::InitItem {
            let k = self.ast.children(item);
            if k.len() == 2 && self.ast.kind(k[0]) == Kind::Designation {
                return Some(k[0]);
            }
        }
        None
    }

    fn bitfield(&mut self, off: u64, ty: CTy, bits: (u32, u32), cur: &mut Cursor) -> Res {
        let item = cur.items[cur.pos];
        cur.pos += 1;
        let e = self.value_of(item);
        if self.ast.kind(e) == Kind::InitList {
            return self.s.fail(e, "a bit-field takes a value");
        }
        self.s.scalar(off, ty, Some(bits), e)
    }

    /// One element or member of type `ty` at `off`, taking what it needs from `cur`.
    fn element(&mut self, off: u64, ty: CTy, cur: &mut Cursor) -> Res {
        let item = cur.items[cur.pos];
        let e = self.value_of(item);
        let aggregate = matches!(self.s.types().kind(ty), TyKind::Array(..) | TyKind::Record(_));
        if self.ast.kind(e) == Kind::InitList {
            cur.pos += 1;
            let mut sub = Cursor { items: self.ast.children(e).to_vec(), pos: 0 };
            return self.fill(off, ty, &mut sub, true);
        }
        if !aggregate {
            cur.pos += 1;
            return self.s.scalar(off, ty, None, e);
        }
        // An aggregate from an expression: a string for a char array, a value of the same
        // struct type, or else braces were left out and the items fill it.
        if let TyKind::Array(el, _) = self.s.types().kind(ty).clone() {
            if self.ast.kind(e) == Kind::StringLit && self.s.types().is_integer(el) && string_literal(self.ast, e).map_or(false, |(k, _)| self.s.types().size_of(el) == Some(k.width())) {
                cur.pos += 1;
                return self.init(off, ty, e);
            }
        }
        if self.s.types().is_record(ty) && { let t = self.s.type_of(e)?; self.s.types().same_or_equivalent_record(t, ty) } {
            cur.pos += 1;
            return self.s.copy(off, ty, e);
        }
        self.fill(off, ty, cur, false)
    }

    /// Apply a designation `.a`, `[i]`, `[i ... j]`, then the value that follows it.
    fn designated(&mut self, off: u64, ty: CTy, cur: &mut Cursor, d: NodeId) -> Res {
        let item = cur.items[cur.pos];
        cur.pos += 1;
        let value = *self.ast.children(item).last().unwrap();
        let (mut off, mut ty) = (off, ty);
        let path: Vec<NodeId> = self.ast.children(d).to_vec();
        let mut last_range: Option<(i64, i64, CTy, u64)> = None;
        let mut bits = None;
        for (pi, p) in path.iter().enumerate() {
            match self.ast.kind(*p) {
                Kind::DesigField => {
                    let name = self.ast.tokens_of(self.ast.children(*p)[0])[0].sym();
                    let Some((m, moff)) = self.s.types().find_member(ty, name) else { return self.s.fail(*p, "no such member") };
                    off += moff;
                    ty = m.ty;
                    bits = m.bits;
                }
                Kind::DesigIndex | Kind::DesigRange => {
                    let TyKind::Array(e, _) = self.s.types().kind(ty).clone() else { return self.s.fail(*p, "an index designates an array element") };
                    let k = self.ast.children(*p).to_vec();
                    let (lo, hi) = (self.s.lowerer().const_eval(k[0])?, if k.len() > 1 { self.s.lowerer().const_eval(k[1])? } else { self.s.lowerer().const_eval(k[0])? });
                    let esize = self.s.types().size_of(e).unwrap_or(1);
                    if pi + 1 == path.len() && hi > lo {
                        last_range = Some((lo, hi, e, esize));
                        break;
                    }
                    off += lo as u64 * esize;
                    ty = e;
                }
                _ => {}
            }
        }
        if let Some((lo, hi, e, esize)) = last_range {
            for i in lo..=hi {
                self.init_designated(off + i as u64 * esize, e, value, None)?;
            }
            return Ok(());
        }
        self.init_designated(off, ty, value, bits)
    }

    fn init_designated(&mut self, off: u64, ty: CTy, value: NodeId, bits: Option<(u32, u32)>) -> Res {
        match bits {
            Some(b) if b.1 > 0 => self.s.scalar(off, ty, Some(b), value),
            _ => self.init(off, ty, value),
        }
    }

    /// Where positional items go on after a designation: the element or member after the one the
    /// first part of the designator names (the last of a range). (Inside a nested designator such
    /// as `[2].x` the standard continues in the same element; this goes on to the next one.)
    fn next_position(&mut self, ty: CTy, d: NodeId) -> Res<Option<u64>> {
        let Some(&p) = self.ast.children(d).first() else { return Ok(None) };
        match (self.ast.kind(p), self.s.types().kind(ty).clone()) {
            (Kind::DesigIndex | Kind::DesigRange, TyKind::Array(..)) => {
                let last = *self.ast.children(p).last().unwrap();
                Ok(Some(self.s.lowerer().const_eval(last)? as u64 + 1))
            }
            (Kind::DesigField, TyKind::Record(id)) => {
                let name = self.ast.tokens_of(self.ast.children(p)[0])[0].sym();
                let rec = self.s.types().records[id as usize].clone();
                let at = rec.members.as_ref().and_then(|ms| ms.iter().position(|m| m.name == Some(name)));
                Ok(at.map(|k| k as u64 + 1))
            }
            _ => Ok(None),
        }
    }
}

/// What a string literal is made of: its prefix says the width of a character.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum StrKind {
    /// No prefix: bytes (UTF-8 in the source).
    Narrow,
    /// `u8`.
    Utf8,
    /// `u`: char16_t.
    Utf16,
    /// `U`: char32_t.
    Utf32,
    /// `L`: wchar_t.
    Wide,
}

impl StrKind {
    /// The bytes of one character.
    pub(crate) fn width(self) -> u64 {
        match self {
            StrKind::Narrow | StrKind::Utf8 => 1,
            StrKind::Utf16 => 2,
            StrKind::Utf32 | StrKind::Wide => 4,
        }
    }
}

/// The characters of a string literal (the adjacent strings of `e` as one), as the code units of its
/// type: bytes, or UTF-16 units, or code points; without the terminating null.
pub(crate) fn string_literal(ast: &crate::ast::Ast, e: NodeId) -> Result<(StrKind, Vec<u32>), String> {
    let mut kind = StrKind::Narrow;
    for t in ast.tokens_of(e) {
        let text = t.text();
        let q = text.find('"').unwrap();
        let k = match &text[..q] {
            "u8" => StrKind::Utf8,
            "u" => StrKind::Utf16,
            "U" => StrKind::Utf32,
            "L" => StrKind::Wide,
            _ => continue,
        };
        if kind != StrKind::Narrow && kind != k {
            return Err("string literals with different prefixes are concatenated".into());
        }
        kind = k;
    }
    let wide = matches!(kind, StrKind::Utf16 | StrKind::Utf32 | StrKind::Wide);
    let mut units = Vec::new();
    for t in ast.tokens_of(e) {
        let text = t.text();
        let q = text.find('"').unwrap();
        for c in decode(&text[q + 1..text.len() - 1], wide)? {
            if kind == StrKind::Utf16 && c > 0xFFFF {
                let v = c - 0x10000;
                units.push(0xD800 + (v >> 10));
                units.push(0xDC00 + (v & 0x3FF));
            } else {
                units.push(c);
            }
        }
    }
    Ok((kind, units))
}

/// The little-endian bytes of the code units, then a null of the same width.
pub(crate) fn string_data(kind: StrKind, units: &[u32]) -> Vec<u8> {
    let w = kind.width() as usize;
    let mut data = Vec::with_capacity((units.len() + 1) * w);
    for u in units.iter().chain(std::iter::once(&0)) {
        data.extend_from_slice(&u.to_le_bytes()[..w]);
    }
    data
}

fn string_bytes(ast: &crate::ast::Ast, e: NodeId) -> Result<Vec<u8>, String> {
    let mut bytes = Vec::new();
    for t in ast.tokens_of(e) {
        let text = t.text();
        let q = text.find('"').unwrap();
        if matches!(&text[..q], "L" | "u" | "U") {
            return Err("wide strings are not supported yet".into());
        }
        bytes.extend(decode(&text[q + 1..text.len() - 1], false)?.iter().map(|u| *u as u8));
    }
    Ok(bytes)
}

// ---- local objects ----

struct LocalSink<'f, 'l, 'a, 'm> {
    fx: &'f mut Fx<'l, 'a, 'm>,
    base: Value,
}

impl<'f, 'l, 'a, 'm> Sink for LocalSink<'f, 'l, 'a, 'm> {
    fn types(&mut self) -> &mut super::CTypes {
        &mut self.fx.l.types
    }

    fn lowerer(&mut self) -> &mut Lowerer<'_> {
        // Sound: the lifetime parameter of `Lowerer` is only about the syntax tree.
        unsafe { std::mem::transmute::<&mut Lowerer<'a>, &mut Lowerer<'_>>(&mut *self.fx.l) }
    }

    fn scalar(&mut self, off: u64, ty: CTy, bits: Option<(u32, u32)>, e: NodeId) -> Res {
        let v = self.fx.rvalue(e)?;
        let c = self.fx.implicit(v, self.fx.l.types.strip_atomic(ty))?;
        let addr = self.fx.offset(self.base, off);
        self.fx.store(Lv { addr, ty, bits }, c)
    }

    fn string(&mut self, off: u64, size: u64, bytes: &[u8]) -> Res {
        // The bytes, then zeros to the end of the array (a wide null is several bytes).
        let mut padded = bytes[..bytes.len().min(size as usize)].to_vec();
        padded.resize(size as usize, 0);
        let n = size;
        let lv = self.fx.string_global(&padded)?;
        let dst = self.fx.offset(self.base, off);
        let (ptr, i64t, i1, void) = {
            let t = &mut self.fx.b.module().types;
            (t.ptr(0), t.int(64), t.int(1), t.void())
        };
        let f = self.fx.b.module().declare("llvm.memcpy.p0.p0.i64", void, &[ptr, ptr, i64t, i1], false);
        let len = self.fx.b.const_int(i64t, n as i64);
        let no = self.fx.b.const_int(i1, 0);
        self.fx.b.call(f, &[dst, lv.addr, len, no]);
        Ok(())
    }

    fn copy(&mut self, off: u64, ty: CTy, e: NodeId) -> Res {
        let v = self.fx.rvalue(e)?;
        let dst = self.fx.offset(self.base, off);
        self.fx.copy_aggregate(dst, v.v, ty)
    }

    fn type_of(&mut self, e: NodeId) -> Res<CTy> {
        self.fx.type_of_expr(e)
    }

    fn fail<T>(&self, e: NodeId, msg: &str) -> Res<T> {
        self.fx.l.err(e, msg)
    }
}

impl<'l, 'a, 'm> Fx<'l, 'a, 'm> {
    /// Initialize the local at `addr` of type `ty`.
    pub(crate) fn init_local(&mut self, addr: Value, ty: CTy, init: NodeId) -> Res {
        let ast = self.l.ast;
        let aggregate_braced = ast.kind(init) == Kind::InitList;
        if aggregate_braced || ast.kind(init) == Kind::StringLit && self.l.types.is_array(ty) {
            // The parts not named are zero.
            let size = self.l.types.size_of(ty).unwrap_or(0) as i64;
            if size > 0 {
                self.zero_memory(addr, size);
            }
        }
        let l: &'a mut Lowerer<'a> = unsafe { std::mem::transmute(&mut *self.l) };
        let _ = l;
        let mut sink = LocalSink { fx: self, base: addr };
        let mut w = Walker { s: &mut sink, ast };
        w.init(0, ty, init)
    }

    /// An incomplete array type takes its length from its initializer.
    pub(crate) fn complete_array(&mut self, ty: CTy, init: NodeId) -> Res<CTy> {
        complete_array_type(self.l, ty, init)
    }

    /// `(T){...}`: a temporary object.
    pub(crate) fn compound_literal(&mut self, e: NodeId) -> Res<Lv> {
        let ast = self.l.ast;
        let kids = ast.children(e);
        let tk = ast.children(kids[0]);
        let (base, st) = self.specs(tk[0])?;
        let mut ty = self.l.derive(base, tk.get(1).copied())?.0;
        ty = self.complete_array(ty, kids[1])?;
        // `(static T){...}` (C23): an object of static storage, made once.
        if st.static_ {
            self.l.nstatic += 1;
            let gname = format!("{}.compound.{}", self.fname, self.l.nstatic);
            let g = self.l.emit_global(self.b.module(), &gname, ty, Some(kids[1]), Linkage::Internal, st)?;
            let addr = self.b.module().global_value(g);
            return Ok(Lv { addr, ty, bits: None });
        }
        let slot = self.alloca_aligned(ty, st.align);
        self.init_local(slot, ty, kids[1])?;
        Ok(Lv { addr: slot, ty, bits: None })
    }

    /// Calls the compiler knows: returns `None` if `name` is not one of them.
    pub(crate) fn builtin(&mut self, e: NodeId, name: &str, args: &[NodeId]) -> Res<Option<Val>> {
        let _ = e;
        if name.starts_with("__atomic_") || name.starts_with("__sync_") {
            return self.atomic_builtin(name, args);
        }
        match name {
            "__builtin_expect" | "__builtin_expect_with_probability" if !args.is_empty() => {
                let v = self.rvalue(args[0])?;
                for &a in &args[1..] {
                    self.rvalue(a)?;
                }
                Ok(Some(v))
            }
            "__builtin_unreachable" => {
                self.b.unreachable();
                let v = self.l.types.void();
                let z = self.void_const();
                let _ = v;
                Ok(Some(Val { v: z, ty: self.l.types.void() }))
            }
            "__builtin_va_start" | "__builtin_va_end" | "__builtin_va_copy" => {
                let mut ps = Vec::new();
                for &a in args.iter().take(if name == "__builtin_va_copy" { 2 } else { 1 }) {
                    ps.push(self.rvalue(a)?.v);
                }
                let (ptr, void) = {
                    let t = &mut self.b.module().types;
                    (t.ptr(0), t.void())
                };
                let (iname, ptys): (&str, Vec<_>) = match name {
                    "__builtin_va_start" => ("llvm.va_start.p0", vec![ptr]),
                    "__builtin_va_end" => ("llvm.va_end.p0", vec![ptr]),
                    _ => ("llvm.va_copy.p0.p0", vec![ptr, ptr]),
                };
                let f = self.b.module().declare(iname, void, &ptys, false);
                self.b.call(f, &ps);
                let z = self.void_const();
                Ok(Some(Val { v: z, ty: self.l.types.void() }))
            }
            "__builtin_bswap16" | "__builtin_bswap32" | "__builtin_bswap64" if args.len() == 1 => {
                let bits: u8 = match name {
                    "__builtin_bswap16" => 16,
                    "__builtin_bswap32" => 32,
                    _ => 64,
                };
                let ty = self.l.types.int(bits, false);
                let v = self.rvalue(args[0])?;
                let v = self.convert(v, ty)?;
                let it = self.irt(ty);
                let f = self.b.module().declare(&format!("llvm.bswap.i{}", bits), it, &[it], false);
                let r = self.b.call(f, &[v.v]).unwrap();
                Ok(Some(Val { v: r, ty }))
            }
            "__builtin_constant_p" => {
                self.rvalue_discard(args.first().copied())?;
                let int = self.int_ty();
                Ok(Some(self.iconst(int, 0)))
            }
            "__builtin_signbit" | "__builtin_signbitf" | "__builtin_isnan" | "__builtin_isinf" | "__builtin_isfinite" | "__builtin_isunordered" | "__builtin_isgreater" | "__builtin_isgreaterequal"
            | "__builtin_isless" | "__builtin_islessequal" | "__builtin_islessgreater" | "__builtin_isnormal" | "__builtin_isinf_sign"
                if !args.is_empty() =>
            {
                let a = self.rvalue(args[0])?;
                let mut ty = if self.l.types.is_float(a.ty) { a.ty } else { self.l.types.float(64) };
                let b = if args.len() > 1 { Some(self.rvalue(args[1])?) } else { None };
                if let Some(b) = b {
                    ty = self.common(a.ty, b.ty);
                }
                let x = self.convert(a, ty)?;
                let it = self.irt(ty);
                let bits = self.bits_of(ty);
                if bits > 64 {
                    return self.fail("this builtin on long double is not supported yet");
                }
                let r = match name {
                    "__builtin_signbit" | "__builtin_signbitf" => {
                        let int_t = self.b.module().types.int(bits);
                        let raw = self.b.bitcast(x.v, int_t);
                        let sh = self.b.const_int(int_t, bits as i64 - 1);
                        let s = self.b.lshr(raw, sh);
                        let int = self.int_ty();
                        let sv = Val { v: s, ty: self.l.types.int(bits as u8, false) };
                        return Ok(Some(self.convert(sv, int)?));
                    }
                    "__builtin_isnan" => self.b.fcmp(epitome_ir::module::FCmpPred::Uno, x.v, x.v),
                    "__builtin_isinf" | "__builtin_isinf_sign" | "__builtin_isfinite" | "__builtin_isnormal" => {
                        let f = self.b.module().declare(&format!("llvm.fabs.f{}", bits), it, &[it], false);
                        let ab = self.b.call(f, &[x.v]).unwrap();
                        let inf = self.b.const_float(it, f64::INFINITY);
                        match name {
                            "__builtin_isinf" | "__builtin_isinf_sign" => self.b.fcmp(epitome_ir::module::FCmpPred::Oeq, ab, inf),
                            "__builtin_isfinite" => self.b.fcmp(epitome_ir::module::FCmpPred::Olt, ab, inf),
                            _ => {
                                let min = self.b.const_float(it, if bits == 32 { f32::MIN_POSITIVE as f64 } else { f64::MIN_POSITIVE });
                                let ge = self.b.fcmp(epitome_ir::module::FCmpPred::Oge, ab, min);
                                let lt = self.b.fcmp(epitome_ir::module::FCmpPred::Olt, ab, inf);
                                self.b.and(ge, lt)
                            }
                        }
                    }
                    _ => {
                        let Some(b) = b else { return self.fail("this builtin takes two arguments") };
                        let y = self.convert(b, ty)?;
                        use epitome_ir::module::FCmpPred as P;
                        let p = match name {
                            "__builtin_isunordered" => P::Uno,
                            "__builtin_isgreater" => P::Ogt,
                            "__builtin_isgreaterequal" => P::Oge,
                            "__builtin_isless" => P::Olt,
                            "__builtin_islessequal" => P::Ole,
                            _ => P::One,
                        };
                        self.b.fcmp(p, x.v, y.v)
                    }
                };
                Ok(Some(self.bool_to_int(r)))
            }
            // A few x86 builtins the standard headers' inline functions are made of.
            "__builtin_ia32_pause" => {
                let z = self.void_const();
                Ok(Some(Val { v: z, ty: self.l.types.void() }))
            }
            "__builtin_ia32_lfence" | "__builtin_ia32_sfence" | "__builtin_ia32_mfence" => {
                self.b.push(epitome_ir::module::Op::Fence { scope: None, ordering: epitome_ir::module::Ordering::SeqCst }, None);
                let z = self.void_const();
                Ok(Some(Val { v: z, ty: self.l.types.void() }))
            }
            "__builtin_ia32_bsrsi" | "__builtin_ia32_bsrdi" if args.len() == 1 => {
                // The index of the highest set bit: width - 1 - leading zeros.
                let bits: u8 = if name.ends_with("di") { 64 } else { 32 };
                let ty = self.l.types.int(bits, true);
                let v = self.rvalue(args[0])?;
                let v = self.convert(v, ty)?;
                let it = self.irt(ty);
                let i1 = self.b.module().types.int(1);
                let f = self.b.module().declare(&format!("llvm.ctlz.i{}", bits), it, &[it, i1], false);
                let no = self.b.const_int(i1, 0);
                let lz = self.b.call(f, &[v.v, no]).unwrap();
                let top = self.b.const_int(it, bits as i64 - 1);
                Ok(Some(Val { v: self.b.sub(top, lz), ty }))
            }
            "__builtin_trap" | "__builtin_abort" => {
                let void = self.b.module().types.void();
                let f = self.b.module().declare("llvm.trap", void, &[], false);
                self.b.call(f, &[]);
                let z = self.void_const();
                Ok(Some(Val { v: z, ty: self.l.types.void() }))
            }
            "__builtin_prefetch" => {
                for &a in args {
                    self.rvalue(a)?;
                }
                let z = self.void_const();
                Ok(Some(Val { v: z, ty: self.l.types.void() }))
            }
            "__builtin_assume_aligned" if !args.is_empty() => {
                let p = self.rvalue(args[0])?;
                for &a in &args[1..] {
                    self.rvalue(a)?;
                }
                Ok(Some(p))
            }
            "__builtin_object_size" => {
                for &a in args {
                    self.rvalue(a)?;
                }
                let u = self.l.types.ulong();
                Ok(Some(self.iconst(u, -1)))
            }
            "__builtin_choose_expr" if args.len() == 3 => {
                let c = self.l.const_eval(args[0])?;
                Ok(Some(self.rvalue(if c != 0 { args[1] } else { args[2] })?))
            }
            "__builtin_alloca" | "__builtin_alloca_with_align" if !args.is_empty() => {
                let n = self.rvalue(args[0])?;
                let u = self.l.types.ulong();
                let n = self.convert(n, u)?;
                let (i8t, ptr, i64t) = {
                    let t = &mut self.b.module().types;
                    (t.int(8), t.ptr(0), t.int(64))
                };
                let _ = i64t;
                let v = self.b.push(epitome_ir::module::Op::Alloca { inalloca: false, ty: i8t, count: Some(n.v), align: epitome_ir::module::Align::new(16), addrspace: None }, Some(ptr)).unwrap();
                let vt = self.l.types.void();
                let p = self.l.types.ptr(vt);
                Ok(Some(Val { v, ty: p }))
            }
            "__builtin_nan" | "__builtin_nans" | "__builtin_nanf" | "__builtin_nansf" => {
                for &a in args {
                    self.rvalue(a)?;
                }
                let float = name.ends_with('f');
                let ty = self.l.types.float(if float { 32 } else { 64 });
                let it = self.irt(ty);
                Ok(Some(Val { v: self.b.const_float(it, f64::NAN), ty }))
            }
            "__builtin_inf" | "__builtin_inff" | "__builtin_huge_val" | "__builtin_huge_valf" => {
                let float = name.ends_with('f');
                let ty = self.l.types.float(if float { 32 } else { 64 });
                let it = self.irt(ty);
                Ok(Some(Val { v: self.b.const_float(it, f64::INFINITY), ty }))
            }
            "__builtin_popcount" | "__builtin_popcountl" | "__builtin_popcountll" | "__builtin_clz" | "__builtin_clzl" | "__builtin_clzll" | "__builtin_ctz" | "__builtin_ctzl" | "__builtin_ctzll"
            | "__builtin_ffs" | "__builtin_ffsl" | "__builtin_ffsll" | "__builtin_parity" | "__builtin_parityl" | "__builtin_parityll"
                if args.len() == 1 =>
            {
                let bits: u8 = if name.ends_with('l') { 64 } else { 32 };
                let uty = self.l.types.int(bits, false);
                let v = self.rvalue(args[0])?;
                let v = self.convert(v, uty)?;
                let it = self.irt(uty);
                let i1 = self.b.module().types.int(1);
                let kind = &name["__builtin_".len()..].trim_end_matches('l');
                let r = match *kind {
                    "popcount" | "parity" => {
                        let f = self.b.module().declare(&format!("llvm.ctpop.i{}", bits), it, &[it], false);
                        let c = self.b.call(f, &[v.v]).unwrap();
                        if *kind == "parity" {
                            let one = self.b.const_int(it, 1);
                            self.b.and(c, one)
                        } else {
                            c
                        }
                    }
                    "clz" | "ctz" | "ffs" => {
                        let f = self.b.module().declare(&format!("llvm.{}.i{}", if *kind == "clz" { "ctlz" } else { "cttz" }, bits), it, &[it, i1], false);
                        let no = self.b.const_int(i1, 0);
                        let c = self.b.call(f, &[v.v, no]).unwrap();
                        if *kind == "ffs" {
                            // 0 if the argument is 0, else the index of the lowest set bit plus one.
                            let one = self.b.const_int(it, 1);
                            let plus = self.b.add(c, one);
                            let zero = self.b.const_int(it, 0);
                            let is0 = self.b.icmp(ICmpPred::Eq, v.v, zero);
                            self.b.select(is0, zero, plus)
                        } else {
                            c
                        }
                    }
                    _ => unreachable!(),
                };
                let int = self.int_ty();
                let r = self.convert(Val { v: r, ty: uty }, int)?;
                Ok(Some(r))
            }
            "__builtin_abs" | "__builtin_labs" | "__builtin_llabs" if args.len() == 1 => {
                let ty = self.l.types.int(if name == "__builtin_abs" { 32 } else { 64 }, true);
                let v = self.rvalue(args[0])?;
                let v = self.convert(v, ty)?;
                let it = self.irt(ty);
                let z = self.b.const_int(it, 0);
                let neg = self.b.sub(z, v.v);
                let isneg = self.b.icmp(ICmpPred::Slt, v.v, z);
                Ok(Some(Val { v: self.b.select(isneg, neg, v.v), ty }))
            }
            "__builtin_add_overflow" | "__builtin_sub_overflow" | "__builtin_mul_overflow" | "__builtin_sadd_overflow" | "__builtin_uadd_overflow" | "__builtin_ssub_overflow" | "__builtin_usub_overflow"
            | "__builtin_smul_overflow" | "__builtin_umul_overflow" | "__builtin_saddl_overflow" | "__builtin_uaddl_overflow" | "__builtin_smull_overflow" | "__builtin_umull_overflow"
                if args.len() == 3 =>
            {
                let res = self.rvalue(args[2])?;
                let Some(rt) = self.l.types.pointee(res.ty) else { return self.fail("the overflow result must be a pointer") };
                let (a, b) = (self.rvalue(args[0])?, self.rvalue(args[1])?);
                // The operation is done in the type of the result; checking against a wider type is not supported.
                let (a, b) = (self.convert(a, rt)?, self.convert(b, rt)?);
                let it = self.irt(rt);
                let signed = self.l.types.is_signed(rt);
                let op = if name.contains("add") { "add" } else if name.contains("sub") { "sub" } else { "mul" };
                let i1 = self.b.module().types.int(1);
                let st = self.b.module().types.struct_of(&[it, i1]);
                let bits = self.bits_of(rt);
                let f = self.b.module().declare(&format!("llvm.{}{}.with.overflow.i{}", if signed { "s" } else { "u" }, op, bits), st, &[it, it], false);
                let r = self.b.call(f, &[a.v, b.v]).unwrap();
                let val = self.b.extract_value(r, &[0]);
                let ov = self.b.extract_value(r, &[1]);
                self.b.store(val, res.v);
                Ok(Some(self.bool_to_int(ov)))
            }
            _ => Ok(None),
        }
    }
}

impl<'l, 'a, 'm> Fx<'l, 'a, 'm> {
    /// Check an expression without generating code for it (`sizeof`, `__builtin_constant_p`).
    fn rvalue_discard(&mut self, e: Option<NodeId>) -> Res {
        if let Some(e) = e {
            let cp = self.b.checkpoint();
            let r = self.rvalue(e);
            self.b.rollback(cp);
            r?;
        }
        Ok(())
    }
}

/// GCC's `__atomic_*` and `__sync_*` builtins.
impl<'l, 'a, 'm> Fx<'l, 'a, 'm> {
    fn ordering_of(&mut self, e: Option<NodeId>) -> Res<epitome_ir::module::Ordering> {
        use epitome_ir::module::Ordering as O;
        let Some(e) = e else { return Ok(O::SeqCst) };
        Ok(match self.l.const_eval(e).unwrap_or(5) {
            0 => O::Monotonic,
            1 | 2 => O::Acquire,
            3 => O::Release,
            4 => O::AcqRel,
            _ => O::SeqCst,
        })
    }

    /// The failure ordering of a compare-and-exchange may not be a release.
    fn failure_ordering(o: epitome_ir::module::Ordering) -> epitome_ir::module::Ordering {
        use epitome_ir::module::Ordering as O;
        match o {
            O::Release => O::Monotonic,
            O::AcqRel => O::Acquire,
            x => x,
        }
    }

    fn atomic_builtin(&mut self, name: &str, args: &[NodeId]) -> Res<Option<Val>> {
        use epitome_ir::module::{Atomic, Ordering as O, Op, RmwOp};
        let seq = O::SeqCst;
        let base = name.trim_start_matches("__atomic_").trim_start_matches("__sync_");
        let is_sync = name.starts_with("__sync_");
        // Fences and queries take no pointer.
        match base {
            "thread_fence" | "signal_fence" | "synchronize" => {
                let ord = if is_sync { seq } else { self.ordering_of(args.first().copied())? };
                self.b.push(Op::Fence { scope: if base == "signal_fence" { Some(b"singlethread".to_vec().into_boxed_slice()) } else { None }, ordering: ord }, None);
                let z = self.void_const();
                return Ok(Some(Val { v: z, ty: self.l.types.void() }));
            }
            "always_lock_free" | "is_lock_free" => {
                let int = self.int_ty();
                return Ok(Some(self.iconst(int, 1)));
            }
            _ => {}
        }
        if args.is_empty() {
            return Ok(None);
        }
        let p = self.rvalue(args[0])?;
        let Some(elem) = self.l.types.pointee(p.ty).map(|t| self.l.types.strip_atomic(t)) else { return self.fail("an atomic operation needs a pointer") };
        let size = self.l.types.size_of(elem).unwrap_or(0);
        if !self.l.types.is_scalar(elem) || !matches!(size, 1 | 2 | 4 | 8) {
            return self.fail("an atomic operation on this type is not supported yet");
        }
        let it = self.irt(elem);
        let align = epitome_ir::module::Align::new(size);
        let order_arg = |k: usize| args.get(k).copied();
        let rmw = |this: &mut Self, op: RmwOp, v: Val, ord: O| -> Val {
            let r = this.b.push(Op::AtomicRmw { op, volatile: false, elementwise: false, ptr: p.v, value: v.v, scope: None, ordering: ord, align }, Some(it)).unwrap();
            Val { v: r, ty: elem }
        };
        // `__atomic_X_n(ptr, value, order)` or `__sync_X(ptr, value)`.
        let value_arg = |this: &mut Self, k: usize| -> Res<Val> {
            let v = this.rvalue(args[k])?;
            this.convert(v, elem)
        };
        match base {
            "load_n" | "load" => {
                let ord = self.ordering_of(order_arg(if base == "load" { 2 } else { 1 }))?;
                let r = self.b.push(Op::Load { volatile: false, atomic: Some(Atomic { elementwise: false, scope: None, ordering: ord }), ptr: p.v, align }, Some(it)).unwrap();
                if base == "load" {
                    let dst = self.rvalue(args[1])?;
                    self.b.store(r, dst.v);
                    let z = self.void_const();
                    return Ok(Some(Val { v: z, ty: self.l.types.void() }));
                }
                Ok(Some(Val { v: r, ty: elem }))
            }
            "store_n" | "store" => {
                let ord = self.ordering_of(order_arg(2))?;
                let v = if base == "store" {
                    let src = self.rvalue(args[1])?;
                    Val { v: self.b.load(it, src.v), ty: elem }
                } else {
                    value_arg(self, 1)?
                };
                self.b.push(Op::Store { volatile: false, atomic: Some(Atomic { elementwise: false, scope: None, ordering: ord }), value: v.v, ptr: p.v, align }, None);
                let z = self.void_const();
                Ok(Some(Val { v: z, ty: self.l.types.void() }))
            }
            "exchange_n" | "exchange" => {
                let ord = self.ordering_of(order_arg(if base == "exchange" { 3 } else { 2 }))?;
                if base == "exchange" {
                    let src = self.rvalue(args[1])?;
                    let v = Val { v: self.b.load(it, src.v), ty: elem };
                    let old = rmw(self, RmwOp::Xchg, v, ord);
                    let dst = self.rvalue(args[2])?;
                    self.b.store(old.v, dst.v);
                    let z = self.void_const();
                    return Ok(Some(Val { v: z, ty: self.l.types.void() }));
                }
                let v = value_arg(self, 1)?;
                Ok(Some(rmw(self, RmwOp::Xchg, v, ord)))
            }
            "lock_test_and_set" => {
                let v = value_arg(self, 1)?;
                Ok(Some(rmw(self, RmwOp::Xchg, v, O::Acquire)))
            }
            "lock_release" => {
                let z = self.iconst_of(elem, 0);
                self.b.push(Op::Store { volatile: false, atomic: Some(Atomic { elementwise: false, scope: None, ordering: O::Release }), value: z.v, ptr: p.v, align }, None);
                let v = self.void_const();
                Ok(Some(Val { v, ty: self.l.types.void() }))
            }
            "compare_exchange_n" | "compare_exchange" | "bool_compare_and_swap" | "val_compare_and_swap" => {
                let (expected_ptr, success, failure);
                let desired;
                if is_sync {
                    let old = value_arg(self, 1)?;
                    desired = value_arg(self, 2)?;
                    let tmp = self.alloca(elem);
                    self.b.store(old.v, tmp);
                    expected_ptr = tmp;
                    success = seq;
                    failure = seq;
                } else {
                    let e = self.rvalue(args[1])?;
                    expected_ptr = e.v;
                    desired = if base == "compare_exchange" {
                        let d = self.rvalue(args[2])?;
                        Val { v: self.b.load(it, d.v), ty: elem }
                    } else {
                        value_arg(self, 2)?
                    };
                    success = self.ordering_of(order_arg(4))?;
                    failure = Self::failure_ordering(self.ordering_of(order_arg(5))?);
                }
                let weak = !is_sync && self.l.const_eval(args[3]).unwrap_or(0) != 0;
                let expected = self.b.load(it, expected_ptr);
                let i1 = self.b.module().types.int(1);
                let st = self.b.module().types.struct_of(&[it, i1]);
                let r = self.b.push(Op::CmpXchg { weak, volatile: false, ptr: p.v, cmp: expected, new: desired.v, scope: None, success, failure, align }, Some(st)).unwrap();
                let old = self.b.extract_value(r, &[0]);
                let ok = self.b.extract_value(r, &[1]);
                if base == "val_compare_and_swap" {
                    return Ok(Some(Val { v: old, ty: elem }));
                }
                if !is_sync {
                    // On failure, the value found goes back in `*expected`.
                    let (fail_bb, end) = (self.b.new_block("cas.fail"), self.b.new_block("cas.end"));
                    self.b.cond_br(ok, end, fail_bb);
                    self.b.at(fail_bb);
                    self.b.store(old, expected_ptr);
                    self.b.br(end);
                    self.b.at(end);
                }
                Ok(Some(self.bool_to_int(ok)))
            }
            _ => {
                // `fetch_add`, `add_fetch`, `fetch_and_add` and the rest.
                let (op_name, returns_new) = if let Some(rest) = base.strip_prefix("fetch_and_") {
                    (rest, false)
                } else if let Some(rest) = base.strip_prefix("fetch_") {
                    (rest, false)
                } else if let Some(rest) = base.strip_suffix("_and_fetch") {
                    (rest, true)
                } else if let Some(rest) = base.strip_suffix("_fetch") {
                    (rest, true)
                } else {
                    return Ok(None);
                };
                let op = match op_name {
                    "add" => RmwOp::Add,
                    "sub" => RmwOp::Sub,
                    "and" => RmwOp::And,
                    "or" => RmwOp::Or,
                    "xor" => RmwOp::Xor,
                    "nand" => RmwOp::Nand,
                    _ => return Ok(None),
                };
                let v = value_arg(self, 1)?;
                let ord = if is_sync { seq } else { self.ordering_of(order_arg(2))? };
                let old = rmw(self, op, v, ord);
                if !returns_new {
                    return Ok(Some(old));
                }
                let new = match op {
                    RmwOp::Add => self.b.add(old.v, v.v),
                    RmwOp::Sub => self.b.sub(old.v, v.v),
                    RmwOp::And => self.b.and(old.v, v.v),
                    RmwOp::Or => self.b.or(old.v, v.v),
                    RmwOp::Xor => self.b.xor(old.v, v.v),
                    _ => {
                        let a = self.b.and(old.v, v.v);
                        let m = self.b.const_int(it, -1);
                        self.b.xor(a, m)
                    }
                };
                Ok(Some(Val { v: new, ty: elem }))
            }
        }
    }

    fn iconst_of(&mut self, ty: CTy, v: i64) -> Val {
        self.iconst(ty, v)
    }
}

/// The string literal that is all of a braced initializer list, if it is: `{ "abc" }`.
fn lone_string(ast: &crate::ast::Ast, list: NodeId) -> Option<NodeId> {
    let [item] = ast.children(list) else { return None };
    let v = match ast.kind(*item) {
        Kind::InitItem => {
            let k = ast.children(*item);
            if k.len() != 1 {
                return None;
            }
            k[0]
        }
        _ => *item,
    };
    (ast.kind(v) == Kind::StringLit).then_some(v)
}

/// `int a[] = {1,2,3}` is `int a[3]`; `char s[] = "ab"` is `char s[3]`.
fn complete_array_type(l: &mut Lowerer<'_>, ty: CTy, init: NodeId) -> Res<CTy> {
    let TyKind::Array(e, None) = l.types.kind(ty).clone() else { return Ok(ty) };
    let ast = l.ast;
    let n = match ast.kind(init) {
        Kind::StringLit => string_literal(ast, init).map(|(_, u)| u.len() as u64 + 1).map_err(|m| super::LowerError { loc: ast.loc(init), msg: m })?,
        // `char s[] = { "abc" }` is the string.
        Kind::InitList if lone_string(ast, init).is_some() && l.types.is_integer(e) => {
            let s = lone_string(ast, init).unwrap();
            string_literal(ast, s).map(|(_, u)| u.len() as u64 + 1).map_err(|m| super::LowerError { loc: ast.loc(s), msg: m })?
        }
        Kind::InitList => {
            let mut max = 0u64;
            let mut i = 0u64;
            for &item in ast.children(init) {
                let k = ast.children(item);
                if k.len() == 2 && ast.kind(k[0]) == Kind::Designation {
                    if let Some(&d) = ast.children(k[0]).first() {
                        if matches!(ast.kind(d), Kind::DesigIndex | Kind::DesigRange) {
                            let last = *ast.children(d).last().unwrap();
                            i = l.const_eval(last)? as u64;
                        }
                    }
                }
                i += 1;
                max = max.max(i);
            }
            max
        }
        _ => return Ok(ty),
    };
    Ok(l.types.array(e, Some(n)))
}

// ---- globals ----

struct GlobalSink<'x, 'a> {
    l: &'x mut Lowerer<'a>,
    m: &'x mut Module,
    bytes: Vec<u8>,
    relocs: Vec<(u64, Target, i64)>,
}

impl<'x, 'a> GlobalSink<'x, 'a> {
    fn put(&mut self, off: u64, size: u64, v: u128) {
        for i in 0..size as usize {
            self.bytes[off as usize + i] = (v >> (8 * i)) as u8;
        }
    }

    /// The address a pointer constant expression stands for.
    fn address(&mut self, e: NodeId) -> Res<Option<(Target, i64)>> {
        let ast = self.l.ast;
        let kids = ast.children(e);
        match ast.kind(e) {
            Kind::Paren => self.address(kids[0]),
            Kind::Cast => self.address(kids[1]),
            Kind::StringLit => {
                let (kind, units) = string_literal(ast, e).map_err(|m| super::LowerError { loc: ast.loc(e), msg: m })?;
                let g = self.string_global_data(string_data(kind, &units), kind.width());
                Ok(Some((Target::Global(g), 0)))
            }
            Kind::Name => {
                let s = ast.tokens_of(e)[0].sym();
                match self.l.lookup(s).cloned() {
                    Some(Ent::Func { .. }) => Ok(Some((Target::Global(self.l.func_global(self.m, s)?), 0))),
                    Some(Ent::Var { ptr, ty }) if self.l.types.is_array(ty) || self.l.types.is_func(ty) => Ok(self.global_of(ptr).map(|g| (Target::Global(g), 0))),
                    _ => Ok(None),
                }
            }
            Kind::Unary if ast.tokens_of(kids[0])[0].text() == "&" => self.lvalue_address(kids[1]),
            Kind::CompoundLit => self.lvalue_address(e),
            Kind::Binary => {
                let op = ast.tokens_of(kids[1])[0].text();
                if op != "+" && op != "-" {
                    return Ok(None);
                }
                // `pointer + n`, `pointer - n` and `n + pointer`, the offset scaled by the size of
                // what the pointer points to.
                let (p, n) = if op == "+" && self.address(kids[0])?.is_none() { (kids[2], kids[0]) } else { (kids[0], kids[2]) };
                let Some((t, add)) = self.address(p)? else { return Ok(None) };
                let Ok(n) = self.l.const_eval(n) else { return Ok(None) };
                let Some(elem) = self.pointee_size(p) else { return Ok(None) };
                Ok(Some((t, add + if op == "+" { n } else { -n } * elem)))
            }
            _ => Ok(None),
        }
    }

    /// The size of what the pointer (or array) expression `e` points to or holds.
    fn pointee_size(&mut self, e: NodeId) -> Option<i64> {
        let ast = self.l.ast;
        let kids = ast.children(e);
        let target = match ast.kind(e) {
            Kind::Paren => return self.pointee_size(kids[0]),
            Kind::Binary => return self.pointee_size(kids[0]),
            // The address of an object: points to that object.
            Kind::Unary if ast.tokens_of(kids[0])[0].text() == "&" => self.l.static_type(kids[1])?,
            Kind::Cast => {
                let t = self.l.type_name(kids[0]).ok()?;
                self.l.types.pointee(t)?
            }
            _ => {
                // An array decays to a pointer to its element.
                let t = self.l.static_type(e)?;
                self.l.types.pointee(t)?
            }
        };
        self.l.types.size_of(target).map(|n| n as i64)
    }

    fn lvalue_address(&mut self, e: NodeId) -> Res<Option<(Target, i64)>> {
        let ast = self.l.ast;
        let kids = ast.children(e);
        match ast.kind(e) {
            Kind::Paren => self.lvalue_address(kids[0]),
            Kind::Name => {
                let s = ast.tokens_of(e)[0].sym();
                match self.l.lookup(s).cloned() {
                    Some(Ent::Var { ptr, .. }) => Ok(self.global_of(ptr).map(|g| (Target::Global(g), 0))),
                    Some(Ent::Func { .. }) => Ok(Some((Target::Global(self.l.func_global(self.m, s)?), 0))),
                    _ => Ok(None),
                }
            }
            Kind::Member => {
                let Some((t, a)) = self.lvalue_address(kids[0])? else { return Ok(None) };
                let Some(ty) = self.l.static_type(kids[0]) else { return Ok(None) };
                let name = ast.tokens_of(kids[1])[0].sym();
                let Some((_, off)) = self.l.types.find_member(ty, name) else { return Ok(None) };
                Ok(Some((t, a + off as i64)))
            }
            Kind::Index => {
                let Some((t, a)) = self.lvalue_address(kids[0])? else { return Ok(None) };
                let Some(ty) = self.l.static_type(kids[0]) else { return Ok(None) };
                let Some(el) = self.l.types.pointee(ty) else { return Ok(None) };
                let Ok(i) = self.l.const_eval(kids[1]) else { return Ok(None) };
                Ok(Some((t, a + i * self.l.types.size_of(el).unwrap_or(1) as i64)))
            }
            Kind::StringLit => self.address(e),
            // A compound literal at file scope has static storage: a global of its own.
            Kind::CompoundLit => {
                let tk = ast.children(kids[0]);
                let (base, _) = self.l.specs(tk[0])?;
                let ty = self.l.derive(base, tk.get(1).copied())?.0;
                self.l.nstatic += 1;
                let name = format!(".compound.{}", self.l.nstatic);
                let g = self.l.emit_global(self.m, &name, ty, Some(kids[1]), Linkage::Internal, Storage::default())?;
                Ok(Some((Target::Global(g), 0)))
            }
            _ => Ok(None),
        }
    }

    fn global_of(&self, v: Value) -> Option<GlobalId> {
        if let Value::Const(c) = v {
            if let ConstKind::Global(g) = self.m.constant(c).kind {
                return Some(g);
            }
        }
        None
    }

    fn string_global(&mut self, bytes: &[u8]) -> GlobalId {
        let mut data = bytes.to_vec();
        data.push(0);
        self.string_global_data(data, 1)
    }

    /// A read-only global of these bytes (the null already in them), aligned to `align`.
    fn string_global_data(&mut self, data: Vec<u8>, align: u64) -> GlobalId {
        self.l.nstr += 1;
        let name = format!(".str.{}", self.l.nstr);
        let i8t = self.m.types.int(8);
        let at = self.m.types.array(data.len() as u64, i8t);
        let init = self.m.const_bytes(&data);
        Global::builder(&name).ty(at).init(init).constant().linkage(Linkage::Private).align(align).build(self.m)
    }

    fn float_value(&mut self, e: NodeId) -> Res<f64> {
        let ast = self.l.ast;
        let kids = ast.children(e);
        match ast.kind(e) {
            Kind::Number => {
                let t = ast.tokens_of(e)[0].text().to_ascii_lowercase().replace('\'', "");
                let t = t.trim_end_matches(|c| c == 'f' || c == 'l');
                if let Ok(v) = t.parse::<f64>() {
                    return Ok(v);
                }
                Ok(self.l.const_eval(e)? as f64)
            }
            Kind::Paren => self.float_value(kids[0]),
            Kind::Cast => self.float_value(kids[1]),
            Kind::Unary => {
                let v = self.float_value(kids[1])?;
                match ast.tokens_of(kids[0])[0].text() {
                    "-" => Ok(-v),
                    _ => Ok(v),
                }
            }
            Kind::Binary => {
                let (a, b) = (self.float_value(kids[0])?, self.float_value(kids[2])?);
                match ast.tokens_of(kids[1])[0].text() {
                    "+" => Ok(a + b),
                    "-" => Ok(a - b),
                    "*" => Ok(a * b),
                    "/" => Ok(a / b),
                    o => self.l.err(e, format!("`{}` in a constant", o)),
                }
            }
            _ => Ok(self.l.const_eval(e)? as f64),
        }
    }
}

impl<'x, 'a> Sink for GlobalSink<'x, 'a> {
    fn types(&mut self) -> &mut super::CTypes {
        &mut self.l.types
    }

    fn lowerer(&mut self) -> &mut Lowerer<'_> {
        unsafe { std::mem::transmute::<&mut Lowerer<'a>, &mut Lowerer<'_>>(&mut *self.l) }
    }

    fn scalar(&mut self, off: u64, ty: CTy, bits: Option<(u32, u32)>, e: NodeId) -> Res {
        let ty = self.l.types.strip_atomic(ty);
        let size = self.l.types.size_of(ty).unwrap_or(0);
        match self.l.types.kind(ty).clone() {
            TyKind::Float { bits: fb } => {
                let v = self.float_value(e)?;
                if fb == 32 {
                    self.put(off, 4, (v as f32).to_bits() as u128);
                } else if fb == 64 {
                    self.put(off, 8, v.to_bits() as u128);
                } else {
                    return self.l.err(e, "long double initializers are not supported yet");
                }
                Ok(())
            }
            TyKind::Ptr(_) => {
                if let Some((t, add)) = self.address(e)? {
                    self.relocs.push((off, t, add));
                    return Ok(());
                }
                let v = self.l.const_eval(e)?;
                self.put(off, 8, v as u64 as u128);
                Ok(())
            }
            _ => {
                // An integer; an address cast to one is not a constant we can place.
                let v = self.l.const_eval(e)?;
                let v = self.l.wrap_to(v, ty);
                match bits {
                    Some((boff, width)) => {
                        let mask: u128 = if width >= 64 { u64::MAX as u128 } else { (1u128 << width) - 1 };
                        let mut cur: u128 = 0;
                        for i in 0..size as usize {
                            cur |= (self.bytes[off as usize + i] as u128) << (8 * i);
                        }
                        cur = (cur & !(mask << boff)) | (((v as u64 as u128) & mask) << boff);
                        self.put(off, size, cur);
                    }
                    None => self.put(off, size, v as u64 as u128),
                }
                Ok(())
            }
        }
    }

    fn string(&mut self, off: u64, size: u64, bytes: &[u8]) -> Res {
        for (i, b) in bytes.iter().take(size as usize).enumerate() {
            self.bytes[off as usize + i] = *b;
        }
        Ok(())
    }

    fn copy(&mut self, _off: u64, _ty: CTy, e: NodeId) -> Res {
        self.l.err(e, "a global struct cannot be initialized from a value yet")
    }

    fn type_of(&mut self, e: NodeId) -> Res<CTy> {
        match self.l.static_type(e) {
            Some(t) => Ok(t),
            None => {
                let v = self.l.types.void();
                Ok(v)
            }
        }
    }

    fn fail<T>(&self, e: NodeId, msg: &str) -> Res<T> {
        self.l.err(e, msg)
    }
}

impl<'a> Lowerer<'a> {
    /// The type of a simple expression without lowering it: names, members, indexes.
    pub(crate) fn static_type(&mut self, e: NodeId) -> Option<CTy> {
        let ast = self.ast;
        let kids = ast.children(e);
        match ast.kind(e) {
            Kind::Paren => self.static_type(kids[0]),
            Kind::Name => match self.lookup(ast.tokens_of(e)[0].sym())? {
                Ent::Var { ty, .. } | Ent::ExternVar { ty, .. } => Some(*ty),
                _ => None,
            },
            Kind::Member => {
                let t = self.static_type(kids[0])?;
                let name = ast.tokens_of(kids[1])[0].sym();
                self.types.find_member(t, name).map(|m| m.0.ty)
            }
            Kind::Index => {
                let t = self.static_type(kids[0])?;
                self.types.pointee(t)
            }
            Kind::Arrow => {
                let t = self.static_type(kids[0])?;
                let r = self.types.pointee(t)?;
                let name = ast.tokens_of(kids[1])[0].sym();
                self.types.find_member(r, name).map(|m| m.0.ty)
            }
            Kind::Unary if ast.tokens_of(kids[0])[0].text() == "*" => {
                let t = self.static_type(kids[1])?;
                self.types.pointee(t)
            }
            Kind::Cast => self.type_name(kids[0]).ok(),
            Kind::StringLit => {
                let (kind, units) = string_literal(ast, e).ok()?;
                let c = self.string_elem(kind);
                Some(self.types.array(c, Some(units.len() as u64 + 1)))
            }
            Kind::CharLit => Some(self.types.int(32, true)),
            Kind::Number => {
                let t = ast.tokens_of(e)[0].text();
                if t == "nullptr" {
                    let v = self.types.void();
                    return Some(self.types.ptr(v));
                }
                if t == "true" || t == "false" {
                    return Some(self.types.boolean());
                }
                if t.contains('.') {
                    Some(self.types.float(64))
                } else {
                    Some(self.types.int(32, true))
                }
            }
            _ => None,
        }
    }

    /// The type of a character of a string with this prefix: char (char8_t, unsigned char, in C23 for
    /// `u8`), char16_t, char32_t, wchar_t.
    pub(crate) fn string_elem(&mut self, kind: StrKind) -> CTy {
        match kind {
            StrKind::Narrow => self.types.char(),
            StrKind::Utf8 if self.std.c23() => self.types.int(8, false),
            StrKind::Utf8 => self.types.char(),
            StrKind::Utf16 => self.types.int(16, false),
            StrKind::Utf32 => self.types.int(32, false),
            StrKind::Wide => self.types.int(32, true),
        }
    }

    /// The IR function for `s`, declared on first use.
    pub(crate) fn func_global(&mut self, m: &mut Module, s: Sym) -> Res<GlobalId> {
        let Some(Ent::Func { ty, gid, linkage }) = self.lookup(s).cloned() else { return Err(super::LowerError { loc: Default::default(), msg: format!("`{}` is not a function", s.as_str()) }) };
        if let Some(g) = gid {
            return Ok(g);
        }
        let TyKind::Func(f) = self.types.kind(ty).clone() else { unreachable!() };
        let abi = self.abi_of(&mut m.types, &f);
        let (ret, params) = self.ir_signature(&mut m.types, &f, &abi);
        let ps: Vec<_> = params.iter().map(|p| p.0).collect();
        let g = m.declare(s.as_str(), ret, &ps, f.variadic);
        m.globals[g.index()].props.linkage = linkage;
        if let Some(Ent::Func { gid, .. }) = self.lookup_mut(s) {
            *gid = Some(g);
        }
        if let Some(def) = self.deferred.remove(&s) {
            self.queue.push(def);
        }
        Ok(g)
    }

    /// Define the global `name` of type `ty` with initializer `init` (or zero).
    pub(crate) fn emit_global(&mut self, m: &mut Module, name: &str, ty: CTy, init: Option<NodeId>, linkage: Linkage, st: Storage) -> Res<GlobalId> {
        self.emit_global_in(m, name, ty, init, linkage, st, None)
    }

    /// `emit_global`, or with `reuse` the global an earlier declaration made, given its type and
    /// initializer now (`int a[]; int a[3] = {1, 2, 3};`).
    pub(crate) fn emit_global_in(&mut self, m: &mut Module, name: &str, ty: CTy, init: Option<NodeId>, linkage: Linkage, st: Storage, reuse: Option<GlobalId>) -> Res<GlobalId> {
        let ty = match init {
            Some(i) => complete_array_type(self, ty, i)?,
            None => ty,
        };
        let Some((size, align)) = self.types.size_align(ty) else { return Err(super::LowerError { loc: Default::default(), msg: format!("`{}` has an incomplete type", name) }) };
        if st.align != 0 && st.align < align {
            return Err(super::LowerError { loc: Default::default(), msg: format!("`{}`: an alignment of {} is less strict than the type's {}", name, st.align, align) });
        }
        let align = align.max(st.align);
        let ast = self.ast;
        let mut sink = GlobalSink { l: self, m, bytes: vec![0; size as usize], relocs: vec![] };
        if let Some(i) = init {
            let mut w = Walker { s: &mut sink, ast };
            w.init(0, ty, i)?;
        }
        let GlobalSink { bytes, mut relocs, .. } = sink;
        relocs.sort_by_key(|r| r.0);
        // The initializer: runs of bytes, with the addresses between them.
        let i8t = m.types.int(8);
        let ptr = m.types.ptr(0);
        let mut fields: Vec<epitome_ir::types::TypeId> = Vec::new();
        let mut parts: Vec<ConstId> = Vec::new();
        let mut at = 0usize;
        let chunk = |m: &mut Module, from: usize, to: usize, fields: &mut Vec<_>, parts: &mut Vec<ConstId>| {
            if to > from {
                let at = m.types.array((to - from) as u64, i8t);
                let Value::Const(c) = m.const_bytes(&bytes[from..to]) else { unreachable!() };
                fields.push(at);
                parts.push(c);
            }
        };
        for (off, Target::Global(g), add) in &relocs {
            let off = *off as usize;
            if off % 8 != 0 || off < at {
                return Err(super::LowerError { loc: Default::default(), msg: format!("`{}`: an address in an unaligned place", name) });
            }
            chunk(m, at, off, &mut fields, &mut parts);
            let base = m.global_value(*g);
            let Value::Const(mut c) = base else { unreachable!() };
            if *add != 0 {
                let off_v = m.types.int(64);
                let idx = m.const_int(off_v, *add);
                let Value::Const(ic) = idx else { unreachable!() };
                c = m.consts.intern(Constant { ty: ptr, kind: ConstKind::Expr(epitome_ir::module::ConstExpr::Gep { flags: Default::default(), inrange: None, source_ty: i8t, ptr: c, indices: vec![ic] }) });
            }
            fields.push(ptr);
            parts.push(c);
            at = off + 8;
        }
        chunk(m, at, bytes.len(), &mut fields, &mut parts);
        let (gty, init_v) = if relocs.is_empty() {
            let at = m.types.array(size, i8t);
            if bytes.iter().all(|b| *b == 0) { (at, m.const_zero(at)) } else { (at, m.const_bytes(&bytes)) }
        } else {
            let st = m.types.struct_of(&fields);
            (st, Value::Const(m.consts.intern(Constant { ty: st, kind: ConstKind::Struct(parts) })))
        };
        let g = match reuse {
            Some(g) => {
                let Value::Const(c) = init_v else { unreachable!() };
                if let epitome_ir::module::GlobalKind::Variable(var) = &mut m.globals[g.index()].kind {
                    var.ty = gty;
                    var.init = Some(c);
                    var.align = Some(align);
                }
                g
            }
            None => Global::builder(name).ty(gty).init(init_v).linkage(linkage).align(align).build(m),
        };
        if st.thread {
            m.globals[g.index()].props.thread_local = Some(epitome_ir::module::ThreadLocal::GeneralDynamic);
        }
        Ok(g)
    }

    /// A global variable at file scope: define it, or note it if `extern`.
    pub(crate) fn global_variable(&mut self, m: &mut Module, name: Sym, ty: CTy, init: Option<NodeId>, st: Storage) -> Res {
        let here = |msg: String| Err(super::LowerError { loc: Default::default(), msg });
        if st.register {
            return here(format!("`{}`: an object at file scope is not register", name.as_str()));
        }
        if st.inline {
            return here(format!("`{}`: inline applies to functions only", name.as_str()));
        }
        if let Some(Ent::Var { ty: old, .. } | Ent::ExternVar { ty: old, .. }) = self.declared_here(name) {
            if !self.compatible(*old, ty) {
                return here(format!("conflicting types for `{}`", name.as_str()));
            }
        }
        if st.extern_ && init.is_none() {
            self.declare_global_name(name, Ent::ExternVar { ty, thread: st.thread });
            return Ok(());
        }
        // `constexpr int N = 4;` is a constant, usable in constant expressions.
        if let (true, Some(i)) = (st.constexpr_, init) {
            let u = self.types.unqual(ty);
            if self.types.is_integer(u) && self.ast.kind(i) != Kind::InitList {
                let v = self.const_eval(i)?;
                self.declare_global_name(name, Ent::Const(v, u));
                return Ok(());
            }
        }
        let ty = match init {
            Some(i) => complete_array_type(self, ty, i)?,
            None => ty,
        };
        // A tentative definition of an incomplete array is an array of one (if nothing completes it);
        // the name keeps the incomplete type until then.
        let declared = ty;
        let ty = match self.types.kind(ty).clone() {
            TyKind::Array(e, None) => self.types.array(e, Some(1)),
            _ => ty,
        };
        let linkage = if st.static_ { Linkage::Internal } else { Linkage::External };
        // An earlier declaration made the global: a later one with an initializer or that completes an
        // array type gives it its final type and value; one that adds nothing leaves it.
        let mut reuse = None;
        if init.is_some() && !self.initialized.contains_key(&name) {
            self.initialized.insert(name, ());
        } else if init.is_some() {
            return here(format!("redefinition of `{}`", name.as_str()));
        }
        if let Some(Ent::Var { ptr, ty: old }) = self.declared_here(name).cloned() {
            let completes = matches!((self.types.kind(old), self.types.kind(ty)), (TyKind::Array(_, a), TyKind::Array(_, b)) if a != b);
            if init.is_none() && !completes {
                return Ok(());
            }
            if let Value::Const(c) = ptr {
                if let ConstKind::Global(g) = m.constant(c).kind {
                    reuse = Some(g);
                }
            }
        }
        let g = self.emit_global_in(m, name.as_str(), ty, init, linkage, st, reuse)?;
        let ptr = m.global_value(g);
        self.declare_global_name(name, Ent::Var { ptr, ty: declared_or(self, declared, ty, init) });
        Ok(())
    }
}

/// The type a name keeps for a global: the incomplete array type as declared, if nothing completed it
/// (no initializer), else the type emitted.
fn declared_or(l: &Lowerer<'_>, declared: CTy, emitted: CTy, init: Option<NodeId>) -> CTy {
    if init.is_none() && matches!(l.types.kind(declared), TyKind::Array(_, None)) { declared } else { emitted }
}
