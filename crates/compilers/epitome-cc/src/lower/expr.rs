//! Expressions: rvalues, lvalues and conversions.

use super::ctype::TyKind;
use super::stmt::Fx;
use super::{CTy, Ent, Res};
use crate::ast::{Kind, NodeId};
use crate::pp::Sym;
use epitome_ir::module::{BinOp, BlockId, CastOp, FCmpPred, ICmpPred, Value};
use epitome_ir::types::TypeId;

/// An rvalue: for an aggregate, `v` is the address of a copy.
#[derive(Clone, Copy)]
pub(crate) struct Val {
    pub v: Value,
    pub ty: CTy,
}

/// An lvalue: where it is, and for a bit-field the bit offset and width in the unit at `addr`.
#[derive(Clone, Copy)]
pub(crate) struct Lv {
    pub addr: Value,
    pub ty: CTy,
    pub bits: Option<(u32, u32)>,
}

/// The value of a character constant: `'a'`, `'\n'`, `'ab'`, `L'x'`.
pub(crate) fn char_value(text: &str) -> Result<i64, String> {
    let q = text.find('\'').ok_or("bad character constant")?;
    let prefix = &text[..q];
    let body = &text[q + 1..text.len() - 1];
    let wide = matches!(prefix, "L" | "u" | "U");
    let units = decode(body, wide)?;
    if units.is_empty() {
        return Err("empty character constant".into());
    }
    Ok(match prefix {
        "L" => units[0] as i32 as i64,
        "u" => units[0] as u16 as i64,
        "U" => units[0] as i64,
        "u8" => units[0] as u8 as i64,
        _ if units.len() == 1 => units[0] as u8 as i8 as i64,
        _ => units.iter().fold(0u32, |v, u| (v << 8) | (*u & 0xff)) as i32 as i64,
    })
}

/// The characters of a string or character literal's body, escapes decoded: bytes, or code points if `wide`.
pub(crate) fn decode(body: &str, wide: bool) -> Result<Vec<u32>, String> {
    let mut out = Vec::new();
    let mut it = body.chars().peekable();
    while let Some(c) = it.next() {
        if c != '\\' {
            if wide {
                out.push(c as u32);
            } else {
                let mut buf = [0u8; 4];
                out.extend(c.encode_utf8(&mut buf).bytes().map(|b| b as u32));
            }
            continue;
        }
        let e = it.next().ok_or("bad escape")?;
        let v = match e {
            'n' => 10,
            't' => 9,
            'r' => 13,
            'a' => 7,
            'b' => 8,
            'f' => 12,
            'v' => 11,
            'e' | 'E' => 27,
            '\\' | '\'' | '"' | '?' => e as u32,
            '0'..='7' => {
                let mut v = e.to_digit(8).unwrap();
                for _ in 0..2 {
                    match it.peek().and_then(|c| c.to_digit(8)) {
                        Some(d) => {
                            v = v * 8 + d;
                            it.next();
                        }
                        None => break,
                    }
                }
                v
            }
            'x' => {
                let mut v = 0u32;
                while let Some(d) = it.peek().and_then(|c| c.to_digit(16)) {
                    v = v.wrapping_mul(16).wrapping_add(d);
                    it.next();
                }
                v
            }
            'u' | 'U' => {
                let n = if e == 'u' { 4 } else { 8 };
                let mut v = 0u32;
                for _ in 0..n {
                    v = v * 16 + it.next().and_then(|c| c.to_digit(16)).ok_or("bad universal character name")?;
                }
                // 6.4.3: not a control or basic character (but $, @ and `), nor a surrogate, nor past U+10FFFF.
                if (v < 0xA0 && !matches!(v, 0x24 | 0x40 | 0x60)) || (0xD800..=0xDFFF).contains(&v) || v > 0x10FFFF {
                    return Err(format!("universal character name {:#x} is not valid", v));
                }
                if !wide {
                    let mut buf = [0u8; 4];
                    if let Some(ch) = char::from_u32(v) {
                        out.extend(ch.encode_utf8(&mut buf).bytes().map(|b| b as u32));
                        continue;
                    }
                }
                v
            }
            other => other as u32,
        };
        out.push(v);
    }
    Ok(out)
}

impl<'l, 'a, 'm> Fx<'l, 'a, 'm> {
    // ---- small helpers ----

    pub(crate) fn irt(&mut self, t: CTy) -> TypeId {
        self.l.ir_ty(&mut self.b.module().types, t)
    }

    pub(crate) fn iconst(&mut self, ty: CTy, v: i64) -> Val {
        let it = self.irt(ty);
        Val { v: self.b.const_int(it, v), ty }
    }

    fn i64const(&mut self, v: i64) -> Value {
        let t = self.b.module().types.int(64);
        self.b.const_int(t, v)
    }

    pub(crate) fn int_ty(&mut self) -> CTy {
        self.l.types.int(32, true)
    }

    pub(crate) fn kind(&self, t: CTy) -> TyKind {
        self.l.types.kind(t).clone()
    }

    pub(crate) fn bits_of(&self, t: CTy) -> u32 {
        match self.l.types.kind(t) {
            TyKind::Bool => 8,
            TyKind::Int { bits, .. } | TyKind::Float { bits } => *bits as u32,
            TyKind::Ptr(_) => 64,
            _ => 0,
        }
    }

    pub(crate) fn null_ptr(&mut self) -> Value {
        let p = self.b.module().types.ptr(0);
        self.b.module().const_zero(p)
    }

    // ---- conversions ----

    /// Integer promotion.
    pub(crate) fn promote(&mut self, t: CTy) -> CTy {
        match self.kind(t) {
            TyKind::Bool => self.int_ty(),
            TyKind::Int { bits, .. } if bits < 32 => self.int_ty(),
            _ => t,
        }
    }

    /// The type both operands of an arithmetic operator are converted to.
    pub(crate) fn common(&mut self, a: CTy, b: CTy) -> CTy {
        if self.l.types.is_float(a) || self.l.types.is_float(b) {
            let (x, y) = (self.bits_of(a), self.bits_of(b));
            let fa = if self.l.types.is_float(a) { x } else { 0 };
            let fb = if self.l.types.is_float(b) { y } else { 0 };
            return self.l.types.float(fa.max(fb) as u8);
        }
        let (a, b) = (self.promote(a), self.promote(b));
        if a == b {
            return a;
        }
        let (TyKind::Int { bits: ba, signed: sa }, TyKind::Int { bits: bb, signed: sb }) = (self.kind(a), self.kind(b)) else { return a };
        if sa == sb {
            return if ba >= bb { a } else { b };
        }
        let ((us, ubits), (ss, sbits)) = if !sa { ((a, ba), (b, bb)) } else { ((b, bb), (a, ba)) };
        if ubits >= sbits {
            us
        } else {
            self.l.types.int(sbits, true)
        }
    }

    /// A truth value (`i1`) from a scalar.
    pub(crate) fn to_i1(&mut self, v: Val) -> Res<Value> {
        match self.kind(v.ty) {
            TyKind::Bool | TyKind::Int { .. } => {
                let t = self.irt(v.ty);
                let z = self.b.const_int(t, 0);
                Ok(self.b.icmp(ICmpPred::Ne, v.v, z))
            }
            TyKind::Ptr(_) => {
                let i = self.b.module().types.int(64);
                let n = self.b.cast(CastOp::PtrToInt, v.v, i);
                let z = self.b.const_int(i, 0);
                Ok(self.b.icmp(ICmpPred::Ne, n, z))
            }
            TyKind::Float { .. } => {
                let t = self.irt(v.ty);
                let z = self.b.const_float(t, 0.0);
                Ok(self.b.fcmp(FCmpPred::Une, v.v, z))
            }
            _ => self.fail("a scalar is needed here"),
        }
    }

    pub(crate) fn fail<T>(&self, msg: impl Into<String>) -> Res<T> {
        Err(super::LowerError { loc: self.here, msg: msg.into() })
    }

