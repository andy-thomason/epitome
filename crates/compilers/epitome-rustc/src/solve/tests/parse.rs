//! A tiny text format for the tests: types, goals and impls.
//!
//! Types: `u8 u16 u32 u64 bool str`, `(A, B)`, `&T`, `[T]`, `$N` (an impl
//! parameter), `?N` (an inference variable), `Name` / `Name<A, B>` (an ADT; the
//! names are numbered as they are met). A goal is `T: Trait<A>`; an impl is
//! `impl<N> Trait<A> for T where U: Trait2, ...` (`<N>`: how many parameters).
//! Impls are one per line.

use crate::resolve::DefId;
use crate::solve::*;
use crate::ty::{Mutbl, ParamId, Pred, TraitRef, Ty, TyCtxt, TyKind, UintTy};
use std::collections::HashMap;

pub struct Toy {
    pub tcx: &'static TyCtxt<'static>,
    pub inf: FakeInfer<'static>,
    envs: EnvInterner,
    clauses: Vec<Pred>,
    impls: Vec<ToyImpl>,
    names: HashMap<String, DefId>,
    vars: Vec<Ty>,
    auto: Vec<DefId>,
    pub graph: SearchGraph,
}

struct P<'t> {
    s: &'t [u8],
    i: usize,
}

impl<'t> P<'t> {
    fn ws(&mut self) {
        while self.i < self.s.len() && self.s[self.i] == b' ' {
            self.i += 1;
        }
    }
    fn eat(&mut self, c: &str) -> bool {
        self.ws();
        if self.s[self.i..].starts_with(c.as_bytes()) {
            self.i += c.len();
            true
        } else {
            false
        }
    }
    fn ident(&mut self) -> String {
        self.ws();
        let st = self.i;
        while self.i < self.s.len() && (self.s[self.i].is_ascii_alphanumeric() || self.s[self.i] == b'_') {
            self.i += 1;
        }
        String::from_utf8_lossy(&self.s[st..self.i]).into_owned()
    }
    fn at_end(&mut self) -> bool {
        self.ws();
        self.i >= self.s.len()
    }
}

impl Toy {
    /// A toy with impls, one per line.
    pub fn new(impls: &str) -> Toy {
        let tcx: &'static TyCtxt<'static> = Box::leak(Box::new(TyCtxt::new(0)));
        let mut t = Toy { tcx, inf: FakeInfer::new(tcx), envs: EnvInterner::new(), clauses: Vec::new(), impls: Vec::new(), names: HashMap::new(), vars: Vec::new(), auto: Vec::new(), graph: SearchGraph::default() };
        for line in impls.lines().filter(|l| !l.trim().is_empty()) {
            if let Some(n) = line.trim().strip_prefix("auto ") {
                let d = t.def(n.trim());
                t.auto.push(d);
                continue;
            }
            let imp = t.impl_(line);
            t.impls.push(imp);
        }
        t
    }

    pub fn def(&mut self, n: &str) -> DefId {
        let k = self.names.len() as u32 + 1;
        *self.names.entry(n.to_string()).or_insert(DefId(k))
    }

    pub fn var(&mut self, n: usize) -> Ty {
        while self.vars.len() <= n {
            let v = self.inf.fresh_ty(Universe(0));
            self.vars.push(v);
        }
        self.vars[n]
    }

    fn ty(&mut self, p: &mut P) -> Ty {
        let tcx = self.tcx;
        if p.eat("(") {
            let mut v = Vec::new();
            while !p.eat(")") {
                v.push(self.ty(p));
                p.eat(",");
            }
            return tcx.mk(TyKind::Tuple(tcx.list(v)));
        }
        if p.eat("&") {
            let t = self.ty(p);
            return tcx.mk(TyKind::Ref(Mutbl::Not, t));
        }
        if p.eat("[") {
            let t = self.ty(p);
            assert!(p.eat("]"));
            return tcx.mk(TyKind::Slice(t));
        }
        if p.eat("$") {
            let n: u32 = p.ident().parse().unwrap();
            return tcx.mk(TyKind::Param(ParamId(n)));
        }
        if p.eat("?") {
            let n: usize = p.ident().parse().unwrap();
            return self.var(n);
        }
        let name = p.ident();
        match name.as_str() {
            "bool" => return tcx.mk(TyKind::Bool),
            "str" => return tcx.mk(TyKind::Str),
            "u8" => return tcx.mk(TyKind::Uint(UintTy::U8)),
            "u16" => return tcx.mk(TyKind::Uint(UintTy::U16)),
            "u32" => return tcx.mk(TyKind::Uint(UintTy::U32)),
            "u64" => return tcx.mk(TyKind::Uint(UintTy::U64)),
            _ => {}
        }
        assert!(!name.is_empty(), "bad type at {}", p.i);
        let d = self.def(&name);
        let args = self.args(p);
        tcx.mk(TyKind::Adt(d, tcx.list(args)))
    }

    fn args(&mut self, p: &mut P) -> Vec<Ty> {
        let mut v = Vec::new();
        if p.eat("<") {
            while !p.eat(">") {
                v.push(self.ty(p));
                p.eat(",");
            }
        }
        v
    }

