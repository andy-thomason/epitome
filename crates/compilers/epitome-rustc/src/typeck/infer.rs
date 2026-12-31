//! Type inference for one body: type variables and unification.
//!
//! A variable is a `TyKind::Infer(n)`, numbered within the body. It is
//! unknown (general, or known to be an integer or a float, from a literal)
//! or bound to a type, which may be another variable. Unifying two types
//! makes them equal, binding variables as it must; it fails on a mismatch.

use crate::ty::{Const, List, ParamId, Ty, TyCtxt, TyKind};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum VarKind {
    General,
    Int,
    Float,
}

#[derive(Clone, Copy, Debug)]
enum Var {
    Unknown(VarKind),
    Known(Ty),
}

pub struct Infer<'t, 's> {
    pub tcx: &'t TyCtxt<'s>,
    vars: Vec<Var>,
    /// Bindings made, with what each variable was before, to undo a probe.
    log: Vec<(u32, Var)>,
}

/// A point to roll inference back to.
#[derive(Clone, Copy)]
pub struct Snapshot {
    vars: usize,
    log: usize,
}

impl<'t, 's> Infer<'t, 's> {
    pub fn new(tcx: &'t TyCtxt<'s>) -> Self {
        Infer { tcx, vars: Vec::new(), log: Vec::new() }
    }

    pub fn snapshot(&self) -> Snapshot {
        Snapshot { vars: self.vars.len(), log: self.log.len() }
    }

    /// Undoes every binding (and new variable) since `s`.
    pub fn rollback(&mut self, s: Snapshot) {
        while self.log.len() > s.log {
            let (n, old) = self.log.pop().unwrap();
            self.vars[n as usize] = old;
        }
        self.vars.truncate(s.vars);
    }

    pub fn var(&mut self, kind: VarKind) -> Ty {
        let n = self.vars.len() as u32;
        self.vars.push(Var::Unknown(kind));
        self.tcx.mk(TyKind::Infer(n))
    }

    pub fn fresh(&mut self) -> Ty {
        self.var(VarKind::General)
    }

    /// `t` with any bound variable at its top replaced by what it is bound
    /// to.
    pub fn shallow(&self, mut t: Ty) -> Ty {
        while let TyKind::Infer(n) = self.tcx.kind(t) {
            match self.vars.get(n as usize) {
                Some(Var::Known(u)) => t = *u,
                Some(Var::Unknown(_)) => break,
                // Not one of this body's variables (a `_` left in a
                // signature): treated as an error.
                None => return self.tcx.error(),
            }
        }
        t
    }

    /// The kind of an unbound variable `t` (after `shallow`), if it is one.
    pub fn var_kind(&self, t: Ty) -> Option<VarKind> {
        match self.tcx.kind(t) {
            TyKind::Infer(n) => match self.vars.get(n as usize) {
                Some(Var::Unknown(k)) => Some(*k),
                _ => None,
            },
            _ => None,
        }
    }