    pub(crate) fn convert(&mut self, v: Val, to: CTy) -> Res<Val> {
        if v.ty == to {
            return Ok(v);
        }
        let (fk, tk) = (self.kind(v.ty), self.kind(to));
        let tt = self.irt(to);
        let r = match (&fk, &tk) {
            (_, TyKind::Void) => return Ok(Val { v: v.v, ty: to }),
            (_, TyKind::Bool) => {
                let c = self.to_i1(v)?;
                self.b.zext(c, tt)
            }
            (TyKind::Bool | TyKind::Int { .. }, TyKind::Int { .. }) => {
                let (fb, tb) = (self.bits_of(v.ty), self.bits_of(to));
                if fb == tb {
                    v.v
                } else if tb < fb {
                    self.b.trunc(v.v, tt)
                } else if matches!(fk, TyKind::Int { signed: true, .. }) {
                    self.b.sext(v.v, tt)
                } else {
                    self.b.zext(v.v, tt)
                }
            }
            (TyKind::Bool | TyKind::Int { .. }, TyKind::Float { .. }) => {
                let signed = matches!(fk, TyKind::Int { signed: true, .. });
                self.b.cast(if signed { CastOp::SIToFP } else { CastOp::UIToFP }, v.v, tt)
            }
            (TyKind::Float { .. }, TyKind::Int { signed, .. }) => self.b.cast(if *signed { CastOp::FPToSI } else { CastOp::FPToUI }, v.v, tt),
            (TyKind::Float { bits: a }, TyKind::Float { bits: b }) => {
                if a == b {
                    v.v
                } else if a < b {
                    self.b.cast(CastOp::FPExt, v.v, tt)
                } else {
                    self.b.cast(CastOp::FPTrunc, v.v, tt)
                }
            }
            (TyKind::Ptr(_), TyKind::Ptr(_)) => v.v,
            (TyKind::Ptr(_), TyKind::Int { .. }) => {
                let i = self.b.module().types.int(64);
                let n = self.b.cast(CastOp::PtrToInt, v.v, i);
                if self.bits_of(to) == 64 { n } else { self.b.trunc(n, tt) }
            }
            (TyKind::Int { .. } | TyKind::Bool, TyKind::Ptr(_)) => {
                let i = self.b.module().types.int(64);
                let w = if self.bits_of(v.ty) == 64 {
                    v.v
                } else if matches!(fk, TyKind::Int { signed: true, .. }) {
                    self.b.sext(v.v, i)
                } else {
                    self.b.zext(v.v, i)
                };
                self.b.cast(CastOp::IntToPtr, w, tt)
            }
            (TyKind::Array(..) | TyKind::Func(_), TyKind::Ptr(_)) => v.v,
            (TyKind::Record(_), TyKind::Record(_)) if v.ty == to => v.v,
            _ => return self.fail(format!("cannot convert between these types")),
        };
        Ok(Val { v: r, ty: to })
    }

    // ---- memory ----

    /// An implicit conversion (assignment, initialisation, an argument, a return value): `convert`, after
    /// the constraints of 6.5.16.1 where the language is strict ISO C (GNU C only warns).
    pub(crate) fn implicit(&mut self, v: Val, to: CTy) -> Res<Val> {
        if !self.l.std.gnu() {
            self.check_implicit(v, to)?;
        }
        self.convert(v, to)
    }

    fn check_implicit(&mut self, v: Val, to: CTy) -> Res<()> {
        let t = &self.l.types;
        let (from, to) = (v.ty, t.strip_atomic(to));
        match (t.is_ptr(from), t.is_ptr(to)) {
            (true, true) => {
                let (fp, tp) = (t.pointee(from).unwrap(), t.pointee(to).unwrap());
                if t.quals(fp) & !t.quals(tp) != 0 {
                    return self.fail("the pointer target loses a qualifier");
                }
                let (fu, tu) = (t.unqual(fp), t.unqual(tp));
                if fu != tu && !t.is_void(fu) && !t.is_void(tu) {
                    return self.fail("incompatible pointer types");
                }
            }
            (true, false) if t.is_integer(to) && !matches!(t.kind(to), TyKind::Bool) => {
                return self.fail("a pointer converted to an integer without a cast");
            }
            (false, true) if t.is_integer(from) => {
                // Only the null pointer constant 0 converts to a pointer.
                let zero = self.is_zero_const(v.v);
                if !zero {
                    return self.fail("an integer converted to a pointer without a cast");
                }
            }
            _ => {}
        }
        Ok(())
    }

    /// `_Generic(controlling, type: expr, ..., default: expr)`: the association whose type is the
    /// controlling expression's type (after lvalue conversion); only that expression is evaluated.
    fn generic(&mut self, e: NodeId) -> Res<Val> {
        let ast = self.l.ast;
        let kids = ast.children(e);
        let t = self.type_of_expr(kids[0])?;
        let t = self.l.types.unqual(t);
        let t = match self.kind(t) {
            TyKind::Array(el, _) => self.l.types.ptr(el),
            TyKind::Func(_) => self.l.types.ptr(t),
            _ => self.l.types.strip_atomic(t),
        };
        let (mut chosen, mut default) = (None, None);
        let mut seen: Vec<CTy> = Vec::new();
        for &a in &kids[1..] {
            let ak = ast.children(a);
            self.here = ast.loc(a);
            if ak.len() == 1 {
                if default.is_some() {
                    return self.fail("two default associations in a generic selection");
                }
                default = Some(ak[0]);
            } else {
                let ty = self.type_name(ak[0])?;
                if seen.contains(&ty) {
                    return self.fail("two associations of a generic selection have the same type");
                }
                seen.push(ty);
                if ty == t && chosen.is_none() {
                    chosen = Some(ak[1]);
                }
            }
        }
        match chosen.or(default) {
            Some(x) => self.rvalue(x),
            None => {
                self.here = ast.loc(e);
                self.fail("no association of the generic selection matches")
            }
        }
    }

    fn is_zero_const(&mut self, v: Value) -> bool {
        use epitome_ir::module::ConstKind;
        let Value::Const(c) = v else { return false };
        match &self.b.module().constant(c).kind {
            ConstKind::Int(a) => a.is_zero(),
            ConstKind::Zero | ConstKind::Null => true,
            _ => false,
        }
    }

    /// An object assigned to, or incremented, is not `const`.
    fn check_modifiable(&mut self, ty: CTy) -> Res<()> {
        if self.l.types.quals(ty) & super::ctype::CONST != 0 {
            return self.fail("assignment of a read-only object");
        }
        Ok(())
    }

    /// The value an lvalue holds: of its type without qualifiers (lvalue conversion).
    pub(crate) fn load(&mut self, lv: Lv) -> Res<Val> {
        let v = self.load_raw(lv)?;
        Ok(Val { v: v.v, ty: self.l.types.unqual(v.ty) })
    }

    fn load_raw(&mut self, lv: Lv) -> Res<Val> {
        if let TyKind::Atomic(inner) = self.kind(lv.ty) {
            if !self.l.types.is_scalar(inner) {
                return self.fail("an atomic aggregate is not supported yet");
            }
            let size = self.l.types.size_of(inner).unwrap_or(0);
            let it = self.irt(inner);
            let ord = epitome_ir::module::Ordering::SeqCst;
            let v = self.b.push(epitome_ir::module::Op::Load { volatile: false, atomic: Some(epitome_ir::module::Atomic { elementwise: false, scope: None, ordering: ord }), ptr: lv.addr, align: epitome_ir::module::Align::new(size) }, Some(it)).unwrap();
            return Ok(Val { v, ty: inner });
        }
        match self.kind(lv.ty) {
            TyKind::Array(e, _) => {
                let p = self.l.types.ptr(e);
                Ok(Val { v: lv.addr, ty: p })
            }
            TyKind::Func(_) => {
                let p = self.l.types.ptr(lv.ty);
                Ok(Val { v: lv.addr, ty: p })
            }
            TyKind::Record(_) => Ok(Val { v: lv.addr, ty: lv.ty }),
            _ => {
                if let Some((off, width)) = lv.bits {
                    let it = self.irt(lv.ty);
                    let w = self.bits_of(lv.ty);
                    let raw = self.b.load(it, lv.addr);
                    let signed = self.l.types.is_signed(lv.ty);
                    let v = if signed {
                        let up = self.b.const_int(it, (w - off - width) as i64);
                        let shl = self.b.shl(raw, up);
                        let dn = self.b.const_int(it, (w - width) as i64);
                        self.b.ashr(shl, dn)
                    } else {
                        let sh = self.b.const_int(it, off as i64);
                        let s = self.b.lshr(raw, sh);
                        let mask = if width >= 64 { -1 } else { (1i64 << width) - 1 };
                        let mk = self.b.const_int(it, mask);
                        self.b.and(s, mk)
                    };
                    return Ok(Val { v, ty: lv.ty });
                }
                let it = self.irt(lv.ty);
                Ok(Val { v: self.b.load(it, lv.addr), ty: lv.ty })
            }
        }
    }