    /// `Trait<A, B>`: the trait and its arguments.
    fn bound(&mut self, p: &mut P) -> (DefId, Vec<Ty>) {
        let n = p.ident();
        let d = self.def(&n);
        (d, self.args(p))
    }

    fn impl_(&mut self, line: &str) -> ToyImpl {
        let mut p = P { s: line.as_bytes(), i: 0 };
        assert_eq!(p.ident(), "impl");
        let mut params = 0;
        if p.eat("<") {
            params = p.ident().parse().unwrap();
            assert!(p.eat(">"));
        }
        let (tr, args) = self.bound(&mut p);
        assert_eq!(p.ident(), "for");
        let self_ty = self.ty(&mut p);
        let mut wheres = Vec::new();
        if p.ident() == "where" {
            loop {
                let t = self.ty(&mut p);
                assert!(p.eat(":"));
                let (d, a) = self.bound(&mut p);
                wheres.push((t, d, a));
                if !p.eat(",") {
                    break;
                }
            }
        }
        assert!(p.at_end());
        ToyImpl { params, self_ty, tr, args, wheres }
    }

    /// Adds the environment clause `T: Trait<A>`.
    pub fn env(&mut self, text: &str) {
        let (t, d, a) = self.goal_parts(text);
        let tcx = self.tcx;
        self.clauses.push(Pred::Trait(t, TraitRef { def: d, args: tcx.list(a), bindings: vec![], assoc_bounds: vec![] }));
    }

    fn goal_parts(&mut self, text: &str) -> (Ty, DefId, Vec<Ty>) {
        let mut p = P { s: text.as_bytes(), i: 0 };
        let t = self.ty(&mut p);
        assert!(p.eat(":"));
        let (d, a) = self.bound(&mut p);
        assert!(p.at_end());
        (t, d, a)
    }

    /// The goal `T: Trait<A>` (in the environment so far).
    pub fn goal(&mut self, text: &str) -> Goal {
        let (t, d, a) = self.goal_parts(text);
        let env = self.envs.intern(self.clauses.clone());
        Goal::trait_goal(env, t, d, self.tcx.list(a))
    }

    /// A type written as text.
    pub fn parse_ty(&mut self, text: &str) -> Ty {
        let mut p = P { s: text.as_bytes(), i: 0 };
        self.ty(&mut p)
    }

    /// Evaluates the goal `T: Trait<A>` (in the environment so far).
    pub fn eval(&mut self, text: &str) -> Response {
        let goal = self.goal(text);
        let mut ev = Evaluator::new(self.tcx, &mut self.inf, &self.envs, &self.impls).with_coinductive(self.auto.clone());
        ev.evaluate(goal)
    }

    /// The same through canonicalization and the search graph (which this
    /// toy keeps between calls, so the global cache persists).
    pub fn eval_canon(&mut self, text: &str) -> Response {
        let goal = self.goal(text);
        let g = std::mem::take(&mut self.graph);
        let mut ev = Evaluator::new(self.tcx, &mut self.inf, &self.envs, &self.impls).with_coinductive(self.auto.clone()).with_graph(g);
        let r = ev.evaluate_canonical(goal);
        self.graph = ev.take_graph();
        r
    }

    /// Asserts both evaluators agree, and gives the answer.
    pub fn both(&mut self, text: &str) -> Response {
        let a = self.eval(text);
        let b = self.eval_canon(text);
        assert_eq!(a.certainty(), b.certainty(), "plain and canonical evaluation differ on `{text}`");
        b
    }

    /// A type, with what is known of its variables put in, as text.
    pub fn show(&mut self, text: &str) -> String {
        let mut p = P { s: text.as_bytes(), i: 0 };
        let t = self.ty(&mut p);
        let t = self.inf.resolve(t);
        self.render(t)
    }

    pub fn render(&self, t: Ty) -> String {
        let join = |l: crate::ty::List| self.tcx.tys(l).iter().map(|&x| self.render(x)).collect::<Vec<_>>().join(", ");
        match self.tcx.kind(t) {
            TyKind::Infer(n) => format!("?{n}"),
            TyKind::Uint(u) => format!("{u:?}").to_lowercase(),
            TyKind::Bool => "bool".into(),
            TyKind::Param(p) => format!("${}", p.0),
            TyKind::Ref(_, t) => format!("&{}", self.render(t)),
            TyKind::Slice(t) => format!("[{}]", self.render(t)),
            TyKind::Tuple(l) => format!("({})", join(l)),
            TyKind::Adt(d, l) => format!("#{}<{}>", d.0, join(l)),
            k => format!("{k:?}"),
        }
    }

    /// A canonical goal as text: `T: #trait<A>` with bound variables `?n`.
    pub fn render_goal(&self, g: &CanonicalGoal) -> String {
        match g.goal.pred {
            PredKind::Trait { self_ty, tr, args } => {
                let a: Vec<String> = self.tcx.tys(args).iter().map(|&x| self.render(x)).collect();
                format!("{}: #{}<{}> /{}", self.render(self_ty), tr.0, a.join(", "), g.vars.len())
            }
            p => format!("{p:?}"),
        }
    }
}