    /// `t` with every bound variable inside it replaced.
    pub fn resolve(&self, t: Ty) -> Ty {
        let t = self.shallow(t);
        let tcx = self.tcx;
        let list = |l: List| tcx.list(tcx.tys(l).into_iter().map(|x| self.resolve(x)).collect());
        match tcx.kind(t) {
            TyKind::Tuple(l) => tcx.mk(TyKind::Tuple(list(l))),
            TyKind::Adt(d, l) => tcx.mk(TyKind::Adt(d, list(l))),
            TyKind::FnDef(d, l) => tcx.mk(TyKind::FnDef(d, list(l))),
            TyKind::Projection(d, l) => tcx.mk(TyKind::Projection(d, list(l))),
            TyKind::Closure(c, s, l) => {
                let mut sig = tcx.sig_of(s);
                sig.inputs = list(sig.inputs);
                sig.output = self.resolve(sig.output);
                tcx.mk(TyKind::Closure(c, tcx.sig(sig), list(l)))
            }
            TyKind::AsyncBlock(c, o, l) => tcx.mk(TyKind::AsyncBlock(c, self.resolve(o), list(l))),
            TyKind::Coroutine(c, o, l) => tcx.mk(TyKind::Coroutine(c, self.resolve(o), list(l))),
            TyKind::GenBlock(c, y, l, a) => tcx.mk(TyKind::GenBlock(c, self.resolve(y), list(l), a)),
            TyKind::Opaque(o, l) => tcx.mk(TyKind::Opaque(o, list(l))),
            TyKind::Dyn(d) => {
                let mut data = tcx.dyn_of(d);
                for tr in &mut data.traits {
                    tr.args = list(tr.args);
                    for b in &mut tr.bindings {
                        b.1 = self.resolve(b.1);
                    }
                }
                tcx.mk(TyKind::Dyn(tcx.dyn_(data)))
            }
            TyKind::Ref(m, x) => tcx.mk(TyKind::Ref(m, self.resolve(x))),
            TyKind::Ptr(m, x) => tcx.mk(TyKind::Ptr(m, self.resolve(x))),
            TyKind::Slice(x) => tcx.mk(TyKind::Slice(self.resolve(x))),
            TyKind::Pat(x, a, b) => tcx.mk(TyKind::Pat(self.resolve(x), a, b)),
            TyKind::Array(x, c) => tcx.mk(TyKind::Array(self.resolve(x), self.resolve_const(c))),
            TyKind::ConstArg(c) => match tcx.const_of(c) {
                Const::Infer(v) => match self.shallow(tcx.mk(TyKind::Infer(v))) {
                    u if matches!(tcx.kind(u), TyKind::Infer(_)) => t,
                    u => self.resolve(u),
                },
                Const::SizeOf(_) | Const::Bin(..) | Const::Unev(..) => tcx.mk(TyKind::ConstArg(self.resolve_const(c))),
                _ => t,
            },
            TyKind::FnPtr(s) => {
                let mut sig = tcx.sig_of(s);
                sig.inputs = list(sig.inputs);
                sig.output = self.resolve(sig.output);
                tcx.mk(TyKind::FnPtr(tcx.sig(sig)))
            }
            _ => t,
        }
    }

    /// A constant with its variable replaced by what it is bound to.
    pub(super) fn resolve_const(&self, c: crate::ty::ConstId) -> crate::ty::ConstId {
        let tcx = self.tcx;
        match tcx.const_of(c) {
            Const::Infer(v) => match tcx.kind(self.shallow(tcx.mk(TyKind::Infer(v)))) {
                TyKind::ConstArg(d) => self.resolve_const(d),
                // A const parameter of the item itself (`Self: Tr<N>` in a
                // default method).
                TyKind::Param(p) => tcx.konst(Const::Param(p)),
                _ => c,
            },
            Const::SizeOf(t) => tcx.konst(Const::SizeOf(self.resolve(t))),
            Const::Bin(op, a, b) => {
                let (x, y) = (self.resolve_const(a), self.resolve_const(b));
                crate::ty::collect::mk_bin(tcx, op, x, y)
            }
            Const::Unev(i, l) => {
                let args: Vec<Ty> = tcx.tys(l).into_iter().map(|x| self.resolve(x)).collect();
                let i = self.resolve_const(i);
                // Its arguments all known, it is its value.
                if args.iter().all(|&a| !self.has_infer_ty(a)) {
                    return i;
                }
                tcx.konst(Const::Unev(i, tcx.list(args)))
            }
            _ => c,
        }
    }

    /// Whether a variable is among `t` (as far as `occurs` looks).
    fn has_infer_ty(&self, t: Ty) -> bool {
        (0..self.vars.len() as u32).any(|v| matches!(self.vars[v as usize], Var::Unknown(_)) && self.occurs(v, t))
    }