    /// Store `v` (already of the lvalue's type) in `lv`.
    pub(crate) fn store(&mut self, lv: Lv, v: Val) -> Res {
        if let TyKind::Atomic(inner) = self.kind(lv.ty) {
            let size = self.l.types.size_of(inner).unwrap_or(0);
            let c = self.convert(v, inner)?;
            let ord = epitome_ir::module::Ordering::SeqCst;
            self.b.push(epitome_ir::module::Op::Store { volatile: false, atomic: Some(epitome_ir::module::Atomic { elementwise: false, scope: None, ordering: ord }), value: c.v, ptr: lv.addr, align: epitome_ir::module::Align::new(size) }, None);
            return Ok(());
        }
        if self.l.types.is_record(lv.ty) {
            return self.copy_aggregate(lv.addr, v.v, lv.ty);
        }
        if let Some((off, width)) = lv.bits {
            let it = self.irt(lv.ty);
            let cur = self.b.load(it, lv.addr);
            let mask = if width >= 64 { -1i64 } else { (1i64 << width) - 1 };
            let mk = self.b.const_int(it, mask);
            let sh = self.b.const_int(it, off as i64);
            let masked = self.b.and(v.v, mk);
            let placed = self.b.shl(masked, sh);
            let hole = self.b.const_int(it, !(mask << off));
            let kept = self.b.and(cur, hole);
            let nv = self.b.or(kept, placed);
            self.b.store(nv, lv.addr);
            return Ok(());
        }
        self.b.store(v.v, lv.addr);
        Ok(())
    }

    pub(crate) fn copy_aggregate(&mut self, dst: Value, src: Value, ty: CTy) -> Res {
        let size = self.l.types.size_of(ty).unwrap_or(0) as i64;
        let (ptr, i64t, i1, void) = {
            let t = &mut self.b.module().types;
            (t.ptr(0), t.int(64), t.int(1), t.void())
        };
        let f = self.b.module().declare("llvm.memcpy.p0.p0.i64", void, &[ptr, ptr, i64t, i1], false);
        let n = self.b.const_int(i64t, size);
        let no = self.b.const_int(i1, 0);
        self.b.call(f, &[dst, src, n, no]);
        Ok(())
    }

    pub(crate) fn zero_memory(&mut self, dst: Value, size: i64) {
        let (ptr, i8t, i64t, i1, void) = {
            let t = &mut self.b.module().types;
            (t.ptr(0), t.int(8), t.int(64), t.int(1), t.void())
        };
        let f = self.b.module().declare("llvm.memset.p0.i64", void, &[ptr, i8t, i64t, i1], false);
        let z = self.b.const_int(i8t, 0);
        let n = self.b.const_int(i64t, size);
        let no = self.b.const_int(i1, 0);
        self.b.call(f, &[dst, z, n, no]);
    }

    /// The address `base + byte offset`.
    pub(crate) fn offset(&mut self, base: Value, off: u64) -> Value {
        if off == 0 {
            return base;
        }
        let i8t = self.b.module().types.int(8);
        let o = self.i64const(off as i64);
        self.b.gep(i8t, base, &[o])
    }

    // ---- rvalues ----

    pub(crate) fn rvalue(&mut self, e: NodeId) -> Res<Val> {
        self.here = self.l.ast.loc(e);
        let ast = self.l.ast;
        let kids = ast.children(e);
        match ast.kind(e) {
            Kind::Number => self.number(e),
            Kind::CharLit => {
                let text = ast.tokens_of(e)[0].text();
                let v = char_value(text).map_err(|m| super::LowerError { loc: ast.loc(e), msg: m })?;
                // The type: char8_t, char16_t and char32_t for u8, u and U (unsigned char, short,
                // int); wchar_t (int) for L; int for the rest.
                let t = match &text[..text.find('\'').unwrap_or(0)] {
                    "u8" => self.l.types.int(8, false),
                    "u" => self.l.types.int(16, false),
                    "U" => self.l.types.int(32, false),
                    _ => self.int_ty(),
                };
                Ok(self.iconst(t, v))
            }
            Kind::StringLit => {
                let lv = self.string_lv(e)?;
                self.load(lv)
            }
            Kind::Paren => self.rvalue(kids[0]),
            Kind::Generic => self.generic(e),
            Kind::Name => self.name_rvalue(e),
            Kind::Unary => self.unary(e),
            Kind::Postfix => self.incdec(kids[0], ast.tokens_of(kids[1])[0].text() == "++", true),
            Kind::Binary => self.binary(e),
            Kind::Assign => self.assign(e),
            Kind::Cond => self.conditional(e),
            Kind::Comma => {
                let n = kids.len();
                for &k in &kids[..n - 1] {
                    self.rvalue(k)?;
                }
                self.rvalue(kids[n - 1])
            }
            Kind::Cast => {
                let t = self.type_name(kids[0])?;
                self.here = ast.loc(e);
                if self.l.types.is_void(t) {
                    self.rvalue(kids[1])?;
                    let z = self.void_const();
                    return Ok(Val { v: z, ty: t });
                }
                let v = self.rvalue(kids[1])?;
                self.convert(v, t)
            }
            Kind::SizeofType | Kind::SizeofExpr | Kind::AlignofType => self.sizeof(e),
            Kind::Call => self.call(e),
            Kind::Index | Kind::Member | Kind::Arrow => {
                let lv = self.lvalue(e)?;
                self.load(lv)
            }
            Kind::CompoundLit => {
                let lv = self.compound_literal(e)?;
                self.load(lv)
            }
            Kind::StmtExpr => self.stmt_expr(e),
            Kind::VaArg => {
                let ap = self.rvalue(kids[0])?;
                let ty = self.type_name(kids[1])?;
                if self.l.types.is_record(ty) {
                    return self.fail("va_arg of a struct is not supported yet");
                }
                self.va_arg(ap.v, ty)
            }
            Kind::TypesCompatible => {
                let (a, b) = (self.type_name(kids[0])?, self.type_name(kids[1])?);
                let int = self.int_ty();
                Ok(self.iconst(int, (a == b) as i64))
            }
            Kind::Offsetof => {
                let mut ty = self.type_name(kids[0])?;
                let mut off: u64 = 0;
                for &k in &kids[1..] {
                    if ast.kind(k) == Kind::Name {
                        let name = ast.tokens_of(k)[0].sym();
                        let Some((m, o)) = self.l.types.find_member(ty, name) else { return self.fail(format!("no member `{}`", name.as_str())) };
                        off += o;
                        ty = m.ty;
                    } else {
                        let i = self.l.const_eval(k)?;
                        let Some(el) = self.l.types.pointee(ty) else { return self.fail("offsetof of an index into a non-array") };
                        off = (off as i64 + i * self.l.types.size_of(el).unwrap_or(1) as i64) as u64;
                        ty = el;
                    }
                }
                let u = self.l.types.ulong();
                Ok(self.iconst(u, off as i64))
            }
            Kind::LabelAddr => self.fail("address of a label is not supported yet"),
            k => self.fail(format!("{:?} is not supported yet", k)),
        }
    }

    pub(crate) fn void_const(&mut self) -> Value {
        let t = self.b.module().types.void();
        self.b.module().const_zero(t)
    }

    fn b_void(&mut self) -> TypeId {
        self.b.module().types.void()
    }

