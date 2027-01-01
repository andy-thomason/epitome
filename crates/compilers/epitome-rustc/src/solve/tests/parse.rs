//! A tiny text format for the tests: types, goals and impls.
//!
//! Types: `u8 u16 u32 u64 bool str`, `(A, B)`, `&T`, `[T]`, `$N` (an impl
//! parameter), `?N` (an inference variable), `Name` / `Name<A, B>` (an ADT; the
//! names are numbered as they are met). A goal is `T: Trait<A>`; an impl is
//! `impl<N> Trait<A> for T where U: Trait2, ...` (`<N>`: how many parameters).
//! Impls are one per line.
//!
//! `Toy::real` builds the same over the real tables of a `TyCtxt` (so that
//! `Evaluator::real` assembles candidates from `TyCtxt::impls`), and adds
//! lines: `trait Sub: Super` (a supertrait), `auto Name` (an auto trait),
//! `lang sized Name` (a lang item), `assoc A: Tr` (an associated type `A`
//! of one parameter with an item bound), `opaque Name: Tr` (an `impl Tr`),
//! and types `#N` (a parameter of the body), `?iN`/`?fN` (an integer or float
//! variable), `@A<T>` (the alias `<T as _>::A`), `dyn Tr<A>`, `opaque:Name`,
//! `i32`, `f64`.
//!
//! For the builtin traits (`tests/builtin.rs`), more declarations: `struct
//! Name<N> { T, U }` (fields may use `$0..`), `fn K<N>(A, B) -> R` (the
//! function item `fndefK<..>`; `unsafe fn` too), and more types: `!`, `[T; 3]`,
//! `fnptr(A, B) -> R` (`unsafe_fnptr`), `closureK(A) -> R`, `asyncblockK -> T`,
//! `fndefK<A>`, `pat(T)`. `impl !Tr for T` is a negative impl. `Toy::upvars`
//! says what a closure holds, `Toy::var_bound` adds a bound on a variable.

use crate::resolve::DefId;
use crate::solve::*;
use crate::ty::{ImplDef, Mutbl, ParamDef, ParamId, Pred, TraitDef, TraitRef, Ty, TyCtxt, TyKind, UintTy};
use std::collections::HashMap;