    /// Whether the variable `n` is part of the constant `c`.
    fn occurs_const(&self, n: u32, c: crate::ty::ConstId) -> bool {
        let tcx = self.tcx;
        match tcx.const_of(c) {
            Const::Infer(w) => self.occurs(n, tcx.mk(TyKind::Infer(w))),
            Const::Bin(_, a, b) => self.occurs_const(n, a) || self.occurs_const(n, b),
            Const::SizeOf(t) => self.occurs(n, t),
            Const::Unev(i, l) => self.occurs_const(n, i) || tcx.tys(l).into_iter().any(|x| self.occurs(n, x)),
            _ => false,
        }
    }

    /// Integer and float variables left unbound become `i32` and `f64`.
    pub fn fallback(&mut self) {
        for i in 0..self.vars.len() {
            if let Var::Unknown(k) = self.vars[i] {
                let t = match k {
                    VarKind::Int => self.tcx.mk(TyKind::Int(crate::ty::IntTy::I32)),
                    VarKind::Float => self.tcx.mk(TyKind::Float(crate::ty::FloatTy::F64)),
                    VarKind::General => continue,
                };
                self.vars[i] = Var::Known(t);
            }
        }
    }

    /// Whether a type is (or may become) an integer.
    pub fn is_integral(&self, t: Ty) -> bool {
        let t = self.shallow(t);
        matches!(self.tcx.kind(t), TyKind::Int(_) | TyKind::Uint(_)) || self.var_kind(t) == Some(VarKind::Int)
    }

    /// Whether a type is (or may become) a number.
    pub fn is_numeric(&self, t: Ty) -> bool {
        let t = self.shallow(t);
        self.is_integral(t) || matches!(self.tcx.kind(t), TyKind::Float(_)) || self.var_kind(t) == Some(VarKind::Float)
    }

    /// Whether the variable `n` is part of `t`.
    fn occurs(&self, n: u32, t: Ty) -> bool {
        let t = self.shallow(t);
        let tcx = self.tcx;
        let any = |l: List| tcx.tys(l).into_iter().any(|x| self.occurs(n, x));
        let sig = |s| {
            let s = tcx.sig_of(s);
            any(s.inputs) || self.occurs(n, s.output)
        };
        match tcx.kind(t) {
            TyKind::Infer(m) => m == n,
            TyKind::Tuple(l) | TyKind::Adt(_, l) | TyKind::FnDef(_, l) | TyKind::Projection(_, l) | TyKind::Opaque(_, l) => any(l),
            TyKind::Closure(_, s, l) => sig(s) || any(l),
            TyKind::FnPtr(s) => sig(s),
            TyKind::AsyncBlock(_, o, l) | TyKind::Coroutine(_, o, l) | TyKind::GenBlock(_, o, l, _) => self.occurs(n, o) || any(l),
            TyKind::Ref(_, x) | TyKind::Ptr(_, x) | TyKind::Slice(x) | TyKind::Pat(x, ..) => self.occurs(n, x),
            TyKind::Array(x, c) => self.occurs(n, x) || self.occurs_const(n, c),
            TyKind::ConstArg(c) => self.occurs_const(n, c),
            TyKind::Dyn(d) => tcx.dyn_of(d).traits.iter().any(|tr| any(tr.args) || tr.bindings.iter().any(|b| self.occurs(n, b.1))),
            _ => false,
        }
    }

    fn bind(&mut self, n: u32, t: Ty) -> bool {
        let kind = match self.vars[n as usize] {
            Var::Unknown(k) => k,
            Var::Known(_) => unreachable!(),
        };
        let ok = match (kind, self.tcx.kind(t)) {
            (VarKind::General, _) => true,
            (VarKind::Int, TyKind::Int(_) | TyKind::Uint(_)) => true,
            (VarKind::Float, TyKind::Float(_)) => true,
            (_, TyKind::Error) => true,
            (_, TyKind::Infer(m)) => {
                // Two variables: the kinds must agree; keep the stricter.
                let other = match self.vars[m as usize] {
                    Var::Unknown(k) => k,
                    Var::Known(_) => unreachable!(),
                };
                match (kind, other) {
                    (a, b) if a == b => true,
                    (VarKind::General, _) => true,
                    (k, VarKind::General) => {
                        self.log.push((m, self.vars[m as usize]));
                        self.vars[m as usize] = Var::Unknown(k);
                        true
                    }
                    _ => false,
                }
            }
            _ => false,
        };
        // No type holds itself: `?T = (?T,)` has no end.
        if ok && !matches!(self.tcx.kind(t), TyKind::Infer(_)) && self.occurs(n, t) {
            return false;
        }
        if ok {
            self.log.push((n, self.vars[n as usize]));
            self.vars[n as usize] = Var::Known(t);
        }
        ok
    }