    /// `va_arg(ap, ty)` for the x86-64 System V `va_list`, which is
    /// `{ u32 gp_offset; u32 fp_offset; void *overflow_arg_area; void *reg_save_area; }`: take the
    /// next argument from the saved registers while there are some, else from the stack.
    fn va_arg(&mut self, ap: Value, ty: CTy) -> Res<Val> {
        let sse = self.l.types.is_float(ty);
        if !(sse && self.bits_of(ty) <= 64) && !self.l.types.is_integer(ty) && !self.l.types.is_ptr(ty) {
            return self.fail("va_arg of this type is not supported yet");
        }
        let (idx_ptr, limit, step) = if sse { (self.offset(ap, 4), 160, 16) } else { (ap, 40, 8) };
        let (i32t, i64t, ptr) = {
            let t = &mut self.b.module().types;
            (t.int(32), t.int(64), t.ptr(0))
        };
        let off = self.b.load(i32t, idx_ptr);
        let lim = self.b.const_int(i32t, limit);
        let fits = self.b.icmp(ICmpPred::Ule, off, lim);
        let (in_reg, in_mem, end) = (self.b.new_block("va.reg"), self.b.new_block("va.mem"), self.b.new_block("va.end"));
        self.b.cond_br(fits, in_reg, in_mem);
        self.b.at(in_reg);
        let reg_ptr = self.offset(ap, 16);
        let area = self.b.load(ptr, reg_ptr);
        let off64 = self.b.zext(off, i64t);
        let i8t = self.b.module().types.int(8);
        let a1 = self.b.gep(i8t, area, &[off64]);
        let st = self.b.const_int(i32t, step);
        let next = self.b.add(off, st);
        self.b.store(next, idx_ptr);
        self.b.br(end);
        self.b.at(in_mem);
        let ovf_ptr = self.offset(ap, 8);
        let ovf = self.b.load(ptr, ovf_ptr);
        let eight = self.b.const_int(i64t, 8);
        let nextp = self.b.gep(i8t, ovf, &[eight]);
        self.b.store(nextp, ovf_ptr);
        self.b.br(end);
        self.b.at(end);
        let addr = self.b.phi(ptr, &[(a1, in_reg), (ovf, in_mem)]);
        let it = self.irt(ty);
        Ok(Val { v: self.b.load(it, addr), ty })
    }

    fn number(&mut self, e: NodeId) -> Res<Val> {
        let t = self.l.ast.tokens_of(e)[0].text();
        match t {
            // (In C23 `true` and `false` have type bool.)
            "true" | "false" => {
                let b = self.l.types.boolean();
                return Ok(self.iconst(b, (t == "true") as i64));
            }
            "nullptr" => {
                let v = self.l.types.void();
                let p = self.l.types.ptr(v);
                return Ok(Val { v: self.null_ptr(), ty: p });
            }
            _ => {}
        }
        let lower = t.to_ascii_lowercase().replace('\'', "");
        let is_hex = lower.starts_with("0x");
        let is_float = if is_hex { lower.contains('p') || lower.contains('.') } else { lower.contains('.') || lower.contains('e') };
        if is_float {
            let (digits, bits) = if let Some(s) = lower.strip_suffix('f') {
                (s, 32)
            } else if let Some(s) = lower.strip_suffix('l') {
                // A long double constant (its value is kept to double precision).
                (s, 80)
            } else {
                (lower.as_str(), 64)
            };
            let v: f64 = if is_hex { parse_hex_float(digits).ok_or_else(|| super::LowerError { loc: self.here, msg: format!("bad number `{}`", t) })? } else { digits.parse().map_err(|_| super::LowerError { loc: self.here, msg: format!("bad number `{}`", t) })? };
            let ty = self.l.types.float(bits);
            let it = self.irt(ty);
            return Ok(Val { v: self.b.const_float(it, v), ty });
        }
        let Some((v, unsigned, longs)) = super::parse_int(t) else { return self.fail(format!("bad number `{}`", t)) };
        let decimal = !(lower.starts_with("0x") || lower.starts_with("0b") || (lower.len() > 1 && lower.starts_with('0')));
        // The first type in the list that holds the value.
        let fits = |bits: u32, signed: bool| if signed { v < (1u64 << (bits - 1)) } else { bits == 64 || v < (1u64 << bits) };
        let cands: &[(u32, bool)] = match (unsigned, longs > 0, decimal) {
            (false, false, true) => &[(32, true), (64, true)],
            (false, false, false) => &[(32, true), (32, false), (64, true), (64, false)],
            (true, false, _) => &[(32, false), (64, false)],
            (false, true, true) => &[(64, true)],
            (false, true, false) => &[(64, true), (64, false)],
            (true, true, _) => &[(64, false)],
        };
        let (bits, signed) = cands.iter().copied().find(|(b, s)| fits(*b, *s)).unwrap_or((64, false));
        let mut ty = self.l.types.int(bits as u8, signed);
        if longs > 1 && bits == 64 {
            ty = self.l.types.long_long(signed);
        }
        Ok(self.iconst(ty, v as i64))
    }

    fn name_rvalue(&mut self, e: NodeId) -> Res<Val> {
        let s = self.l.ast.tokens_of(e)[0].sym();
        match self.l.lookup(s).cloned() {
            Some(Ent::Const(v, t)) => Ok(self.iconst(t, v)),
            Some(Ent::Func { .. }) => {
                let (ty, g) = self.func_value(s)?;
                let p = self.l.types.ptr(ty);
                Ok(Val { v: g, ty: p })
            }
            _ => {
                let lv = self.lvalue(e)?;
                self.load(lv)
            }
        }
    }

    /// The address of function `s`, declaring it in the IR if this is the first use.
    pub(crate) fn func_value(&mut self, s: Sym) -> Res<(CTy, Value)> {
        let Some(Ent::Func { ty, gid, linkage }) = self.l.lookup(s).cloned() else { return self.fail("not a function") };
        let gid = match gid {
            Some(g) => g,
            None => {
                let g = self.l.func_global(self.b.module(), s)?;
                self.b.module().globals[g.index()].props.linkage = linkage;
                if let Some(Ent::Func { gid, .. }) = self.l.lookup_mut(s) {
                    *gid = Some(g);
                }
                g
            }
        };
        Ok((ty, self.b.module().global_value(gid)))
    }

    fn sizeof(&mut self, e: NodeId) -> Res<Val> {
        let ast = self.l.ast;
        let kids = ast.children(e);
        let ty = if ast.kind(e) == Kind::SizeofExpr { self.type_of_expr(kids[0])? } else { self.type_name(kids[0])? };
        self.here = ast.loc(e);
        // A variable length array: the size is known at run time.
        if ast.kind(e) != Kind::AlignofType && self.l.types.has_vla(ty) {
            let v = self.rt_size(ty)?;
            let u = self.l.types.ulong();
            return Ok(Val { v, ty: u });
        }
        let Some((s, a)) = self.l.types.size_align(ty) else {
            if self.l.types.is_void(ty) || self.l.types.is_func(ty) {
                // (GNU C gives `sizeof(void)` and `sizeof` a function the value 1.)
                if !self.l.std.gnu() {
                    return self.fail("sizeof of void or of a function");
                }
                let u = self.l.types.ulong();
                return Ok(self.iconst(u, 1));
            }
            return self.fail("sizeof of an incomplete type");
        };
        let u = self.l.types.ulong();
        Ok(self.iconst(u, if ast.kind(e) == Kind::AlignofType { a } else { s } as i64))
    }

    /// The type an expression has, without generating code for it.
    pub(crate) fn type_of_expr(&mut self, e: NodeId) -> Res<CTy> {
        let cp = self.b.checkpoint();
        let r = self.lvalue_or_rvalue_type(e);
        self.b.rollback(cp);
        r
    }

    fn lvalue_or_rvalue_type(&mut self, e: NodeId) -> Res<CTy> {
        match self.l.ast.kind(e) {
            Kind::Name | Kind::Index | Kind::Member | Kind::Arrow | Kind::StringLit | Kind::CompoundLit => {
                if let Kind::Name = self.l.ast.kind(e) {
                    let s = self.l.ast.tokens_of(e)[0].sym();
                    // (`__func__` is an array of char, not a pointer to it.)
                    let func_name = self.l.lookup(s).is_none() && matches!(s.as_str(), "__func__" | "__FUNCTION__" | "__PRETTY_FUNCTION__");
                    if !func_name && !matches!(self.l.lookup(s), Some(Ent::Var { .. } | Ent::ExternVar { .. } | Ent::Func { .. })) {
                        return Ok(self.rvalue(e)?.ty);
                    }
                }
                Ok(self.lvalue(e)?.ty)
            }
            Kind::Unary if self.l.ast.tokens_of(self.l.ast.children(e)[0])[0].text() == "*" => Ok(self.lvalue(e)?.ty),
            Kind::Paren => self.lvalue_or_rvalue_type(self.l.ast.children(e)[0]),
            _ => Ok(self.rvalue(e)?.ty),
        }
    }

    // ---- lvalues ----