pub struct Toy {
    pub tcx: &'static TyCtxt<'static>,
    raw: *mut TyCtxt<'static>,
    pub inf: FakeInfer<'static>,
    envs: EnvInterner,
    clauses: Vec<Pred>,
    impls: Vec<ToyImpl>,
    names: HashMap<String, DefId>,
    opaques: HashMap<String, crate::ty::OpaqueId>,
    vars: Vec<Ty>,
    /// Over the real tables of `tcx`.
    real: bool,
    /// The number of the first parameter of the impl being parsed.
    base: u32,
    /// Numeric variables, `?iN` (integer) and `?fN` (float).
    num_vars: HashMap<String, Ty>,
    /// Which candidate the last `eval` of the real path picked.
    pub picked: Option<CandidateSource>,
    /// The goals the real path may try (`None`: the default).
    pub fuel: Option<u32>,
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
        Toy::build(impls, false)
    }

    /// A toy over the real tables (see the top of the file for the lines).
    pub fn real(text: &str) -> Toy {
        Toy::build(text, true)
    }

    fn build(text: &str, real: bool) -> Toy {
        let raw: *mut TyCtxt<'static> = Box::into_raw(Box::new(TyCtxt::new(4096)));
        let tcx: &'static TyCtxt<'static> = unsafe { &*raw };
        let mut t = Toy { tcx, raw, inf: FakeInfer::new(tcx), envs: EnvInterner::new(), clauses: Vec::new(), impls: Vec::new(), names: HashMap::new(), vars: Vec::new(), real, opaques: HashMap::new(), base: 0, num_vars: HashMap::new(), picked: None, fuel: None, auto: Vec::new(), graph: SearchGraph::default() };
        for line in text.lines().filter(|l| !l.trim().is_empty()) {
            let first = line.split_whitespace().next().unwrap_or("");
            if real && matches!(first, "trait" | "auto" | "lang" | "assoc" | "opaque" | "struct" | "fn" | "unsafe") {
                t.decl(line);
                continue;
            }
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

    /// Setup only: the tables, before any test code reads them.
    pub fn tcx_mut(&self) -> &'static mut TyCtxt<'static> {
        // (One thread, the tables leaked, and no one reading while a test sets them up.)
        unsafe { &mut *self.raw }
    }

    fn new_param(&mut self, owner: DefId) -> ParamId {
        let tcx = self.tcx_mut();
        let id = ParamId(tcx.params.len() as u32);
        tcx.params.push(ParamDef { owner, index: id.0, name: "T", is_const: false, at: (0, 0, crate::ast::NodeId(0)) });
        id
    }

    /// `trait Sub: Super`, `auto Name`, `lang sized Name`, `assoc A: Tr`, `opaque Name: Tr`.
    fn decl(&mut self, line: &str) {
        let mut p = P { s: line.as_bytes(), i: 0 };
        let kw = p.ident();
        let tcx = self.tcx_mut();
        match kw.as_str() {
            "trait" => {
                let n = p.ident();
                let d = self.def(&n);
                let mut supertraits = Vec::new();
                if p.eat(":") {
                    loop {
                        let (s, a) = self.bound(&mut p);
                        supertraits.push(TraitRef { def: s, args: self.tcx.list(a), bindings: vec![], assoc_bounds: vec![] });
                        if !p.eat("+") {
                            break;
                        }
                    }
                }
                tcx.traits.insert(d, TraitDef { supertraits, is_auto: false });
            }
            "auto" => {
                let n = p.ident();
                let d = self.def(&n);
                tcx.traits.insert(d, TraitDef { supertraits: vec![], is_auto: true });
            }
            "lang" => {
                let key = p.ident();
                let n = p.ident();
                let d = self.def(&n);
                tcx.lang.insert(Box::leak(key.into_boxed_str()), d);
            }
            "assoc" => {
                let n = p.ident();
                let a = self.def(&n);
                let par = self.new_param(a);
                tcx.generics[a.0 as usize].own = vec![par];
                tcx.generics[a.0 as usize].defaults = vec![None];
                assert!(p.eat(":"));
                let (tr, args) = self.bound(&mut p);
                let alias = self.tcx.mk(TyKind::Projection(a, self.tcx.list(vec![self.tcx.mk(TyKind::Param(par))])));
                tcx.predicates[a.0 as usize].push(Pred::Trait(alias, TraitRef { def: tr, args: self.tcx.list(args), bindings: vec![], assoc_bounds: vec![] }));
            }
            "opaque" => {
                let n = p.ident();
                let owner = self.def(&format!("owner of {n}"));
                assert!(p.eat(":"));
                let (tr, args) = self.bound(&mut p);
                let o = tcx.new_opaque(crate::ty::OpaqueDef { owner, bounds: vec![TraitRef { def: tr, args: self.tcx.list(args), bindings: vec![], assoc_bounds: vec![] }], neg_bounds: vec![], maybe_sized: false, const_bounds: vec![] });
                self.opaques.insert(n, o);
            }
            "struct" => {
                let n = p.ident();
                let d = self.def(&n);
                let k = self.count(&mut p);
                self.base = self.tcx.params.len() as u32;
                let own: Vec<ParamId> = (0..k).map(|_| self.new_param(d)).collect();
                tcx.generics[d.0 as usize].own = own;
                assert!(p.eat("{"));
                let mut fields = Vec::new();
                while !p.eat("}") {
                    let ty = self.ty(&mut p);
                    fields.push(crate::ty::FieldDef { name: "f", ty });
                    p.eat(",");
                }
                tcx.adts.insert(d, crate::ty::AdtDef { kind: crate::ty::AdtKind::Struct, variants: vec![crate::ty::VariantDef { def: None, name: "S", kind: crate::ty::CtorKind::Named, fields }] });
            }
            "fn" | "unsafe" => {
                let unsafety = kw == "unsafe";
                if unsafety {
                    assert_eq!(p.ident(), "fn");
                }
                let k: u32 = p.ident().parse().unwrap();
                let d = DefId(3000 + k);
                let n = self.count(&mut p);
                self.base = self.tcx.params.len() as u32;
                let own: Vec<ParamId> = (0..n).map(|_| self.new_param(d)).collect();
                tcx.generics[d.0 as usize].own = own;
                let (inputs, output) = self.sig_text(&mut p);
                let sig = crate::ty::FnSig { inputs: self.tcx.list(inputs), output, unsafety, variadic: false, abi: crate::ty::Abi::Rust, splat: None };
                tcx.fn_sig[d.0 as usize] = Some(self.tcx.sig(sig));
            }
            _ => panic!("bad declaration {line}"),
        }
    }

    /// `<N>`: a count of parameters, or 0.
    fn count(&mut self, p: &mut P) -> u32 {
        if p.eat("<") {
            let n = p.ident().parse().unwrap();
            assert!(p.eat(">"));
            n
        } else {
            0
        }
    }

    /// `(A, B) -> R`: inputs and output (`()` if there is no `->`).
    fn sig_text(&mut self, p: &mut P) -> (Vec<Ty>, Ty) {
        assert!(p.eat("("));
        let mut inputs = Vec::new();
        while !p.eat(")") {
            inputs.push(self.ty(p));
            p.eat(",");
        }
        let output = if p.eat("->") { self.ty(p) } else { self.tcx.mk(TyKind::Tuple(self.tcx.list(vec![]))) };
        (inputs, output)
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
        if p.eat("&mut ") {
            let t = self.ty(p);
            return tcx.mk(TyKind::Ref(Mutbl::Mut, t));
        }
        if p.eat("&") {
            let t = self.ty(p);
            return tcx.mk(TyKind::Ref(Mutbl::Not, t));
        }
        if p.eat("!") {
            return tcx.mk(TyKind::Never);
        }
        if p.eat("[") {
            let t = self.ty(p);
            if p.eat(";") {
                let n: u128 = p.ident().parse().unwrap();
                assert!(p.eat("]"));
                return tcx.mk(TyKind::Array(t, tcx.konst(crate::ty::Const::Value(n))));
            }
            assert!(p.eat("]"));
            return tcx.mk(TyKind::Slice(t));
        }
        if p.eat("$") {
            let n: u32 = p.ident().parse().unwrap();
            return tcx.mk(TyKind::Param(ParamId(self.base + n)));
        }
        if p.eat("#") {
            let n: u32 = p.ident().parse().unwrap();
            return tcx.mk(TyKind::Param(ParamId(1000 + n)));
        }
        if p.eat("@") {
            let n = p.ident();
            let d = self.def(&n);
            let args = self.args(p);
            return tcx.mk(TyKind::Projection(d, tcx.list(args)));
        }
        if p.eat("?") {
            let n = p.ident();
            if let Some(rest) = n.strip_prefix('i').or_else(|| n.strip_prefix('f')) {
                let float = n.starts_with('f');
                let _: usize = rest.parse().unwrap();
                let inf = &mut self.inf;
                return *self.num_vars.entry(n.clone()).or_insert_with(|| inf.fresh_numeric(float));
            }
            return self.var(n.parse().unwrap());
        }
        let name = p.ident();
        match name.as_str() {
            "bool" => return tcx.mk(TyKind::Bool),
            "str" => return tcx.mk(TyKind::Str),
            "u8" => return tcx.mk(TyKind::Uint(UintTy::U8)),
            "u16" => return tcx.mk(TyKind::Uint(UintTy::U16)),
            "u32" => return tcx.mk(TyKind::Uint(UintTy::U32)),
            "u64" => return tcx.mk(TyKind::Uint(UintTy::U64)),
            "i32" => return tcx.mk(TyKind::Int(crate::ty::IntTy::I32)),
            "f64" => return tcx.mk(TyKind::Float(crate::ty::FloatTy::F64)),
            "fnptr" | "unsafe_fnptr" => {
                let (inputs, output) = self.sig_text(p);
                let sig = crate::ty::FnSig { inputs: tcx.list(inputs), output, unsafety: name == "unsafe_fnptr", variadic: false, abi: crate::ty::Abi::Rust, splat: None };
                return tcx.mk(TyKind::FnPtr(tcx.sig(sig)));
            }
            "pat" => {
                assert!(p.eat("("));
                let t = self.ty(p);
                assert!(p.eat(")"));
                let c = tcx.konst(crate::ty::Const::Value(1));
                return tcx.mk(TyKind::Pat(t, c, c));
            }
            n if n.starts_with("closure") && n[7..].parse::<u32>().is_ok() => {
                let k: u32 = n[7..].parse().unwrap();
                let (inputs, output) = self.sig_text(p);
                let sig = crate::ty::FnSig { inputs: tcx.list(inputs), output, unsafety: false, variadic: false, abi: crate::ty::Abi::Rust, splat: None };
                let c = tcx.closure_id((0, 0, crate::ast::NodeId(k)));
                return tcx.mk(TyKind::Closure(c, tcx.sig(sig), tcx.list(vec![])));
            }
            n if n.starts_with("asyncblock") && n[10..].parse::<u32>().is_ok() => {
                let k: u32 = n[10..].parse().unwrap();
                assert!(p.eat("->"));
                let out = self.ty(p);
                let c = tcx.closure_id((0, 0, crate::ast::NodeId(k)));
                return tcx.mk(TyKind::AsyncBlock(c, out, tcx.list(vec![])));
            }
            n if n.starts_with("fndef") && n[5..].parse::<u32>().is_ok() => {
                let k: u32 = n[5..].parse().unwrap();
                let args = self.args(p);
                return tcx.mk(TyKind::FnDef(DefId(3000 + k), tcx.list(args)));
            }
            "dyn" => {
                let (d, a) = self.bound(p);
                let tr = TraitRef { def: d, args: tcx.list(a), bindings: vec![], assoc_bounds: vec![] };
                return tcx.mk(TyKind::Dyn(tcx.dyn_(crate::ty::DynData { traits: vec![tr] })));
            }
            "opaque" => {
                assert!(p.eat(":"));
                let n = p.ident();
                let o = self.opaques[&n];
                return tcx.mk(TyKind::Opaque(o, tcx.list(vec![])));
            }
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
        let def = DefId(2000 + self.impls.len() as u32);
        if self.real {
            self.base = self.tcx.params.len() as u32;
            let own: Vec<ParamId> = (0..params).map(|_| self.new_param(def)).collect();
            self.tcx_mut().generics[def.0 as usize].own = own;
        }
        let negative = p.eat("!");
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
        if self.real {
            let tcx = self.tcx;
            let m = self.tcx_mut();
            let tref = |d: DefId, a: &[Ty]| TraitRef { def: d, args: tcx.list(a.to_vec()), bindings: vec![], assoc_bounds: vec![] };
            m.impl_index.insert(def, m.impls.len());
            m.impls.push(ImplDef { def, self_ty, trait_ref: Some(tref(tr, &args)), negative, partial: false });
            m.predicates[def.0 as usize] = wheres.iter().map(|(t, d, a)| Pred::Trait(*t, tref(*d, a))).collect();
        }
        ToyImpl { params, self_ty, tr, args, wheres }
    }

    /// Adds the environment clause `T: Trait<A>`.
    pub fn env(&mut self, text: &str) {
        let (t, d, a) = self.goal_parts(text);
        let tcx = self.tcx;
        let tr = TraitRef { def: d, args: tcx.list(a), bindings: vec![], assoc_bounds: vec![] };
        if self.real {
            crate::solve::assemble::elaborate(tcx, t, &tr, &mut self.clauses);
        } else {
            self.clauses.push(Pred::Trait(t, tr));
        }
    }

    fn goal_parts(&mut self, text: &str) -> (Ty, DefId, Vec<Ty>) {
        let mut p = P { s: text.as_bytes(), i: 0 };
        let t = self.ty(&mut p);
        assert!(p.eat(":"));
        let (d, a) = self.bound(&mut p);
        assert!(p.at_end());
        (t, d, a)
    }

    /// What the closure `text` holds (`closure1(u8) -> u8`), for the traits that look inside it.
    pub fn upvars(&mut self, closure: &str, held: &[&str]) {
        let c = self.parse_ty(closure);
        let held: Vec<Ty> = held.iter().map(|h| self.parse_ty(h)).collect();
        let (TyKind::Closure(id, ..) | TyKind::AsyncBlock(id, ..)) = self.tcx.kind(c) else { panic!("not a closure") };
        self.inf.upvars.insert(id, held);
    }

    /// A bound on a variable, as the checker's obligations (`?0: Fn<(u8,)>`).
    pub fn var_bound(&mut self, text: &str) {
        let (t, d, a) = self.goal_parts(text);
        let tr = TraitRef { def: d, args: self.tcx.list(a), bindings: vec![], assoc_bounds: vec![] };
        self.inf.bounds.push(Pred::Trait(t, tr));
    }

    /// Evaluates a goal built by hand (real path).
    pub fn eval_goal(&mut self, goal: Goal) -> Response {
        let scan = ScanImpls(self.tcx);
        let mut ev = Evaluator::real(self.tcx, &mut self.inf, &self.envs, &scan);
        let r = ev.evaluate(goal);
        self.picked = ev.picked;
        r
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
        if self.real {
            let scan = ScanImpls(self.tcx);
            let mut ev = Evaluator::real(self.tcx, &mut self.inf, &self.envs, &scan);
            if let Some(f) = self.fuel {
                ev.fuel = f;
            }
            let r = ev.evaluate(goal);
            self.picked = ev.picked;
            return r;
        }
        let mut ev = Evaluator::new(self.tcx, &mut self.inf, &self.envs, &self.impls).with_coinductive(self.auto.clone());
        ev.evaluate(goal)
    }

    /// The candidates of the goal `T: Trait<A>` and what each gives (real path).
    pub fn candidates(&mut self, text: &str) -> Vec<Candidate> {
        let (t, d, a) = self.goal_parts(text);
        let env = self.envs.intern(self.clauses.clone());
        let goal = Goal::trait_goal(env, t, d, self.tcx.list(a));
        let scan = ScanImpls(self.tcx);
        let mut ev = Evaluator::real(self.tcx, &mut self.inf, &self.envs, &scan);
        ev.candidates(goal)
    }

    pub fn tcx(&self) -> &'static TyCtxt<'static> {
        self.tcx
    }

    pub fn envs(&self) -> &EnvInterner {
        &self.envs
    }

    /// The type written as text.
    pub fn ty_of(&mut self, text: &str) -> Ty {
        let mut p = P { s: text.as_bytes(), i: 0 };
        self.ty(&mut p)
    }

    /// Adds a predicate to impl number `n` (real path), as the text's tables do not say it.
    pub fn add_impl_pred(&mut self, n: usize, p: Pred) {
        let d = self.tcx.impls[n].def;
        self.tcx_mut().predicates[d.0 as usize].push(p);
    }

    /// The `DefId` the text's name has.
    pub fn id(&mut self, name: &str) -> DefId {
        self.def(name)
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