    /// Makes `a` and `b` the same type, or says they cannot be.
    pub fn unify(&mut self, a: Ty, b: Ty) -> bool {
        let a = self.shallow(a);
        let b = self.shallow(b);
        if a == b {
            return true;
        }
        let tcx = self.tcx;
        match (tcx.kind(a), tcx.kind(b)) {
            (TyKind::Error, _) | (_, TyKind::Error) => true,
            // An `impl Trait` whose defining body has errors stands for an error type.
            (TyKind::Opaque(o, _), _) | (_, TyKind::Opaque(o, _)) if tcx.opaque_tainted(o) => true,
            (TyKind::Dyn(d), _) | (_, TyKind::Dyn(d)) if tcx.dyn_of(d).traits.iter().any(|t| tcx.trait_tainted(t.def)) => true,
            (TyKind::Infer(n), _) => self.bind(n, b),
            (_, TyKind::Infer(n)) => self.bind(n, a),
            (TyKind::Tuple(x), TyKind::Tuple(y)) => self.unify_lists(x, y),
            (TyKind::Adt(d, x), TyKind::Adt(e, y)) | (TyKind::FnDef(d, x), TyKind::FnDef(e, y)) => {
                d == e && self.unify_lists(x, y)
            }
            (TyKind::Closure(c, s, x), TyKind::Closure(d, t, y)) => {
                let (s, t) = (tcx.sig_of(s), tcx.sig_of(t));
                c == d && self.unify_lists(s.inputs, t.inputs) && self.unify(s.output, t.output) && self.unify_lists(x, y)
            }
            (TyKind::AsyncBlock(c, s, x), TyKind::AsyncBlock(d, t, y))
            | (TyKind::Coroutine(c, s, x), TyKind::Coroutine(d, t, y))
            | (TyKind::GenBlock(c, s, x, _), TyKind::GenBlock(d, t, y, _)) => {
                c == d && self.unify(s, t) && self.unify_lists(x, y)
            }
            (TyKind::Opaque(o, x), TyKind::Opaque(p, y)) => o == p && self.unify_lists(x, y),
            (TyKind::Projection(d, x), TyKind::Projection(e, y)) => d == e && self.unify_lists(x, y),
            // `dyn Fn(T)` and `dyn Fn(u8)`: trait by trait (auto traits in
            // any order).
            (TyKind::Dyn(d), TyKind::Dyn(e)) => {
                let (x, y) = (tcx.dyn_of(d), tcx.dyn_of(e));
                x.traits.len() == y.traits.len()
                    && x.traits.iter().all(|a| {
                        y.traits.iter().any(|b| {
                            a.def == b.def
                                && a.bindings.len() == b.bindings.len()
                                && self.unify_lists(a.args, b.args)
                                && a.bindings.iter().zip(&b.bindings).all(|(p, q)| p.0 == q.0 && self.unify(p.1, q.1))
                        })
                    })
            }
            (TyKind::Ref(m, x), TyKind::Ref(n, y)) | (TyKind::Ptr(m, x), TyKind::Ptr(n, y)) => m == n && self.unify(x, y),
            (TyKind::Slice(x), TyKind::Slice(y)) => self.unify(x, y),
            (TyKind::Pat(x, a, b), TyKind::Pat(y, c, d)) => a == c && b == d && self.unify(x, y),
            (TyKind::Array(x, c), TyKind::Array(y, d)) => self.unify_consts(c, d) && self.unify(x, y),
            (TyKind::FnPtr(s), TyKind::FnPtr(t)) => {
                let (s, t) = (tcx.sig_of(s), tcx.sig_of(t));
                s.unsafety == t.unsafety && self.unify_lists(s.inputs, t.inputs) && self.unify(s.output, t.output)
            }
            (TyKind::ConstArg(c), TyKind::ConstArg(d)) => self.unify_consts(c, d),
            _ => false,
        }
    }