    pub(crate) fn lvalue(&mut self, e: NodeId) -> Res<Lv> {
        self.here = self.l.ast.loc(e);
        let ast = self.l.ast;
        let kids = ast.children(e);
        match ast.kind(e) {
            Kind::Paren => self.lvalue(kids[0]),
            Kind::Name => {
                let s = ast.tokens_of(e)[0].sym();
                match self.l.lookup(s).cloned() {
                    Some(Ent::Var { ptr, ty }) => {
                        let addr = self.tls_address(ptr);
                        Ok(Lv { addr, ty, bits: None })
                    }
                    Some(Ent::ExternVar { ty, thread }) => {
                        let ptr = self.extern_global(s, ty, thread)?;
                        let addr = self.tls_address(ptr);
                        Ok(Lv { addr, ty, bits: None })
                    }
                    Some(Ent::Func { .. }) => {
                        let (ty, g) = self.func_value(s)?;
                        Ok(Lv { addr: g, ty, bits: None })
                    }
                    Some(_) => self.fail(format!("`{}` is not a variable", s.as_str())),
                    None => match s.as_str() {
                        "__func__" | "__FUNCTION__" | "__PRETTY_FUNCTION__" => {
                            if let Some(lv) = self.func_name {
                                return Ok(lv);
                            }
                            let name = self.fname.clone();
                            let lv = self.string_global(name.as_bytes())?;
                            self.func_name = Some(lv);
                            Ok(lv)
                        }
                        _ => self.fail(format!("`{}` is not declared", s.as_str())),
                    },
                }
            }
            Kind::StringLit => self.string_lv(e),
            Kind::Unary if ast.tokens_of(kids[0])[0].text() == "*" => {
                let p = self.rvalue(kids[1])?;
                let Some(t) = self.l.types.pointee(p.ty) else { return self.fail("dereference of a non-pointer") };
                Ok(Lv { addr: p.v, ty: t, bits: None })
            }
            Kind::Index => {
                let (a, i) = (self.rvalue(kids[0])?, self.rvalue(kids[1])?);
                // `i[a]` is `a[i]`.
                let (p, idx) = if self.l.types.is_ptr(a.ty) { (a, i) } else { (i, a) };
                let Some(t) = self.l.types.pointee(p.ty) else { return self.fail("subscript of a non-pointer") };
                let addr = self.ptr_add(p, idx, t)?;
                Ok(Lv { addr, ty: t, bits: None })
            }
            Kind::Member | Kind::Arrow => {
                let base = if ast.kind(e) == Kind::Member {
                    self.lvalue(kids[0])?
                } else {
                    let p = self.rvalue(kids[0])?;
                    let Some(t) = self.l.types.pointee(p.ty) else { return self.fail("-> of a non-pointer") };
                    Lv { addr: p.v, ty: t, bits: None }
                };
                self.here = ast.loc(e);
                let name = ast.tokens_of(kids[1])[0].sym();
                let Some((m, off)) = self.l.types.find_member(base.ty, name) else { return self.fail(format!("no member `{}`", name.as_str())) };
                let addr = self.offset(base.addr, off);
                Ok(Lv { addr, ty: m.ty, bits: m.bits.filter(|b| b.1 > 0) })
            }
            Kind::CompoundLit => self.compound_literal(e),
            Kind::Cast | Kind::Call | Kind::Assign | Kind::Cond | Kind::Comma | Kind::Binary | Kind::StmtExpr => {
                // An rvalue of aggregate type is already in memory.
                let v = self.rvalue(e)?;
                if self.l.types.is_record(v.ty) {
                    return Ok(Lv { addr: v.v, ty: v.ty, bits: None });
                }
                self.fail("not an lvalue")
            }
            _ => self.fail("not an lvalue"),
        }
    }

    /// `p + i` for a pointer `p` to `elem`.
    pub(crate) fn ptr_add(&mut self, p: Val, i: Val, elem: CTy) -> Res<Value> {
        let i64t = self.l.types.long();
        let idx = self.convert(i, i64t)?;
        // The elements are rows of a variable length array: the step is a run-time size.
        if self.l.types.has_vla(elem) {
            let stride = self.rt_size(elem)?;
            let off = self.b.mul(idx.v, stride);
            let i8t = self.b.module().types.int(8);
            return Ok(self.b.gep(i8t, p.v, &[off]));
        }
        let et = if self.l.types.is_void(elem) || self.l.types.is_func(elem) { self.b.module().types.int(8) } else { self.irt(elem) };
        Ok(self.b.gep(et, p.v, &[idx.v]))
    }

    // ---- operators ----

    fn unary(&mut self, e: NodeId) -> Res<Val> {
        let ast = self.l.ast;
        let kids = ast.children(e);
        let op = ast.tokens_of(kids[0])[0].text();
        match op {
            "&" => {
                let lv = self.lvalue(kids[1])?;
                if lv.bits.is_some() {
                    return self.fail("address of a bit-field");
                }
                if self.registers.contains(&lv.addr) {
                    return self.fail("address of a register object");
                }
                let p = self.l.types.ptr(lv.ty);
                Ok(Val { v: lv.addr, ty: p })
            }
            "*" => {
                let lv = self.lvalue(e)?;
                self.load(lv)
            }
            "++" | "--" => self.incdec(kids[1], op == "++", false),
            "+" | "-" | "~" => {
                let v = self.rvalue(kids[1])?;
                let t = self.promote(v.ty);
                let v = self.convert(v, t)?;
                let r = match (op, self.l.types.is_float(t)) {
                    ("+", _) => v.v,
                    ("-", true) => self.b.fneg(v.v),
                    ("-", false) => {
                        let it = self.irt(t);
                        let z = self.b.const_int(it, 0);
                        self.b.sub(z, v.v)
                    }
                    (_, true) => return self.fail("~ of a floating value"),
                    _ => {
                        let it = self.irt(t);
                        let m = self.b.const_int(it, -1);
                        self.b.xor(v.v, m)
                    }
                };
                Ok(Val { v: r, ty: t })
            }
            "!" => {
                let v = self.rvalue(kids[1])?;
                let c = self.to_i1(v)?;
                let t = self.int_ty();
                let it = self.irt(t);
                let i1 = self.b_i1();
                let one = self.b.const_int(i1, 1);
                let n = self.b.xor(c, one);
                Ok(Val { v: self.b.zext(n, it), ty: t })
            }
            _ => self.fail(format!("unary `{}` is not supported yet", op)),
        }
    }

    fn b_i1(&mut self) -> TypeId {
        self.b.module().types.int(1)
    }

    /// `++x`, `x++`, `--x`, `x--`.
    fn incdec(&mut self, target: NodeId, inc: bool, post: bool) -> Res<Val> {
        let lv = self.lvalue(target)?;
        self.check_modifiable(lv.ty)?;
        if let TyKind::Atomic(inner) = self.kind(lv.ty) {
            let (old, new) = self.atomic_update(lv, inner, |this, old| {
                let one = this.iconst_like(inner, 1);
                let res = this.arith(if inc { "+" } else { "-" }, old, one)?;
                this.convert(res, inner)
            })?;
            return Ok(if post { old } else { new });
        }
        let old = self.load(lv)?;
        let one = self.iconst_like(lv.ty, 1);
        let new = match self.kind(lv.ty) {
            TyKind::Ptr(p) => {
                let i64t = self.l.types.long();
                let d = self.iconst(i64t, if inc { 1 } else { -1 });
                let v = self.ptr_add(old, d, p)?;
                Val { v, ty: lv.ty }
            }
            _ => self.arith(if inc { "+" } else { "-" }, old, one)?,
        };
        let stored = self.convert(new, lv.ty)?;
        self.store(lv, stored)?;
        Ok(if post { old } else { stored })
    }

    /// An atomic read-modify-write of the object at `lv` (of atomic type, whose value type is `inner`):
    /// `f` makes the new value from the old; it is stored if nothing changed the object since the old
    /// one was read, else tried again. Returns the old and the new value.
    fn atomic_update(&mut self, lv: Lv, inner: CTy, mut f: impl FnMut(&mut Self, Val) -> Res<Val>) -> Res<(Val, Val)> {
        use epitome_ir::module::Ordering;
        let size = self.l.types.size_of(inner).unwrap_or(0);
        if !(self.l.types.is_integer(inner) || self.l.types.is_ptr(inner)) || !matches!(size, 1 | 2 | 4 | 8) {
            return self.fail("an atomic update of this type is not supported yet");
        }
        let it = self.irt(inner);
        let align = epitome_ir::module::Align::new(size);
        let slot = self.alloca(inner);
        let first = self.load(lv)?;
        self.b.store(first.v, slot);
        let (body, end) = (self.b.new_block("atomic.loop"), self.b.new_block("atomic.end"));
        self.b.br(body);
        self.b.at(body);
        let old = Val { v: self.b.load(it, slot), ty: inner };
        let new = f(self, old)?;
        let i1 = self.b.module().types.int(1);
        let st = self.b.module().types.struct_of(&[it, i1]);
        let r = self.b.push(epitome_ir::module::Op::CmpXchg { weak: false, volatile: false, ptr: lv.addr, cmp: old.v, new: new.v, scope: None, success: Ordering::SeqCst, failure: Ordering::SeqCst, align }, Some(st)).unwrap();
        let seen = self.b.extract_value(r, &[0]);
        let ok = self.b.extract_value(r, &[1]);
        self.b.store(seen, slot);
        self.b.cond_br(ok, end, body);
        self.b.at(end);
        Ok((old, new))
    }

    fn iconst_like(&mut self, ty: CTy, v: i64) -> Val {
        if self.l.types.is_float(ty) {
            let it = self.irt(ty);
            Val { v: self.b.const_float(it, v as f64), ty }
        } else if self.l.types.is_ptr(ty) {
            let t = self.int_ty();
            self.iconst(t, v)
        } else {
            self.iconst(ty, v)
        }
    }

    fn binary(&mut self, e: NodeId) -> Res<Val> {
        let ast = self.l.ast;
        let kids = ast.children(e);
        let op = ast.tokens_of(kids[1])[0].text();
        match op {
            "&&" | "||" => return self.logical(kids[0], kids[2], op == "&&"),
            _ => {}
        }
        let a = self.rvalue(kids[0])?;
        let b = self.rvalue(kids[2])?;
        self.here = ast.loc(e);
        self.arith(op, a, b)
    }

    /// A binary operator on two rvalues.
    pub(crate) fn arith(&mut self, op: &str, a: Val, b: Val) -> Res<Val> {
        let (ta, tb) = (a.ty, b.ty);
        let (pa, pb) = (self.l.types.is_ptr(ta), self.l.types.is_ptr(tb));
        // These have integer operands.
        if matches!(op, "<<" | ">>" | "&" | "|" | "^" | "%") && !(pa || pb) && !self.l.types.is_vector(ta) && !self.l.types.is_vector(tb) {
            if !self.l.types.is_integer(ta) || !self.l.types.is_integer(tb) {
                return self.fail(format!("the operands of `{}` have integer type", op));
            }
        }
        // Pointers.
        if pa || pb {
            match op {
                "+" | "-" if pa && !pb && self.l.types.is_integer(tb) => {
                    let elem = self.l.types.pointee(ta).unwrap();
                    let idx = if op == "-" { self.negate(b)? } else { b };
                    let v = self.ptr_add(a, idx, elem)?;
                    return Ok(Val { v, ty: ta });
                }
                "+" if pb && !pa && self.l.types.is_integer(ta) => {
                    let elem = self.l.types.pointee(tb).unwrap();
                    let v = self.ptr_add(b, a, elem)?;
                    return Ok(Val { v, ty: tb });
                }
                "-" if pa && pb => {
                    let elem = self.l.types.pointee(ta).unwrap();
                    let size = self.l.types.size_of(elem).unwrap_or(1).max(1) as i64;
                    let i64t = self.b.module().types.int(64);
                    let (x, y) = (self.b.cast(CastOp::PtrToInt, a.v, i64t), self.b.cast(CastOp::PtrToInt, b.v, i64t));
                    let d = self.b.sub(x, y);
                    let s = self.i64const(size);
                    let q = self.b.sdiv(d, s);
                    let lt = self.l.types.long();
                    return Ok(Val { v: q, ty: lt });
                }
                "==" | "!=" | "<" | ">" | "<=" | ">=" => {
                    // A pointer and an integer: only ==, != and the null pointer constant (strict ISO C).
                    if !self.l.std.gnu() && pa != pb {
                        let int = if pa { b } else { a };
                        let null = self.is_zero_const(int.v);
                        if !(matches!(op, "==" | "!=") && null) {
                            return self.fail("comparison between a pointer and an integer");
                        }
                    }
                    let i64t = self.b.module().types.int(64);
                    let lt = self.l.types.long();
                    let ia = if pa { self.b.cast(CastOp::PtrToInt, a.v, i64t) } else { self.convert(a, lt)?.v };
                    let ib = if pb { self.b.cast(CastOp::PtrToInt, b.v, i64t) } else { self.convert(b, lt)?.v };
                    let pred = match op {
                        "==" => ICmpPred::Eq,
                        "!=" => ICmpPred::Ne,
                        "<" => ICmpPred::Ult,
                        ">" => ICmpPred::Ugt,
                        "<=" => ICmpPred::Ule,
                        _ => ICmpPred::Uge,
                    };
                    let c = self.b.icmp(pred, ia, ib);
                    return Ok(self.bool_to_int(c));
                }
                _ => return self.fail(format!("`{}` on pointers", op)),
            }
        }
        if !self.l.types.is_arith(ta) || !self.l.types.is_arith(tb) {
            return self.fail(format!("`{}` needs numbers", op));
        }
        // Shifts: the result has the promoted type of the left operand.
        if op == "<<" || op == ">>" {
            let t = self.promote(ta);
            let x = self.convert(a, t)?;
            let y = self.convert(b, t)?;
            let r = if op == "<<" {
                self.b.shl(x.v, y.v)
            } else if self.l.types.is_signed(t) {
                self.b.ashr(x.v, y.v)
            } else {
                self.b.lshr(x.v, y.v)
            };
            return Ok(Val { v: r, ty: t });
        }
        let t = self.common(ta, tb);
        let (x, y) = (self.convert(a, t)?, self.convert(b, t)?);
        let float = self.l.types.is_float(t);
        let signed = self.l.types.is_signed(t);
        if matches!(op, "==" | "!=" | "<" | ">" | "<=" | ">=") {
            let c = if float {
                let pred = match op {
                    "==" => FCmpPred::Oeq,
                    "!=" => FCmpPred::Une,
                    "<" => FCmpPred::Olt,
                    ">" => FCmpPred::Ogt,
                    "<=" => FCmpPred::Ole,
                    _ => FCmpPred::Oge,
                };
                self.b.fcmp(pred, x.v, y.v)
            } else {
                let pred = match (op, signed) {
                    ("==", _) => ICmpPred::Eq,
                    ("!=", _) => ICmpPred::Ne,
                    ("<", true) => ICmpPred::Slt,
                    ("<", false) => ICmpPred::Ult,
                    (">", true) => ICmpPred::Sgt,
                    (">", false) => ICmpPred::Ugt,
                    ("<=", true) => ICmpPred::Sle,
                    ("<=", false) => ICmpPred::Ule,
                    (_, true) => ICmpPred::Sge,
                    (_, false) => ICmpPred::Uge,
                };
                self.b.icmp(pred, x.v, y.v)
            };
            return Ok(self.bool_to_int(c));
        }
        let bop = match (op, float, signed) {
            ("+", true, _) => BinOp::FAdd,
            ("+", false, _) => BinOp::Add,
            ("-", true, _) => BinOp::FSub,
            ("-", false, _) => BinOp::Sub,
            ("*", true, _) => BinOp::FMul,
            ("*", false, _) => BinOp::Mul,
            ("/", true, _) => BinOp::FDiv,
            ("/", false, true) => BinOp::SDiv,
            ("/", false, false) => BinOp::UDiv,
            ("%", true, _) => return self.fail("% of floating values"),
            ("%", false, true) => BinOp::SRem,
            ("%", false, false) => BinOp::URem,
            ("&", false, _) => BinOp::And,
            ("|", false, _) => BinOp::Or,
            ("^", false, _) => BinOp::Xor,
            (o, _, _) => return self.fail(format!("`{}` is not supported here", o)),
        };
        Ok(Val { v: self.b.binary(bop, x.v, y.v), ty: t })
    }

    fn negate(&mut self, v: Val) -> Res<Val> {
        let it = self.irt(v.ty);
        let z = self.b.const_int(it, 0);
        Ok(Val { v: self.b.sub(z, v.v), ty: v.ty })
    }

    /// An `i1` as the `int` 0 or 1.
    pub(crate) fn bool_to_int(&mut self, c: Value) -> Val {
        let t = self.int_ty();
        let it = self.irt(t);
        Val { v: self.b.zext(c, it), ty: t }
    }