    /// Two constants made the same: a variable is bound to the other.
    fn unify_consts(&mut self, c: crate::ty::ConstId, d: crate::ty::ConstId) -> bool {
        let tcx = self.tcx;
        let c = self.resolve_const(c);
        let d = self.resolve_const(d);
        // (A variable is no part of what it is made equal to.)
        let mentions = |this: &Self, k: crate::ty::ConstId, v: u32| {
            fn go(this: &Infer<'_, '_>, k: crate::ty::ConstId, v: u32) -> bool {
                match this.tcx.const_of(this.resolve_const(k)) {
                    Const::Infer(w) => w == v,
                    Const::Bin(_, a, b) => go(this, a, v) || go(this, b, v),
                    _ => false,
                }
            }
            go(this, k, v)
        };
        if let Const::Infer(v) = tcx.const_of(c) && matches!(tcx.const_of(d), Const::Bin(..)) && mentions(self, d, v) {
            return false;
        }
        if let Const::Infer(w) = tcx.const_of(d) && matches!(tcx.const_of(c), Const::Bin(..)) && mentions(self, c, w) {
            return false;
        }
        // An anonymous constant whose arguments are not all known: the
        // other one's value must agree (only), and a variable cannot be
        // part of what holds it.
        match (tcx.const_of(c), tcx.const_of(d)) {
            (Const::Unev(i, _), Const::Unev(j, _)) => return self.unify_consts(i, j),
            (Const::Unev(..), Const::Infer(_)) | (Const::Infer(_), Const::Unev(..)) => {}
            (Const::Unev(i, _), _) => return self.unify_consts(i, d),
            (_, Const::Unev(j, _)) => return self.unify_consts(c, j),
            _ => {}
        }
        if let (Const::Bin(o, a, b), Const::Bin(p, x, y)) = (tcx.const_of(c), tcx.const_of(d)) {
            return o == p && self.unify_consts(a, x) && self.unify_consts(b, y);
        }
        match (tcx.const_of(c), tcx.const_of(d)) {
            (Const::Infer(v), Const::Infer(w)) => self.unify(tcx.mk(TyKind::Infer(v)), tcx.mk(TyKind::Infer(w))),
            (Const::Infer(v), _) => self.unify(tcx.mk(TyKind::Infer(v)), tcx.mk(TyKind::ConstArg(d))),
            (_, Const::Infer(w)) => self.unify(tcx.mk(TyKind::Infer(w)), tcx.mk(TyKind::ConstArg(c))),
            _ => self.consts_agree(c, d),
        }
    }

    fn unify_lists(&mut self, x: List, y: List) -> bool {
        if x == y {
            return true;
        }
        let (xs, ys) = (self.tcx.tys(x), self.tcx.tys(y));
        xs.len() == ys.len() && xs.into_iter().zip(ys).all(|(a, b)| self.unify(a, b))
    }