    fn logical(&mut self, a: NodeId, b: NodeId, and: bool) -> Res<Val> {
        let av = self.rvalue(a)?;
        let ac = self.to_i1(av)?;
        let from = self.b.current_block().unwrap();
        let rhs = self.b.new_block(if and { "and.rhs" } else { "or.rhs" });
        let end = self.b.new_block(if and { "and.end" } else { "or.end" });
        if and {
            self.b.cond_br(ac, rhs, end);
        } else {
            self.b.cond_br(ac, end, rhs);
        }
        self.b.at(rhs);
        let bv = self.rvalue(b)?;
        let bc = self.to_i1(bv)?;
        let rhs_end = self.b.current_block().unwrap();
        self.b.br(end);
        self.b.at(end);
        let i1 = self.b_i1();
        let short = self.b.const_int(i1, if and { 0 } else { 1 });
        let phi = self.b.phi(i1, &[(short, from), (bc, rhs_end)]);
        Ok(self.bool_to_int(phi))
    }

    fn conditional(&mut self, e: NodeId) -> Res<Val> {
        let ast = self.l.ast;
        let kids = ast.children(e);
        let (c, then_e, else_e) = match kids.len() {
            3 => (kids[0], Some(kids[1]), kids[2]),
            _ => (kids[0], None, kids[1]),
        };
        let cv = self.rvalue(c)?;
        let cc = self.to_i1(cv)?;
        let tb = self.b.new_block("cond.then");
        let eb = self.b.new_block("cond.else");
        let end = self.b.new_block("cond.end");
        self.b.cond_br(cc, tb, eb);
        // The result type is that of the two arms, so find out the second's before converting the first.
        self.b.at(tb);
        let tv = match then_e {
            Some(t) => self.rvalue(t)?,
            None => cv,
        };
        let t_end = self.b.current_block().unwrap();
        self.b.at(eb);
        let ev = self.rvalue(else_e)?;
        let e_end = self.b.current_block().unwrap();
        let ty = if self.l.types.is_arith(tv.ty) && self.l.types.is_arith(ev.ty) {
            self.common(tv.ty, ev.ty)
        } else if self.l.types.is_ptr(tv.ty) && !self.l.types.is_ptr(ev.ty) {
            tv.ty
        } else if self.l.types.is_ptr(ev.ty) && !self.l.types.is_ptr(tv.ty) {
            ev.ty
        } else if self.l.types.is_void(tv.ty) {
            tv.ty
        } else if self.l.types.is_ptr(tv.ty) {
            // Prefer the pointer to a known type over `void *`.
            if matches!(self.l.types.pointee(tv.ty).map(|p| self.l.types.is_void(p)), Some(true)) { ev.ty } else { tv.ty }
        } else {
            tv.ty
        };
        if self.l.types.is_void(ty) {
            self.b.at(t_end);
            self.b.br(end);
            self.b.at(e_end);
            self.b.br(end);
            self.b.at(end);
            let z = self.void_const();
            return Ok(Val { v: z, ty });
        }
        self.b.at(t_end);
        let tvc = self.convert(tv, ty)?;
        let t_end = self.b.current_block().unwrap();
        self.b.br(end);
        self.b.at(e_end);
        let evc = self.convert(ev, ty)?;
        let e_end = self.b.current_block().unwrap();
        self.b.br(end);
        self.b.at(end);
        let it = self.irt(ty);
        let it = if self.l.types.is_record(ty) { self.b.module().types.ptr(0) } else { it };
        Ok(Val { v: self.b.phi(it, &[(tvc.v, t_end), (evc.v, e_end)]), ty })
    }

    /// `a = b`, `a += b`, ...
    fn assign(&mut self, e: NodeId) -> Res<Val> {
        let ast = self.l.ast;
        let kids = ast.children(e);
        let op = ast.tokens_of(kids[1])[0].text();
        // Evaluate the right side first for `=`, as the order is unspecified and this avoids a reload.
        let lv = self.lvalue(kids[0])?;
        self.check_modifiable(lv.ty)?;
        if op == "=" {
            let r = self.rvalue(kids[2])?;
            self.here = ast.loc(e);
            let c = self.implicit(r, self.l.types.strip_atomic(lv.ty))?;
            self.store(lv, c)?;
            return Ok(c);
        }
        if let TyKind::Atomic(inner) = self.kind(lv.ty) {
            // `a op= b` on an atomic object: read, compute and swap in until nothing came between.
            let r = self.rvalue(kids[2])?;
            self.here = ast.loc(e);
            let bin = op[..op.len() - 1].to_string();
            let (_, new) = self.atomic_update(lv, inner, |this, old| {
                let res = this.arith(&bin, old, r)?;
                this.convert(res, inner)
            })?;
            return Ok(new);
        }
        let r = self.rvalue(kids[2])?;
        self.here = ast.loc(e);
        let old = self.load(lv)?;
        let bin = &op[..op.len() - 1];
        let res = if self.l.types.is_ptr(old.ty) { self.arith(bin, old, r)? } else { self.arith(bin, old, r)? };
        let c = self.convert(res, lv.ty)?;
        self.store(lv, c)?;
        Ok(c)
    }

    // ---- calls ----

    fn call(&mut self, e: NodeId) -> Res<Val> {
        let ast = self.l.ast;
        let kids = ast.children(e);
        let mut callee = kids[0];
        // Builtins that are not calls.
        if ast.kind(callee) == Kind::Name {
            if let Some(v) = self.builtin(e, ast.tokens_of(callee)[0].text(), &kids[1..])? {
                return Ok(v);
            }
        }
        // `__builtin_X` that the compiler does not know is the library's `X`, if that is declared.
        let forwarded: Option<Sym> = if ast.kind(callee) == Kind::Name {
            let s = ast.tokens_of(callee)[0].sym();
            match s.as_str().strip_prefix("__builtin_") {
                Some(rest) if self.l.lookup(s).is_none() => {
                    let r = Sym::new(rest);
                    if matches!(self.l.lookup(r), Some(Ent::Func { .. })) { Some(r) } else { self.libm_fallback(rest).map(|_| r) }
                }
                _ => None,
            }
        } else {
            None
        };
        if let Some(r) = forwarded {
            // Rewrite as a call of `r`: look it up under that name.
            return self.call_named(e, r, &kids[1..]);
        }
        let _ = &mut callee;
        let (fty, target): (CTy, Option<Value>) = match ast.kind(callee) {
            Kind::Name if matches!(self.l.lookup(ast.tokens_of(callee)[0].sym()), Some(Ent::Func { .. })) => {
                let (t, _) = self.func_value(ast.tokens_of(callee)[0].sym())?;
                (t, None)
            }
            _ => {
                let p = self.rvalue(callee)?;
                let Some(t) = self.l.types.pointee(p.ty).filter(|t| self.l.types.is_func(*t)) else { return self.fail("call of something that is not a function") };
                (t, Some(p.v))
            }
        };
        self.emit_call(e, fty, target, ast.tokens_of(callee)[0].sym(), &kids[1..])
    }