    /// The size of a primitive (or an array of one), where a layout is not
    /// needed to know it.
    fn simple_size(&self, t: Ty) -> Option<u128> {
        use crate::ty::{FloatTy, IntTy, UintTy};
        let t = self.shallow(t);
        Some(match self.tcx.kind(t) {
            TyKind::Bool => 1,
            TyKind::Char => 4,
            TyKind::Int(IntTy::I8) | TyKind::Uint(UintTy::U8) => 1,
            TyKind::Int(IntTy::I16) | TyKind::Uint(UintTy::U16) | TyKind::Float(FloatTy::F16) => 2,
            TyKind::Int(IntTy::I32) | TyKind::Uint(UintTy::U32) | TyKind::Float(FloatTy::F32) => 4,
            TyKind::Int(IntTy::I64) | TyKind::Uint(UintTy::U64) | TyKind::Float(FloatTy::F64) | TyKind::Int(IntTy::Isize) | TyKind::Uint(UintTy::Usize) => 8,
            TyKind::Int(IntTy::I128) | TyKind::Uint(UintTy::U128) | TyKind::Float(FloatTy::F128) => 16,
            _ => return None,
        })
    }

    fn has_infer(&self, c: crate::ty::ConstId) -> bool {
        match self.tcx.const_of(self.resolve_const(c)) {
            Const::Infer(_) => true,
            Const::Bin(_, a, b) => self.has_infer(a) || self.has_infer(b),
            Const::Unev(i, l) => self.has_infer(i) || self.tcx.tys(l).into_iter().any(|x| self.has_infer_ty(x)),
            _ => false,
        }
    }

    /// Two constants that are not known to differ (an expression not yet
    /// evaluated agrees with anything).
    fn consts_agree(&self, c: crate::ty::ConstId, d: crate::ty::ConstId) -> bool {
        // (An expression's value, once it has been evaluated.)
        let value = |c| match self.tcx.const_of(c) {
            Const::Value(v) => Some(v),
            Const::Expr(k, f, n) => self.tcx.evaluated.lock().unwrap().get(&(k, f, n)).copied(),
            // `size_of` of a type with a size known without a layout.
            Const::SizeOf(t) => self.simple_size(t),
            _ => None,
        };
        if let (Const::Lit(a), Const::Lit(b)) = (self.tcx.const_of(c), self.tcx.const_of(d)) {
            return a == b;
        }
        // (A projection, marked by its top bit, may be what a value is, as the bounds of the item say.)
        if let (Const::Lit(h), Const::Value(_)) | (Const::Value(_), Const::Lit(h)) = (self.tcx.const_of(c), self.tcx.const_of(d)) {
            return h >> 63 == 1;
        }
        // `N + 1` is no literal, and no parameter (unless a variable is in it).
        if let (Const::Bin(..), Const::Value(_) | Const::Param(_)) | (Const::Value(_) | Const::Param(_), Const::Bin(..)) = (self.tcx.const_of(c), self.tcx.const_of(d)) {
            // (`size_of::<T>() == 0` of a `T` without a size known here is not known either.)
            fn sized(tcx: &crate::ty::TyCtxt, c: crate::ty::ConstId) -> bool {
                match tcx.const_of(c) {
                    Const::SizeOf(_) => true,
                    Const::Bin(_, a, b) => sized(tcx, a) || sized(tcx, b),
                    _ => false,
                }
            }
            return self.has_infer(c) || self.has_infer(d) || sized(self.tcx, c) || sized(self.tcx, d);
        }
        // Two const parameters of the body (`N` and `M`) are not the same.
        if let (Const::Param(p), Const::Param(q)) = (self.tcx.const_of(c), self.tcx.const_of(d))
            && p != q
        {
            return false;
        }
        // A parameter of the body is no literal.
        if matches!((self.tcx.const_of(c), self.tcx.const_of(d)), (Const::Param(_), Const::Value(_)) | (Const::Value(_), Const::Param(_))) {
            return false;
        }
        match (value(c), value(d)) {
            (Some(a), Some(b)) => a == b,
            // A const parameter's value is not inferred yet: two of them
            // (an impl's `N` and the body's) may well be the same.
            _ => true,
        }
    }

    /// Fresh variables for the parameters of an item (its parent's too).
    pub fn instantiate(&mut self, params: &[ParamId]) -> Vec<Ty> {
        params.iter().map(|_| self.fresh()).collect()
    }
}