    /// The call itself: arguments passed as the function's convention says, and the result gathered.
    /// `target` is the function's address for a call through a pointer, else the function is `name`.
    fn emit_call(&mut self, e: NodeId, fty: CTy, target: Option<Value>, name: Sym, args: &[NodeId]) -> Res<Val> {
        use super::abi::Pass;
        use epitome_ir::module::{Attr, Op};
        let TyKind::Func(ft) = self.kind(fty) else { return self.fail("not a function") };
        let abi = self.l.abi_of(&mut self.b.module().types, &ft);
        if args.len() < ft.params.len() || (!ft.variadic && args.len() > ft.params.len()) {
            return self.fail("wrong number of arguments");
        }
        let mut ir_args: Vec<Value> = Vec::new();
        let mut attrs: Vec<(usize, Attr)> = Vec::new();
        let mut sret_tmp = None;
        if let Pass::Indirect { ty } = abi.ret {
            let tmp = self.alloca(ft.ret);
            attrs.push((0, Attr::Type { name: "sret".into(), ty }));
            ir_args.push(tmp);
            sret_tmp = Some(tmp);
        }
        for (i, &a) in args.iter().enumerate() {
            let v = self.rvalue(a)?;
            match abi.params.get(i) {
                Some(Pass::Own) => {
                    let c = self.implicit(v, ft.params[i])?;
                    ir_args.push(c.v);
                }
                Some(Pass::Direct(pieces)) => {
                    if v.ty != ft.params[i] {
                        return self.fail("a struct argument of another type");
                    }
                    // Copy to a slot with room for whole pieces, then load them.
                    let slot = self.pieces_slot(v.ty, pieces);
                    self.copy_aggregate(slot, v.v, v.ty)?;
                    for (off, t) in pieces {
                        let at = self.offset(slot, *off);
                        ir_args.push(self.b.load(*t, at));
                    }
                }
                Some(Pass::Indirect { ty }) => {
                    if v.ty != ft.params[i] {
                        return self.fail("a struct argument of another type");
                    }
                    attrs.push((ir_args.len(), Attr::Type { name: "byval".into(), ty: *ty }));
                    ir_args.push(v.v);
                }
                None => {
                    if self.l.types.is_record(v.ty) {
                        return self.fail("a struct among the variable arguments is not supported yet");
                    }
                    let p = self.promote_arg(v)?;
                    ir_args.push(p.v);
                }
            }
        }
        self.here = self.l.ast.loc(e);
        let got = match target {
            None => {
                let g = match self.l.lookup(name) {
                    Some(Ent::Func { gid: Some(g), .. }) => *g,
                    _ => return self.fail("function not declared in the IR"),
                };
                self.b.call(g, &ir_args)
            }
            Some(p) => {
                let it = self.irt(fty);
                self.b.call_indirect(it, p, &ir_args)
            }
        };
        if !attrs.is_empty() {
            if let Some(bb) = self.b.current_block() {
                let f = self.b.function_mut();
                let last = *f.blocks[bb.index()].insts.last().expect("the call");
                if let Op::Call(c) = &mut f.insts[last.index()].op {
                    for (k, a) in attrs {
                        c.args[k].attrs.push(a);
                    }
                }
            }
        }
        match &abi.ret {
            Pass::Direct(pieces) => {
                let slot = self.pieces_slot(ft.ret, pieces);
                if let Some(v) = got {
                    for (k, (off, t)) in pieces.iter().enumerate() {
                        let piece = if pieces.len() == 1 { v } else { self.b.extract_value(v, &[k as u32]) };
                        let _ = t;
                        let at = self.offset(slot, *off);
                        self.b.store(piece, at);
                    }
                }
                Ok(Val { v: slot, ty: ft.ret })
            }
            Pass::Indirect { .. } => Ok(Val { v: sret_tmp.unwrap(), ty: ft.ret }),
            Pass::Own => match got {
                Some(v) => Ok(Val { v, ty: ft.ret }),
                None => {
                    let z = self.void_const();
                    Ok(Val { v: z, ty: ft.ret })
                }
            },
        }
    }

    /// Declare the library function `name` for a builtin used without its header: the C math
    /// functions on `double` (or `float` with an `f` suffix).
    fn libm_fallback(&mut self, name: &str) -> Option<()> {
        const ONE: &[&str] = &["fabs", "sqrt", "floor", "ceil", "trunc", "round", "rint", "nearbyint", "exp", "log", "sin", "cos", "tan", "exp2", "log2", "log10", "cbrt", "asin", "acos", "atan", "sinh", "cosh", "tanh", "lround"];
        const TWO: &[&str] = &["pow", "fmod", "atan2", "copysign", "fmin", "fmax", "hypot"];
        let (base, single) = match name.strip_suffix('f') {
            Some(b) if ONE.contains(&b) || TWO.contains(&b) => (b, true),
            _ => (name, false),
        };
        let n = if ONE.contains(&base) { 1 } else if TWO.contains(&base) { 2 } else { return None };
        let ty = self.l.types.float(if single { 32 } else { 64 });
        let ret = if base == "lround" { self.l.types.long() } else { ty };
        let f = self.l.types.func(ret, vec![ty; n], false);
        self.l.declare_global_name(Sym::new(name), Ent::Func { ty: f, gid: None, linkage: epitome_ir::module::Linkage::External });
        Some(())
    }

    /// A call of the declared function `name` with arguments `args`.
    fn call_named(&mut self, e: NodeId, name: Sym, args: &[NodeId]) -> Res<Val> {
        let (fty, _) = self.func_value(name)?;
        self.emit_call(e, fty, None, name, args)
    }

    /// The default argument promotions.
    fn promote_arg(&mut self, v: Val) -> Res<Val> {
        if self.l.types.is_float(v.ty) && self.bits_of(v.ty) < 64 {
            let d = self.l.types.float(64);
            return self.convert(v, d);
        }
        if self.l.types.is_integer(v.ty) {
            let t = self.promote(v.ty);
            return self.convert(v, t);
        }
        Ok(v)
    }

    // ---- strings ----

    pub(crate) fn string_lv(&mut self, e: NodeId) -> Res<Lv> {
        let ast = self.l.ast;
        let (kind, units) = super::init::string_literal(ast, e).map_err(|m| super::LowerError { loc: ast.loc(e), msg: m })?;
        if kind == super::init::StrKind::Narrow {
            let bytes: Vec<u8> = units.iter().map(|u| *u as u8).collect();
            return self.string_global(&bytes);
        }
        // A wide string: an array of its character type, in read-only data.
        let data = super::init::string_data(kind, &units);
        self.l.nstr += 1;
        let name = format!(".str.{}", self.l.nstr);
        let i8t = self.b.module().types.int(8);
        let at = self.b.module().types.array(data.len() as u64, i8t);
        let init = self.b.module().const_bytes(&data);
        let g = epitome_ir::module::Global::builder(&name).ty(at).init(init).constant().linkage(epitome_ir::module::Linkage::Private).align(kind.width()).build(self.b.module());
        let ptr = self.b.module().global_value(g);
        let c = self.l.string_elem(kind);
        let ty = self.l.types.array(c, Some(units.len() as u64 + 1));
        Ok(Lv { addr: ptr, ty, bits: None })
    }

    /// A NUL-terminated string in read-only data.
    pub(crate) fn string_global(&mut self, bytes: &[u8]) -> Res<Lv> {
        let mut data = bytes.to_vec();
        data.push(0);
        self.l.nstr += 1;
        let name = format!(".str.{}", self.l.nstr);
        let i8t = self.b.module().types.int(8);
        let at = self.b.module().types.array(data.len() as u64, i8t);
        let init = self.b.module().const_bytes(&data);
        let g = epitome_ir::module::Global::builder(&name).ty(at).init(init).constant().linkage(epitome_ir::module::Linkage::Private).align(1).build(self.b.module());
        let ptr = self.b.module().global_value(g);
        let c = self.l.types.char();
        let ty = self.l.types.array(c, Some(data.len() as u64));
        Ok(Lv { addr: ptr, ty, bits: None })
    }

    /// A variable declared `extern` and used here.
    fn extern_global(&mut self, name: Sym, ty: CTy, thread: bool) -> Res<Value> {
        let it = self.irt(ty);
        let g = match self.b.module().find_global(name.as_str()) {
            Some(g) => g,
            None => {
                let g = epitome_ir::module::Global::builder(name.as_str()).ty(it).build(self.b.module());
                if thread {
                    self.b.module().globals[g.index()].props.thread_local = Some(epitome_ir::module::ThreadLocal::GeneralDynamic);
                }
                g
            }
        };
        Ok(self.b.module().global_value(g))
    }

    /// The address of a global: itself, or for a thread-local one the address in this thread
    /// (`llvm.threadlocal.address`).
    fn tls_address(&mut self, ptr: Value) -> Value {
        let Value::Const(c) = ptr else { return ptr };
        let epitome_ir::module::ConstKind::Global(g) = self.b.module().constant(c).kind else { return ptr };
        if self.b.module().globals[g.index()].props.thread_local.is_none() {
            return ptr;
        }
        let pt = self.b.module().types.ptr(0);
        let f = self.b.module().declare("llvm.threadlocal.address.p0", pt, &[pt], false);
        self.b.call(f, &[ptr]).expect("a result")
    }

    pub(crate) fn block_id(&self) -> Option<BlockId> {
        self.b.current_block()
    }
}

fn parse_hex_float(s: &str) -> Option<f64> {
    let s = s.strip_prefix("0x")?;
    let (mant, exp) = s.split_once('p').unwrap_or((s, "0"));
    let (int, frac) = mant.split_once('.').unwrap_or((mant, ""));
    let mut v = 0f64;
    for c in int.chars() {
        v = v * 16.0 + c.to_digit(16)? as f64;
    }
    let mut scale = 1.0 / 16.0;
    for c in frac.chars() {
        v += c.to_digit(16)? as f64 * scale;
        scale /= 16.0;
    }
    Some(v * 2f64.powi(exp.parse().ok()?))
}

