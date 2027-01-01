//! Rules of items as written: what an impl must and may define (E0046,
//! E0407, E0437, E0438, E0323 to E0325), names defined twice (E0428,
//! E0201, E0124, E0403, E0415, E0416), undeclared lifetimes (E0261), `_`
//! in signatures (E0121), recursive types (E0072) and the number of
//! generic arguments (E0107).

use crate::ast::{Ast, Kind, NodeId};
use crate::borrowck::Diagnostic;
use crate::error::{Code, ErrorKind};
use crate::hash::{FastMap, FastSet};
use crate::resolve::{DefId, DefKind, Res, Resolver};
use crate::session::{ParsedCrate, Session, has_attribute};
use crate::ty::{AdtKind, Ty, TyCtxt, TyKind};

struct Check<'a, 's> {
    session: &'a Session,
    r: &'a Resolver<'s>,
    crates: &'a [ParsedCrate<'s>],
    ast: &'a Ast<'s>,
    k: u32,
    f: u32,
    out: Vec<Diagnostic>,
    /// In the return type of an `async fn` or one with `impl Trait`: lowered twice, so what is wrong there is said twice.
    twice: bool,
    fn_twice: bool,
    /// Inside a `reuse`: the generics a path leaves out are inferred.
    deleg: u32,
    /// The lifetimes of the items around that the one being walked does not see.
    around: Vec<&'s str>,
    /// Inside `<T as Trait>`: the lifetimes a trait path leaves out are inferred.
    qself: u32,
}

/// A name as hygiene compares it.
type Name<'s> = (&'s str, u32);

/// How many generic parameters an item has.
struct Counts {
    lifetimes: usize,
    /// Types and constants without defaults.
    required: usize,
    total: usize,
}

fn name_of(ast: &Ast, n: NodeId) -> Option<NodeId> {
    ast.child(n, Kind::Name)
}

impl<'s> Check<'_, 's> {
    fn report(&mut self, n: NodeId, kind: ErrorKind) {
        self.out.push(self.session.diagnostic_at(self.ast, n, self.k, kind));
    }

    fn name(&self, n: NodeId) -> Option<(NodeId, Name<'s>)> {
        let at = name_of(self.ast, n)?;
        let t = self.ast.token(at);
        Some((at, (t.ident_name(), self.r.item_ctx_of(t.0))))
    }

    /// Records `name` in `seen`; reports it there already.
    fn once<K: std::hash::Hash + Eq>(&mut self, seen: &mut FastSet<K>, key: K, at: NodeId, kind: ErrorKind) {
        if !seen.insert(key) {
            self.report(at, kind);
        }
    }

    /// The items of a module or block (and of the `extern` blocks in it).
    fn namespace(&mut self, n: NodeId, seen: &mut FastSet<(Name<'s>, bool)>) {
        let ast = self.ast;
        for &c in ast.children(n) {
            if ast.kind(c) == Kind::ExternBlock {
                self.namespace(c, seen);
                continue;
            }
            let fields = ast.child(c, Kind::NamedFields).is_some();
            let namespaces: &[bool] = match ast.kind(c) {
                Kind::Struct if !fields => &[false, true],
                Kind::Struct | Kind::Union | Kind::Enum | Kind::Trait | Kind::TraitAlias | Kind::TypeAlias | Kind::Mod => &[false],
                Kind::Fn | Kind::Const | Kind::Static => &[true],
                _ => continue,
            };
            let Some((at, name)) = self.name(c) else { continue };
            if name.0 == "_" {
                continue;
            }
            // `#[eii(name)]` (or the item's name) defines a macro of that name.
            if matches!(ast.kind(c), Kind::Fn | Kind::Static)
                && let Some(a) = ast.children(c).iter().copied().find(|&a| ast.kind(a) == Kind::Attribute && {
                    let t = ast.text(a);
                    t.starts_with("#[eii(") || t.trim() == "#[eii]"
                })
            {
                let t = ast.text(a).to_string();
                let given = t.strip_prefix("#[eii(").map(|x| x.split(|ch: char| ch == ')' || ch == ',').next().unwrap_or("").trim());
                let mac: &'s str = match given {
                    Some(g) if !g.is_empty() && g.chars().all(|ch| ch.is_alphanumeric() || ch == '_') => Box::leak(g.to_string().into_boxed_str()),
                    _ => name.0,
                };
                if !seen.insert(((mac, u32::MAX - 1), false)) {
                    self.report(a, ErrorKind::DefinedTwice);
                }
                // The declaration is found to be the constant of that name.
                if ast.children(n).iter().any(|&o| ast.kind(o) == Kind::Const && self.name(o).is_some_and(|x| x.1 == name)) {
                    let at = ast.child(c, Kind::Name).unwrap_or(at);
                    self.report(at, ErrorKind::TypeAsValue);
                    if ast.kind(c) == Kind::Fn {
                        self.report(ast.child(c, Kind::Params).unwrap_or(c), ErrorKind::TypeAsValue);
                    }
                }
            }
            for &value in namespaces {
                if !seen.insert((name, value)) {
                    // (An item is said from its visibility on.)
                    self.report(ast.child(c, Kind::Visibility).unwrap_or(at), ErrorKind::DefinedTwice);
                    break;
                }
            }
        }
    }

    fn generics_of(&mut self, n: NodeId, outer: &[Name<'s>]) -> Vec<Name<'s>> {
        let ast = self.ast;
        let mut seen: FastSet<Name<'s>> = outer.iter().copied().collect();
        let mut lifetimes = FastSet::default();
        let mut here = outer.to_vec();
        let Some(g) = ast.child(n, Kind::Generics) else { return here };
        for &p in ast.children(g) {
            match ast.kind(p) {
                Kind::LifetimeParam => {
                    if let Some(&l) = ast.children(p).iter().find(|&&c| ast.kind(c) == Kind::Lifetime) {
                        let t = ast.token(l);
                        self.once(&mut lifetimes, (t.0, if self.r.in_opaque_body(t.0) { self.r.ctx_of(t.0) } else { 0 }), l, ErrorKind::ParameterTwice);
                    }
                }
                _ => {
                    if let Some((at, name)) = self.name(p) {
                        self.once(&mut seen, name, at, ErrorKind::ParameterTwice);
                        here.push(name);
                    }
                }
            }
        }
        here
    }

    fn bindings(&mut self, p: NodeId, seen: &mut FastSet<Name<'s>>, again: &ErrorKind) {
        let ast = self.ast;
        match ast.kind(p) {
            Kind::IdentPat if self.r.res_of(self.k as usize, self.f as usize, p).is_none() => {
                if let Some((at, name)) = self.name(p) {
                    self.once(seen, name, at, again.clone());
                }
            }
            // Each alternative binds the same names.
            Kind::OrPat => {
                let before = seen.clone();
                let mut after = before.clone();
                for &alt in ast.children(p) {
                    let mut mine = before.clone();
                    self.bindings(alt, &mut mine, again);
                    after.extend(mine);
                }
                *seen = after;
                return;
            }
            _ => {}
        }
        for &c in ast.children(p) {
            if crate::lower::is_pattern(ast.kind(c)) || ast.kind(c) == Kind::FieldPat {
                self.bindings(c, seen, again);
            }
        }
    }

    /// The first `_` under a type of a signature.
    fn hole(&self, n: NodeId) -> Option<NodeId> {
        match self.ast.kind(n) {
            Kind::InferType => Some(n),
            k if crate::lower::is_expr(k) => None,
            _ => self.ast.children(n).iter().find_map(|&c| self.hole(c)),
        }
    }

    fn signature(&mut self, n: NodeId) {
        let ast = self.ast;
        let mut types = Vec::new();
        match ast.kind(n) {
            Kind::Fn => {
                for &c in ast.children(n) {
                    match ast.kind(c) {
                        Kind::Params => types.extend(ast.children(c).iter().filter_map(|&p| ast.children(p).iter().copied().find(|&t| crate::lower::is_type(ast.kind(t))))),
                        Kind::RetType => types.push(c),
                        _ => {}
                    }
                }
            }
            Kind::Const | Kind::Static | Kind::TypeAlias | Kind::Impl | Kind::FieldDef | Kind::TupleField => {
                types.extend(ast.children(n).iter().copied().filter(|&t| crate::lower::is_type(ast.kind(t)) || ast.kind(t) == Kind::ImplTrait))
            }
            Kind::Struct | Kind::Enum | Kind::Union => {}
            _ => return,
        }
        // (Each `_`: a macro's type used twice is two errors.)
        let mut holes: Vec<NodeId> = types.iter().filter_map(|&t| self.hole(t)).collect();
        // A struct, enum, union or alias: the parameters' defaults and the
        // bounds too.
        if matches!(ast.kind(n), Kind::Struct | Kind::Enum | Kind::Union | Kind::TypeAlias) {
            holes.extend(ast.children(n).iter().filter(|&&c| matches!(ast.kind(c), Kind::Generics | Kind::WhereClause)).filter_map(|&c| self.hole(c)));
        }
        // (Those written in the file are one error; those a macro wrote, one each.)
        let mut written = false;
        for hole in holes {
            if ast.is_original(hole) {
                if written {
                    continue;
                }
                written = true;
            }
            self.report(hole, ErrorKind::HoleInSignature);
        }
    }

    fn ast_of(&self, d: DefId) -> &Ast<'s> {
        let def = &self.r.defs[d.0 as usize];
        &self.crates[def.krate as usize].files[def.file as usize].ast
    }

    fn counts(&self, d: DefId) -> Option<Counts> {
        let def = &self.r.defs[d.0 as usize];
        if !matches!(def.kind, DefKind::Struct | DefKind::Enum | DefKind::Union | DefKind::Trait | DefKind::TypeAlias | DefKind::Fn | DefKind::AssocType) {
            return None;
        }
        let ast = &self.crates[def.krate as usize].files[def.file as usize].ast;
        let mut c = Counts { lifetimes: 0, required: 0, total: 0 };
        for &p in ast.child(def.node, Kind::Generics).map(|g| ast.children(g)).unwrap_or_default() {
            match ast.kind(p) {
                Kind::LifetimeParam => c.lifetimes += 1,
                kind => {
                    c.total += 1;
                    let defaulted = ast.children(p).iter().enumerate().any(|(i, &x)| {
                        match kind {
                            Kind::TypeParam => crate::lower::is_type(ast.kind(x)),
                            _ => i > 0 && !matches!(ast.kind(x), Kind::Name | Kind::Attribute) && ast.children(p).iter().take(i).any(|&y| crate::lower::is_type(ast.kind(y))),
                        }
                    });
                    c.required += !defaulted as usize;
                }
            }
        }
        Some(c)
    }

    fn arguments(&mut self, path: NodeId, in_type: bool) {
        let ast = self.ast;
        let segments: Vec<NodeId> = ast.children(path).iter().copied().filter(|&s| ast.kind(s) == Kind::Segment).collect();
        // (`Vec::<A, B>::new`: the type's segment, with the item it names left over.)
        let (d, left) = match self.r.res_of(self.k as usize, self.f as usize, path) {
            Some(&Res::Def(d)) => (d, 0),
            Some(Res::Partial(base, n)) if !in_type => match **base {
                Res::Def(d) if matches!(self.r.defs[d.0 as usize].kind, DefKind::Struct | DefKind::Enum | DefKind::Union) => (d, *n as usize),
                _ => return,
            },
            _ => return,
        };
        // A variant: the arguments are the enum's, written on either segment.
        let (d, variant) = match self.r.defs[d.0 as usize].kind {
            DefKind::Variant if !in_type => match self.r.defs[d.0 as usize].parent.and_then(|m| self.r.modules[m.0 as usize].def) {
                Some(e) if self.r.defs[e.0 as usize].kind == DefKind::Enum => (e, true),
                _ => return,
            },
            _ => (d, false),
        };
        // (A function a `reuse` defines has the generics of its target.)
        let deleg = matches!(self.ast_of(d).kind(self.r.defs[d.0 as usize].node), Kind::Delegation | Kind::UseTree);
        // (The lifetimes of a trait's function are generics of the one it defines.)
        let deleg_trait = deleg && {
            let def = &self.r.defs[d.0 as usize];
            let a = self.ast_of(d);
            a.child(def.node, Kind::Path).is_some_and(|p| {
                a.child(p, Kind::QSelf).is_some()
                    || matches!(self.r.res_of(def.krate as usize, def.file as usize, p), Some(&Res::Def(t)) if self.r.defs[t.0 as usize].kind == DefKind::AssocFn)
            })
        };
        let Some(c) = self.counts(d) else { return };
        let assoc = self.r.defs[d.0 as usize].kind == DefKind::AssocType;
        let Some(&last) = segments.len().checked_sub(left + 1).and_then(|i| segments.get(i)) else { return };
        let last = if variant && ast.child(last, Kind::GenericArgs).is_none() && segments.len() >= 2 { segments[segments.len() - 2] } else { last };
        if ast.child(last, Kind::FnSugar).is_some() {
            // `Trait(A) -> B` is for the `Fn` traits only.
            let def = &self.r.defs[d.0 as usize];
            if def.kind == DefKind::Trait && !matches!(def.name, "Fn" | "FnMut" | "FnOnce" | "AsyncFn" | "AsyncFnMut" | "AsyncFnOnce") {
                // (Without `unboxed_closures` it is a gate's to say.)
                let enabled = self.crates[self.k as usize].files.first().is_some_and(|file| {
                    let fa = &file.ast;
                    fa.children(fa.root).iter().any(|&x| fa.kind(x) == Kind::InnerAttribute && fa.tokens_of(x).iter().any(|w| w.0 == "unboxed_closures"))
                });
                if enabled {
                    let tast = &self.crates[def.krate as usize].files[def.file as usize].ast;
                    let output = tast.children(def.node).iter().any(|&c| tast.kind(c) == Kind::TypeAlias && name_of(tast, c).is_some_and(|x| tast.token(x).ident_name() == "Output"));
                    // (The sugar has no lifetime to give: `Foo(isize)` of `Foo<'a, T>`.)
                    if c.total < 1 || c.required > 1 || c.lifetimes > 0 && self.qself == 0 {
                        self.report(path, ErrorKind::GenericCount);
                    }
                    if !output {
                        self.report(path, ErrorKind::AssocTypeNotFound);
                    }
                }
            }
            return;
        }
        // (The name written is the item's: not an alias of an import.)
        // (The lifetimes and the types and constants are counted, and said, apart.)
        let (lifetimes_wrong, types_wrong) = match ast.child(last, Kind::GenericArgs) {
            // (An associated type's lifetimes are not elided.)
            None => (in_type && assoc && c.lifetimes > 0, in_type && c.required > 0 && self.deleg == 0 && !deleg),
            Some(g) => {
                let args = ast.children(g);
                let lifetimes = args.iter().filter(|&&a| ast.kind(a) == Kind::Lifetime).count();
                // (`Foo<N = 3>` of `const N`: the constraint is an argument that was mistaken, said so elsewhere.)
                let mistaken = {
                    let def = &self.r.defs[d.0 as usize];
                    let dast = self.ast_of(d);
                    let consts: Vec<&str> = dast
                        .child(def.node, Kind::Generics)
                        .map(|gg| dast.children(gg).iter().filter(|&&p| dast.kind(p) == Kind::ConstParam).filter_map(|&p| name_of(dast, p).map(|x| dast.token(x).ident_name())).collect())
                        .unwrap_or_default();
                    args.iter().filter(|&&a| ast.kind(a) == Kind::AssocConstraint && ast.child(a, Kind::Name).is_some_and(|x| consts.contains(&ast.token(x).ident_name()))).count()
                };
                let others = args.iter().filter(|&&a| !matches!(ast.kind(a), Kind::Lifetime | Kind::AssocConstraint)).count() + mistaken;
                ((lifetimes != 0 || assoc) && lifetimes != c.lifetimes && !deleg_trait, !deleg && (others > c.total || others < c.required && (in_type || others > 0)))
            }
        };
        // A type where a constant is wanted, or the other way round (E0747).
        if let Some(g) = ast.child(last, Kind::GenericArgs)
            && !deleg
            && !assoc
        {
            let def = &self.r.defs[d.0 as usize];
            let dast = self.ast_of(d);
            let wants: Vec<bool> = dast
                .child(def.node, Kind::Generics)
                .map(|gg| dast.children(gg).iter().filter(|&&p| dast.kind(p) != Kind::LifetimeParam).map(|&p| dast.kind(p) == Kind::ConstParam).collect())
                .unwrap_or_default();
            let args: Vec<NodeId> = ast.children(g).iter().copied().filter(|&a| !matches!(ast.kind(a), Kind::Lifetime | Kind::AssocConstraint)).collect();
            for (i, &a) in args.iter().enumerate() {
                let Some(&want_const) = wants.get(i) else { break };
                // Some(true): a constant; Some(false): a type; None: not known.
                let got = match ast.kind(a) {
                    Kind::Literal | Kind::Unary | Kind::Block | Kind::ConstBlock => Some(true),
                    Kind::PathType => ast.children(a).first().and_then(|&pp| match self.r.res_of(self.k as usize, self.f as usize, pp) {
                        Some(Res::Generic(g)) => Some(ast.kind(*g) == Kind::ConstParam),
                        Some(Res::Def(x)) => match self.r.defs[x.0 as usize].kind {
                            DefKind::Const | DefKind::AssocConst => Some(true),
                            DefKind::Struct | DefKind::Enum | DefKind::Union | DefKind::TypeAlias | DefKind::AssocType | DefKind::Trait => Some(false),
                            _ => None,
                        },
                        Some(Res::PrimTy(_)) => Some(false),
                        // (Not found: said so, and that a constant was wanted.)
                        None if want_const && ast.children(pp).iter().filter(|&&c| ast.kind(c) == Kind::Segment).count() == 1 => Some(false),
                        _ => None,
                    }),
                    Kind::InferType => None,
                    k if crate::lower::is_type(k) => Some(false),
                    _ => None,
                };
                // (The other ways round are said when the arguments are lowered.)
                if in_type && want_const && got == Some(false) {
                    self.report(a, ErrorKind::ArgumentOrder);
                }
                // (After the first, the rest are said no more.)
                if got.is_some_and(|g| g != want_const) {
                    break;
                }
            }
        }
        for wrong in [lifetimes_wrong, types_wrong] {
            if wrong {
                self.report(path, ErrorKind::GenericCount);
                if self.twice {
                    self.report(path, ErrorKind::GenericCountAgain);
                }
            }
        }
    }

    fn walk(&mut self, n: NodeId, parent: Kind, lifetimes: &mut Vec<&'s str>, generics: &[Name<'s>]) {
        let ast = self.ast;
        let kind = ast.kind(n);
        if matches!(kind, Kind::MacroRules | Kind::MacroDef | Kind::TokenTree | Kind::Attribute | Kind::InnerAttribute | Kind::Use | Kind::Visibility) {
            return;
        }
        let item = matches!(
            kind,
            Kind::Fn | Kind::Struct | Kind::Union | Kind::Enum | Kind::Trait | Kind::TraitAlias | Kind::Impl | Kind::TypeAlias | Kind::Const | Kind::Static | Kind::Mod
        );
        let member = matches!(parent, Kind::Impl | Kind::Trait);
        let mark = lifetimes.len();
        let mut outer = Vec::new();
        let around = self.around.len();
        let mut inner = generics.to_vec();
        if item {
            // Only the members of an impl or trait see its parameters.
            if !member {
                outer = std::mem::take(lifetimes);
                self.around.extend(outer.iter().copied());
                inner = Vec::new();
            }
            inner = self.generics_of(n, &inner);
        }
        for g in [ast.child(n, Kind::Generics), ast.child(n, Kind::ForLifetimes)].into_iter().flatten() {
            for &p in ast.children(g) {
                if ast.kind(p) == Kind::LifetimeParam {
                    lifetimes.extend(ast.children(p).iter().filter(|&&c| ast.kind(c) == Kind::Lifetime).map(|&c| lifetime_key(ast.token(c).0)));
                }
            }
        }
        // `for<'a> T: Trait<'a>` and the like, written before what they
        // bind in.
        if kind == Kind::WherePredicate || kind == Kind::TraitBound {
            if let Some(g) = ast.child(n, Kind::ForLifetimes) {
                for &p in ast.children(g) {
                    lifetimes.extend(ast.children(p).iter().filter(|&&c| ast.kind(c) == Kind::Lifetime).map(|&c| lifetime_key(ast.token(c).0)));
                }
            }
        }
        // `for<T> (): Sized`: a type bound where a parameter has the name.
        if matches!(kind, Kind::WherePredicate | Kind::TraitBound)
            && let Some(g) = ast.child(n, Kind::ForLifetimes)
        {
            let mut seen: FastSet<Name<'s>> = generics.iter().copied().collect();
            for &p in ast.children(g) {
                if matches!(ast.kind(p), Kind::TypeParam | Kind::ConstParam)
                    && let Some((at, name)) = self.name(p)
                {
                    self.once(&mut seen, name, at, ErrorKind::ParameterTwice);
                }
            }
        }
        if kind == Kind::UnsafeBinderType {
            lifetimes.extend(ast.children(n).iter().filter(|&&c| ast.kind(c) == Kind::Lifetime).map(|&c| lifetime_key(ast.token(c).0)));
        }
        match kind {
            k if k == ast.kind(ast.root) || k == Kind::Mod || k == Kind::Block => {
                let mut seen = FastSet::default();
                self.namespace(n, &mut seen);
            }
            Kind::Enum => {
                let mut seen = FastSet::default();
                for &v in ast.children(n) {
                    if ast.kind(v) == Kind::Variant
                        && let Some((at, name)) = self.name(v)
                    {
                        self.once(&mut seen, name, at, ErrorKind::DefinedTwice);
                    }
                }
            }
            Kind::Trait | Kind::Impl => {
                let again = if kind == Kind::Trait { ErrorKind::DefinedTwice } else { ErrorKind::MemberTwice };
                let mut seen = FastSet::default();
                for &m in ast.children(n) {
                    if matches!(ast.kind(m), Kind::Fn | Kind::Const | Kind::TypeAlias)
                        && let Some((at, name)) = self.name(m)
                        && name.0 != "_"
                    {
                        let inherent = kind == Kind::Impl && ast.child(n, Kind::ImplTrait).is_none();
                        let why = if inherent && ast.kind(m) == Kind::Fn { ErrorKind::TwoImplsDefine } else { again.clone() };
                        // (Of a trait's, hygiene does not tell items apart: they are the trait's.)
                        let name = if inherent { name } else { (name.0, 0) };
                        self.once(&mut seen, (name, ast.kind(m) == Kind::TypeAlias), at, why);
                    }
                }
            }
            Kind::NamedFields => {
                let mut seen = FastSet::default();
                for &f in ast.children(n) {
                    if ast.kind(f) == Kind::FieldDef
                        && let Some((at, name)) = self.name(f)
                    {
                        // (Only a macro 2.0's own fields are told apart.)
                        let name = if self.r.in_opaque_body(self.ast.token(at).0) { name } else { (name.0, 0) };
                        self.once(&mut seen, name, at, ErrorKind::FieldTwice);
                    }
                }
            }
            Kind::Params => {
                let mut seen = FastSet::default();
                for &p in ast.children(n) {
                    if ast.kind(p) == Kind::Param
                        && let Some(&pat) = ast.children(p).iter().find(|&&c| crate::lower::is_pattern(ast.kind(c)))
                    {
                        self.bindings(pat, &mut seen, &ErrorKind::ParameterBoundTwice);
                    }
                }
            }
            Kind::MatchArm | Kind::LetStmt | Kind::Let | Kind::For => {
                if let Some(&pat) = ast.children(n).iter().find(|&&c| crate::lower::is_pattern(ast.kind(c))) {
                    self.bindings(pat, &mut FastSet::default(), &ErrorKind::BoundTwice);
                }
            }
            Kind::Lifetime => {
                let t = ast.token(n).0;
                let used = !matches!(parent, Kind::Block | Kind::Loop | Kind::While | Kind::For | Kind::Break | Kind::Continue | Kind::LifetimeParam | Kind::UnsafeBinderType);
                if used && lifetime_key(t) != "static" && t != "'_" && !lifetimes.contains(&lifetime_key(t)) {
                    let why = if self.around.contains(&lifetime_key(t)) { ErrorKind::OuterGeneric } else { ErrorKind::UndeclaredLifetime };
                    self.report(n, why);
                }
            }
            Kind::Path => match parent {
                Kind::PathType | Kind::TraitBound | Kind::ImplTrait => self.arguments(n, true),
                Kind::PathExpr | Kind::StructExpr => self.arguments(n, false),
                _ => {}
            },
            _ => {}
        }
        self.signature(n);
        let saved = (self.twice, self.fn_twice);
        if kind == Kind::Fn {
            let is_async = ast.children(n).iter().any(|&c| ast.kind(c) == Kind::Keyword && ast.token(c).0 == "async");
            let mut stack: Vec<NodeId> = ast.child(n, Kind::RetType).into_iter().collect();
            let mut opaque = false;
            while let Some(x) = stack.pop() {
                opaque |= ast.kind(x) == Kind::ImplTraitType;
                stack.extend(ast.children(x).iter().copied());
            }
            self.fn_twice = is_async || opaque;
        }
        if kind == Kind::RetType {
            self.twice = self.fn_twice;
        }
        self.deleg += (kind == Kind::Delegation) as u32;
        self.qself += (kind == Kind::QSelf) as u32;
        for &c in ast.children(n) {
            self.walk(c, kind, lifetimes, &inner);
        }
        self.deleg -= (kind == Kind::Delegation) as u32;
        self.qself -= (kind == Kind::QSelf) as u32;
        (self.twice, self.fn_twice) = saved;
        self.around.truncate(around);
        if item && !member {
            *lifetimes = outer;
        } else {
            lifetimes.truncate(mark);
        }
    }

    /// The functions the `reuse`s of a trait's impl define, against what the
    /// trait has: added to `mine`. (`reuse Tr::*` and `reuse impl` define
    /// one for each member of `Tr`, constants and types too.)
    fn reused(&mut self, imp: NodeId, trait_: DefId, theirs: &[(&str, Kind, bool)], mine: &mut FastSet<(&'s str, Kind)>) {
        let ast = self.ast;
        let is_reuse_impl = ast.kind(imp) == Kind::Delegation;
        let reuses: Vec<NodeId> = if is_reuse_impl {
            vec![imp]
        } else {
            ast.children(imp).iter().copied().filter(|&c| ast.kind(c) == Kind::Delegation).collect()
        };
        let explicit: Vec<(&str, Kind)> = ast
            .children(imp)
            .iter()
            .copied()
            .filter(|&m| matches!(ast.kind(m), Kind::Fn | Kind::Const | Kind::TypeAlias))
            .filter_map(|m| Some((ast.token(name_of(ast, m)?).ident_name(), ast.kind(m))))
            .collect();
        let last_name = |p: NodeId| {
            ast.children(p).iter().rev().find(|&&c| ast.kind(c) == Kind::Segment).and_then(|&s| ast.child(s, Kind::Name))
        };
        // (A glob does not define what a `reuse` of a name beside it does.)
        let mut explicit = explicit;
        for &r in &reuses {
            if is_reuse_impl || ast.children(r).iter().any(|&c| ast.kind(c) == Kind::UseGlob) {
                continue;
            }
            let entries: Vec<NodeId> = match ast.child(r, Kind::UseGroup) {
                Some(g) => ast.children(g).to_vec(),
                None => vec![r],
            };
            for t in entries {
                let name = ast.child(t, Kind::Rename).and_then(|x| ast.child(x, Kind::Name)).or_else(|| ast.child(t, Kind::Path).and_then(last_name));
                if let Some(n) = name {
                    explicit.push((ast.token(n).ident_name(), Kind::Fn));
                }
            }
        }
        let mut defined: FastSet<&str> = FastSet::default();
        // The signature of a function, to say what a duplicate lacks.
        let shape = |d: DefId| -> (usize, bool) {
            let def = &self.r.defs[d.0 as usize];
            let a = &self.crates[def.krate as usize].files[def.file as usize].ast;
            let params = a.child(def.node, Kind::Params).map_or(0, |p| a.children(p).iter().filter(|&&c| matches!(a.kind(c), Kind::Param | Kind::SelfParam)).count());
            (params, a.child(def.node, Kind::RetType).is_some())
        };
        for reuse in reuses {
            // (Several errors of one `reuse` are at different nodes of it.)
            let mut spread = ast.children(reuse).iter().copied().filter(|&c| !matches!(ast.kind(c), Kind::Attribute | Kind::DocComment)).collect::<Vec<_>>();
            spread.insert(0, reuse);
            let mut spots = spread.into_iter().cycle();
            // (name, the member's kind in the glob's trait, target function)
            let mut made: Vec<(&'s str, Kind, Option<DefId>)> = Vec::new();
            let glob = is_reuse_impl || ast.children(reuse).iter().any(|&c| ast.kind(c) == Kind::UseGlob);
            if glob {
                // The trait: `reuse impl Tr for T`, or the prefix.
                let tp = if is_reuse_impl {
                    ast.children(reuse).iter().copied().find(|&c| ast.kind(c) == Kind::PathType).and_then(|t| ast.children(t).first().copied())
                } else {
                    ast.child(reuse, Kind::Path)
                };
                let Some(Res::Def(td)) = tp.and_then(|p| self.r.res_of(self.k as usize, self.f as usize, p)).cloned() else { continue };
                if self.r.defs[td.0 as usize].kind != DefKind::Trait {
                    continue;
                }
                let def = &self.r.defs[td.0 as usize];
                let o = &self.crates[def.krate as usize].files[def.file as usize].ast;
                let tm = def.module;
                let mut members: Vec<(&'s str, Kind)> = Vec::new();
                for &m in o.children(def.node) {
                    if matches!(o.kind(m), Kind::Fn | Kind::Const | Kind::TypeAlias)
                        && let Some(n) = name_of(o, m)
                    {
                        members.push((o.token(n).ident_name(), o.kind(m)));
                    }
                }
                members.sort_by_key(|m| m.1 != Kind::Fn);
                for (n, k) in members {
                    if explicit.contains(&(n, k)) {
                        continue;
                    }
                    let target = tm.and_then(|tm| match self.r.lookup(tm, n, crate::resolve::Ns::Value, tm) {
                        Some(Res::Def(d)) => Some(d),
                        _ => None,
                    });
                    made.push((n, k, target.filter(|_| k == Kind::Fn)));
                }
            } else if let Some(g) = ast.child(reuse, Kind::UseGroup) {
                for &t in ast.children(g) {
                    let Some(p) = ast.child(t, Kind::Path) else { continue };
                    let name = ast.child(t, Kind::Rename).and_then(|r| ast.child(r, Kind::Name)).or_else(|| last_name(p));
                    if let Some(n) = name {
                        let target = match self.r.res_of(self.k as usize, self.f as usize, p) {
                            Some(&Res::Def(d)) if self.r.defs[d.0 as usize].kind == DefKind::AssocFn => Some(d),
                            _ => None,
                        };
                        made.push((ast.token(n).ident_name(), Kind::Fn, target));
                    }
                }
            } else if let Some(p) = ast.child(reuse, Kind::Path) {
                let name = ast.child(reuse, Kind::Rename).and_then(|r| ast.child(r, Kind::Name)).or_else(|| last_name(p));
                if let Some(n) = name {
                    let target = match self.r.res_of(self.k as usize, self.f as usize, p) {
                        Some(&Res::Def(d)) if matches!(self.r.defs[d.0 as usize].kind, DefKind::AssocFn | DefKind::Fn) => Some(d),
                        _ => None,
                    };
                    made.push((ast.token(n).ident_name(), Kind::Fn, target));
                }
            }
            for (n, from, target) in made {
                if !defined.insert(n) {
                    // A function twice: the second has no signature to call
                    // with (its parameters and result are missing).
                    self.report(reuse, ErrorKind::ReuseTwice);
                    if let Some((params, ret)) = target.map(shape) {
                        if params > 0 {
                            self.report(reuse, ErrorKind::WrongArgCount);
                        }
                        if ret {
                            self.report(reuse, ErrorKind::MismatchedTypes);
                        }
                    }
                    continue;
                }
                // Not a function of the trait it is for: the other sort of
                // member of that name, or none.
                if !theirs.iter().any(|t| t.0 == n && t.1 == Kind::Fn) {
                    let why = if theirs.iter().any(|t| t.0 == n) { ErrorKind::MethodNotMember } else { ErrorKind::NoTraitMethod };
                    self.report(spots.next().unwrap_or(reuse), why);
                }
                // A constant or type reached by a glob is no function.
                if from != Kind::Fn {
                    self.report(spots.next().unwrap_or(reuse), ErrorKind::TypeAsValue);
                }
                // Called with the parameters of the trait's function, which
                // the target need not take as many of.
                if let Some(t) = target {
                    let td = &self.r.defs[trait_.0 as usize];
                    let o = &self.crates[td.krate as usize].files[td.file as usize].ast;
                    let theirs_params = o
                        .children(td.node)
                        .iter()
                        .copied()
                        .find(|&m| o.kind(m) == Kind::Fn && name_of(o, m).is_some_and(|x| o.token(x).ident_name() == n))
                        .and_then(|m| o.child(m, Kind::Params))
                        .map(|p| o.children(p).iter().filter(|&&c| matches!(o.kind(c), Kind::Param | Kind::SelfParam)).count());
                    if theirs_params.is_some_and(|c| c != shape(t).0) {
                        self.report(reuse, ErrorKind::WrongArgCount);
                    }
                }
                mine.insert((n, Kind::Fn));
            }
        }
    }

    /// What an impl of a trait defines against what the trait has.
    fn implementation(&mut self, imp: NodeId, trait_: DefId, partial: bool, provided: &FastSet<(DefId, String)>, unsized_self: bool) {
        // (A trait whose `use` failed is not the one that was meant: nothing is judged against it.)
        if self.r.failed_imports.iter().any(|&i| self.r.imports[i].krate == self.k && matches!(self.r.imports[i].kind, crate::resolve::ImportKind::Single(nm) if nm == self.r.defs[trait_.0 as usize].name)) {
            return;
        }
        let ast = self.ast;
        let def = &self.r.defs[trait_.0 as usize];
        if def.kind != DefKind::Trait {
            return;
        }
        let other = &self.crates[def.krate as usize].files[def.file as usize].ast;
        let member = |k: Kind| matches!(k, Kind::Fn | Kind::Const | Kind::TypeAlias);
        let theirs: Vec<(&str, Kind, bool)> = other
            .children(def.node)
            .iter()
            .filter(|&&m| member(other.kind(m)))
            .filter_map(|&m| {
                let name = other.token(name_of(other, m)?).ident_name();
                let required = match other.kind(m) {
                    // (A default body that is unstable is not one to rely on.)
                    Kind::Fn => other.child(m, Kind::Block).is_none() || has_attribute(other, m, "rustc_default_body_unstable"),
                    Kind::Const => !other.children(m).iter().any(|&c| crate::lower::is_expr(other.kind(c))),
                    _ => !other.children(m).iter().any(|&c| crate::lower::is_type(other.kind(c))),
                };
                // An item with `where Self: Sized` is none of an impl for a type that is not (it can never be used).
                let toks: Vec<&str> = other.tokens_of(m).iter().map(|t| t.0).take_while(|&t| t != "{" && t != "=" && t != ";").collect();
                let needs_sized = toks.windows(3).any(|w| w == ["Self", ":", "Sized"]);
                let required = required && !(unsized_self && needs_sized);
                Some((name, other.kind(m), required))
            })
            .collect();
        let opaque = |a: &Ast, n: NodeId| a.children(n).iter().any(|&c| matches!(a.kind(c), Kind::MacroCall));
        let other_opaque = other.children(def.node).iter().any(|&c| other.kind(c) == Kind::Delegation);
        // (A `default impl` need not define everything, and gives the rest
        // to others.)
        // (What a `default impl` of the trait defines is not missing from the others.)
        let theirs: Vec<_> = theirs.into_iter().map(|t| (t.0, t.1, t.2 && !partial && !provided.contains(&(trait_, t.0.to_string())))).collect();
        // (A trait that has two items of one name: an impl's items are matched with the first, so the second is missing.)
        let repeated = theirs.iter().enumerate().any(|(i, t)| t.2 && theirs[..i].iter().any(|u| u.0 == t.0 && u.1 == t.1));
        if opaque(ast, imp) || opaque(other, def.node) || other_opaque {
            return;
        }
        // `#[rustc_must_implement_one_of(a, b)]`: the impl defines one of them.
        let one_of: Vec<String> = other
            .children(def.node)
            .iter()
            .filter(|&&a| other.kind(a) == Kind::Attribute && other.text(a).contains("rustc_must_implement_one_of"))
            .flat_map(|&a| {
                let t = other.text(a);
                let inner = t.split_once("one_of(").map(|x| x.1.trim_end_matches(|c| c == ')' || c == ']' || c == ' ')).unwrap_or("");
                inner.split(',').map(|x| x.trim().to_string()).filter(|x| !x.is_empty()).collect::<Vec<_>>()
            })
            .collect();
        let mut mine = FastSet::default();
        self.reused(imp, trait_, &theirs, &mut mine);
        // Two names are the same member unless both were written in the
        // bodies of different opaque macros 2.0 (hygiene of associated items).
        let r = self.r;
        let same = |a: &str, b: &str| a == b && !(r.in_opaque_body(a) && r.in_opaque_body(b) && r.ctx_of(a) != r.ctx_of(b));
        let mut mine_names: Vec<(&str, Kind)> = Vec::new();
        for &m in ast.children(imp) {
            let kind = ast.kind(m);
            if !member(kind) {
                continue;
            }
            let Some(at) = name_of(ast, m) else { continue };
            let name = ast.token(at).ident_name();
            mine.insert((name, kind));
            mine_names.push((name, kind));
            // The same numbers of parameters as the trait's.
            if let Some(t) = other
                .children(def.node)
                .iter()
                .copied()
                .find(|&t| other.kind(t) == kind && name_of(other, t).is_some_and(|x| other.token(x).ident_name() == name))
            {
                let parameters = |a: &Ast, n: NodeId| a.child(n, Kind::Params).map(|p| a.children(p).iter().filter(|&&c| matches!(a.kind(c), Kind::Param | Kind::SelfParam)).count());
                let types = |a: &Ast, n: NodeId| a.child(n, Kind::Generics).map_or(0, |g| a.children(g).iter().filter(|&&c| a.kind(c) != Kind::LifetimeParam).count());
                let receiver = |a: &Ast, n: NodeId| a.child(n, Kind::Params).is_some_and(|p| a.child(p, Kind::SelfParam).is_some());
                // `#[rustc_splat]` on the same parameter as the trait's.
                let splatted = |a: &Ast, n: NodeId| -> Vec<usize> {
                    a.child(n, Kind::Params)
                        .map(|p| {
                            a.children(p)
                                .iter()
                                .filter(|&&c| matches!(a.kind(c), Kind::Param | Kind::SelfParam))
                                .enumerate()
                                .filter(|&(_, &c)| a.children(c).iter().any(|&x| a.kind(x) == Kind::Attribute && a.text(x).contains("rustc_splat")))
                                .map(|(i, _)| i)
                                .collect()
                        })
                        .unwrap_or_default()
                };
                if kind == Kind::Fn && splatted(ast, m) != splatted(other, t) {
                    self.report(m, ErrorKind::MethodTypeDiffers);
                } else if kind == Kind::Fn && receiver(ast, m) == receiver(other, t) && parameters(ast, m) != parameters(other, t) {
                    // (At the parameters, the first of them.)
                    let at = ast.child(m, Kind::Params).and_then(|p| ast.children(p).iter().copied().find(|&c| matches!(ast.kind(c), Kind::Param | Kind::SelfParam))).unwrap_or(m);
                    self.report(at, ErrorKind::ParamCountDiffers);
                } else if kind != Kind::Fn && types(ast, m) != types(other, t) {
                    self.report(m, ErrorKind::AssocGenericsDiffer);
                } else if kind == Kind::TypeAlias && {
                    let lts = |a: &Ast, n: NodeId| a.child(n, Kind::Generics).map_or(0, |g| a.children(g).iter().filter(|&&c| a.kind(c) == Kind::LifetimeParam).count());
                    lts(ast, m) != lts(other, t)
                } {
                    self.report(m, ErrorKind::LifetimeBindingDiffers);
                } else if kind == Kind::Fn && lifetime_bindings(ast, m).iter().filter(|&&e| e).count() != lifetime_bindings(other, t).iter().filter(|&&e| e).count() {
                    self.report(m, ErrorKind::LifetimeBindingDiffers);
                } else if kind == Kind::Fn && receiver(ast, m) == receiver(other, t) {
                    // (An `impl Trait` argument is a type parameter of its own.)
                    let implicit = |a: &Ast, n: NodeId| {
                        a.child(n, Kind::Params).map_or(0, |p| {
                            a.children(p).iter().filter(|&&c| a.kind(c) == Kind::Param && a.children(c).iter().any(|&x| a.kind(x) == Kind::ImplTraitType)).count()
                        })
                    };
                    if types(ast, m) + implicit(ast, m) != types(other, t) + implicit(other, t) {
                        self.report(m, ErrorKind::AssocGenericsDiffer);
                    } else {
                        // A type parameter where the trait has a constant one (or the other way about).
                        let sorts = |a: &Ast, n: NodeId| -> Vec<String> {
                            a.child(n, Kind::Generics).map_or(Vec::new(), |g| {
                                a.children(g)
                                    .iter()
                                    .filter(|&&c| a.kind(c) != Kind::LifetimeParam)
                                    .map(|&c| if a.kind(c) == Kind::ConstParam { a.tokens_of(c).iter().skip_while(|w| w.0 != ":").map(|w| w.0).collect::<String>() } else { String::new() })
                                    .collect()
                            })
                        };
                        let asynchronous = |a: &Ast, n: NodeId| a.children(n).iter().any(|&c| a.kind(c) == Kind::Keyword && a.token(c).0 == "async");
                        // An `async fn` for a method that returns a boxed future.
                        let plain = !asynchronous(other, t) && !other.tokens_of(t).iter().any(|w| w.0 == "impl");
                        if sorts(ast, m) != sorts(other, t) || asynchronous(ast, m) && plain {
                            self.report(m, ErrorKind::MethodTypeDiffers);
                        }
                    }
                }
            }
            if theirs.iter().any(|t| same(t.0, name) && t.1 == kind) {
                continue;
            }
            // Named for a member of another sort, or for none.
            let why = match (theirs.iter().any(|t| same(t.0, name)), kind) {
                (true, Kind::Const) => ErrorKind::ConstNotMember,
                (true, Kind::Fn) => ErrorKind::MethodNotMember,
                (true, _) => ErrorKind::TypeNotMember,
                (false, Kind::Const) => ErrorKind::NoTraitConst,
                (false, Kind::Fn) => ErrorKind::NoTraitMethod,
                (false, _) => ErrorKind::NoTraitType,
            };
            self.report(m, why);
        }
        // What `reuse` defines, whether or not it is right: `reuse a::b as c`, `reuse a::b`, `reuse a::*`.
        for &d in ast.children(imp).iter().filter(|&&d| ast.kind(d) == Kind::Delegation) {
            let toks: Vec<&str> = ast.tokens_of(d).iter().map(|t| t.0).take_while(|&t| t != "{" && t != ";").collect();
            if toks.contains(&"*") {
                for t in theirs.iter().filter(|t| t.1 == Kind::Fn) {
                    mine_names.push((t.0, Kind::Fn));
                }
            } else if let Some(&last) = toks.iter().rev().find(|&&t| t.chars().next().is_some_and(|c| c.is_alphabetic() || c == '_') && t != "reuse" && t != "as") {
                mine_names.push((last, Kind::Fn));
            }
        }
        // A trait that names a method twice wants both: an impl's repeats are errors of their own, not the second.
        let doubled = theirs.iter().any(|t| t.2 && t.1 == Kind::Fn && theirs.iter().filter(|u| u.1 == t.1 && same(u.0, t.0)).count() > 1 && mine.iter().any(|m| same(t.0, m.0)));
        let missing_one = repeated || !one_of.is_empty() && !one_of.iter().any(|n| mine.iter().any(|m| m.0 == n.as_str()));
        if missing_one || doubled || theirs.iter().any(|t| t.2 && !mine_names.iter().chain(mine.iter()).any(|m| same(t.0, m.0) && m.1 == t.1)) {
            let at = ast.children(imp).iter().copied().find(|&c| !matches!(ast.kind(c), Kind::Attribute | Kind::DocComment)).unwrap_or(imp);
            self.report(at, ErrorKind::MissingMembers);
            if let Some(d) = self.out.last_mut() {
                d.subject = Some(trait_.0);
            }
        }
    }
}

/// Whether a value of `t` holds one of `of` with no pointer between: the
/// ADTs on the way there.
/// Whether `t` is a type without a size: `str`, a slice, a `dyn`, or a struct or tuple ending in one.
fn unsized_tail(tcx: &TyCtxt, t: Ty, depth: u32) -> bool {
    if depth > 8 {
        return false;
    }
    match tcx.kind(t) {
        TyKind::Str | TyKind::Slice(_) | TyKind::Dyn(_) => true,
        TyKind::Tuple(l) => tcx.tys(l).last().is_some_and(|&x| unsized_tail(tcx, x, depth + 1)),
        TyKind::Adt(d, l) => {
            let Some(adt) = tcx.adts.get(&d).filter(|a| a.kind == crate::ty::AdtKind::Struct) else { return false };
            let Some(f) = adt.variants.first().and_then(|v| v.fields.last()) else { return false };
            let ft = crate::ty::collect::subst(tcx, f.ty, &tcx.all_params(d), &tcx.tys(l));
            unsized_tail(tcx, ft, depth + 1)
        }
        _ => false,
    }
}

fn holds(tcx: &TyCtxt, t: Ty, args: &[Ty], params: &[crate::ty::ParamId], of: DefId, path: &mut Vec<DefId>, seen: &mut FastSet<(DefId, Vec<Ty>)>) -> bool {
    match tcx.kind(t) {
        TyKind::Tuple(l) => tcx.tys(l).iter().any(|&e| holds(tcx, e, args, params, of, path, seen)),
        TyKind::Array(e, _) => holds(tcx, e, args, params, of, path, seen),
        TyKind::Param(p) => args.get(tcx.params[p.0 as usize].index as usize).is_some_and(|&a| !matches!(tcx.kind(a), TyKind::Param(_)) && holds(tcx, a, &[], &[], of, path, seen)),
        TyKind::Adt(d, l) => {
            if d == of {
                return true;
            }
            let inner: Vec<Ty> = tcx
                .tys(l)
                .iter()
                .map(|&a| match tcx.kind(a) {
                    TyKind::Param(p) => args.get(tcx.params[p.0 as usize].index as usize).copied().unwrap_or(a),
                    // (`UnsafeCell<MaybeUninit<T>>`: the `T` is the enclosing type's.)
                    _ if !args.is_empty() && params.len() == args.len() => crate::ty::collect::subst(tcx, a, params, args),
                    _ => a,
                })
                .collect();
            if seen.len() > 200 || !seen.insert((d, inner.clone())) {
                return false;
            }
            let Some(adt) = tcx.adts.get(&d) else { return false };
            path.push(d);
            let found = adt.variants.iter().flat_map(|v| &v.fields).any(|f| holds(tcx, f.ty, &inner, &tcx.all_params(d), of, path, seen));
            if !found {
                path.pop();
            }
            found
        }
        _ => false,
    }
}

impl Session {
    /// The errors of the items of the crates `only`.
    pub fn item_diagnostics(&self, crates: &[ParsedCrate<'_>], r: &Resolver<'_>, tcx: &TyCtxt<'_>, only: &[u32]) -> Vec<Diagnostic> {
        let mut out = Vec::new();
        for &k in only {
            for (f, file) in crates[k as usize].files.iter().enumerate() {
                let mut c = Check { session: self, r, crates, ast: &file.ast, k, f: f as u32, out: Vec::new(), twice: false, fn_twice: false, deleg: 0, around: Vec::new(), qself: 0 };
                c.walk(file.ast.root, Kind::Mod, &mut Vec::new(), &[]);
                out.append(&mut c.out);
            }
        }
        // A pattern type whose range bounds are of the other kind than its
        // base type: an integer bound on a `char`, a `char` on an integer.
        for &k in only {
            for file in &crates[k as usize].files {
                let ast = &file.ast;
                for i in 0..ast.nodes.len() as u32 {
                    let n = NodeId(i);
                    if ast.kind(n) != Kind::PatternType || ast.children(n).len() < 2 {
                        continue;
                    }
                    let (base, pat) = (ast.text(ast.children(n)[0]), ast.text(ast.children(n)[1]));
                    let pat: String = pat.chars().filter(|c| !c.is_whitespace()).collect();
                    let bounds: Vec<&str> = pat.split("..").map(|b| b.trim_start_matches('=')).filter(|b| !b.is_empty()).collect();
                    let is_int = matches!(base.trim(), "u8" | "u16" | "u32" | "u64" | "u128" | "usize" | "i8" | "i16" | "i32" | "i64" | "i128" | "isize");
                    let wrong = if is_int {
                        bounds.iter().filter(|b| b.starts_with('\'')).count()
                    } else if base.trim() == "char" {
                        bounds.iter().filter(|b| b.starts_with(|c: char| c.is_ascii_digit())).count()
                    } else {
                        0
                    };
                    for j in 0..wrong {
                        let mut d = self.diagnostic_at(ast, n, k, ErrorKind::MismatchedTypes);
                        d.col += j;
                        out.push(d);
                    }
                }
            }
        }
        // Two `#[macro_export]` macros of one name are at one place, the crate's root.
        for &k in only {
            let mut seen: FastSet<&str> = FastSet::default();
            for (f, file) in crates[k as usize].files.iter().enumerate() {
                let ast = &file.ast;
                let _ = f;
                for i in 0..ast.nodes.len() as u32 {
                    let n = NodeId(i);
                    if ast.kind(n) != Kind::MacroRules || !has_attribute(ast, n, "macro_export") {
                        continue;
                    }
                    let Some(at) = ast.child(n, Kind::Name) else { continue };
                    if !seen.insert(ast.token(at).ident_name()) {
                        out.push(self.diagnostic_at(ast, at, k, ErrorKind::DefinedTwice));
                    }
                }
                // Procedural macros share the macro namespace of the root.
                let mut procs: FastSet<String> = FastSet::default();
                for i in 0..ast.nodes.len() as u32 {
                    let n = NodeId(i);
                    if ast.kind(n) != Kind::Fn || !ast.is_original(n) {
                        continue;
                    }
                    let Some(nm) = ast.child(n, Kind::Name) else { continue };
                    for &a in ast.children(n) {
                        if ast.kind(a) != Kind::Attribute {
                            continue;
                        }
                        let t = ast.text(a).to_string();
                        let t = t.trim();
                        let name = if let Some(r) = t.strip_prefix("#[proc_macro_derive(") {
                            r.split(|ch: char| ch == ')' || ch == ',').next().unwrap_or("").trim().to_string()
                        } else if t == "#[proc_macro]" || t == "#[proc_macro_attribute]" {
                            ast.token(nm).ident_name().to_string()
                        } else {
                            continue;
                        };
                        if !name.is_empty() && !procs.insert(name) {
                            out.push(self.diagnostic_at(ast, a, k, ErrorKind::DefinedTwice));
                        }
                    }
                }
                if !procs.is_empty() {
                    for &c in ast.children(ast.root) {
                        if ast.kind(c) == Kind::MacroDef
                            && let Some(nm) = ast.child(c, Kind::Name)
                            && procs.contains(ast.token(nm).ident_name())
                        {
                            out.push(self.diagnostic_at(ast, nm, k, ErrorKind::DefinedTwice));
                        }
                    }
                }
            }
        }
        let is_default = |d: DefId| {
            let def = &r.defs[d.0 as usize];
            let ast = &crates[def.krate as usize].files[def.file as usize].ast;
            ast.children(def.node).iter().any(|&c| ast.kind(c) == Kind::Keyword && ast.token(c).0 == "default")
        };
        let partial: FastSet<DefId> = tcx.impls.iter().filter(|i| is_default(i.def)).filter_map(|i| i.trait_ref.as_ref().map(|t| t.def)).collect();
        let mut provided: FastSet<(DefId, String)> = FastSet::default();
        for i in tcx.impls.iter() {
            // (A blanket impl's items are inherited by what specialises it.)
            let whole = is_default(i.def) || matches!(tcx.kind(i.self_ty), TyKind::Param(_)) && only.contains(&r.defs[i.def.0 as usize].krate) && {
                let d = &r.defs[i.def.0 as usize];
                let a = &crates[d.krate as usize].files[0].ast;
                a.children(a.root).iter().any(|&c| a.kind(c) == Kind::InnerAttribute && a.text(c).contains("specialization"))
            };
            let Some(t) = &i.trait_ref else { continue };
            let def = &r.defs[i.def.0 as usize];
            let ast = &crates[def.krate as usize].files[def.file as usize].ast;
            for &m in ast.children(def.node) {
                if matches!(ast.kind(m), Kind::Fn | Kind::Const | Kind::TypeAlias)
                    && (whole || ast.children(m).iter().any(|&c| ast.kind(c) == Kind::Keyword && ast.token(c).0 == "default"))
                    && let Some(n) = name_of(ast, m)
                {
                    provided.insert((t.def, ast.token(n).ident_name().to_string()));
                }
            }
        }
        let check = |k: u32, f: u32| Check { session: self, r, crates, ast: &crates[k as usize].files[f as usize].ast, k, f, out: Vec::new(), twice: false, fn_twice: false, deleg: 0, around: Vec::new(), qself: 0 };
        for i in &tcx.impls {
            let def = &r.defs[i.def.0 as usize];
            if let Some(t) = &i.trait_ref
                && !i.negative
                && !tcx.has_error(i.self_ty)
                && only.contains(&def.krate)
            {
                let mut c = check(def.krate, def.file);
                if matches!(c.ast.kind(def.node), Kind::Impl | Kind::Delegation) {
                    c.implementation(def.node, t.def, is_default(i.def) && partial.contains(&t.def), &provided, unsized_tail(tcx, i.self_ty, 0));
                    out.append(&mut c.out);
                }
            }
        }
        // Types that hold themselves: one error for each cycle.
        let mut adts: Vec<DefId> = tcx.adts.keys().copied().filter(|d| only.contains(&r.defs[d.0 as usize].krate)).collect();
        adts.sort_by_key(|d| d.0);
        let mut reported: FastMap<DefId, ()> = FastMap::default();
        for d in adts {
            let adt = &tcx.adts[&d];
            if reported.contains_key(&d) {
                continue;
            }
            let mut path = Vec::new();
            let mut seen = FastSet::default();
            if adt.variants.iter().flat_map(|v| &v.fields).any(|f| holds(tcx, f.ty, &[], &[], d, &mut path, &mut seen)) {
                // (Through one already reported is the same fault.)
                // (Only the crate's own types: others are every crate's.)
                path.retain(|x| r.defs[x.0 as usize].krate == r.defs[d.0 as usize].krate);
                if path.iter().any(|x| reported.contains_key(x)) {
                    continue;
                }
                reported.extend(path.iter().map(|&x| (x, ())));
                reported.insert(d, ());
                let def = &r.defs[d.0 as usize];
                let mut c = check(def.krate, def.file);
                let at = name_of(c.ast, def.node).unwrap_or(def.node);
                c.report(at, ErrorKind::InfiniteSize);
                out.append(&mut c.out);
            }
        }
        out.sort_by(|a, b| (a.krate, &a.file, a.line, a.col, a.code).cmp(&(b.krate, &b.file, b.line, b.col, b.code)));
        // (Not the `_`s of a macro's type used twice: each is an error.)
        out.dedup_by(|a, b| a == b && a.code != Code::E0121);
        out
    }
}

/// For each lifetime parameter of a function, whether it is early-bound: named in a bound or
/// `where` clause (`'b: 'a`, `T: Tr<'a>`, `K: 'a`).
fn lifetime_bindings(ast: &Ast, f: NodeId) -> Vec<bool> {
    let Some(g) = ast.child(f, Kind::Generics) else { return Vec::new() };
    let params = ast.children(g);
    let wh: Vec<&str> = ast.child(f, Kind::WhereClause).map_or(Vec::new(), |w| ast.tokens_of(w).iter().map(|t| t.0).collect());
    params
        .iter()
        .filter(|&&p| ast.kind(p) == Kind::LifetimeParam)
        .map(|&p| {
            let name = ast.tokens_of(p).first().map_or("", |t| t.0);
            let own_bounds = ast.tokens_of(p).len() > 1;
            // (Late-bound: named in the arguments, other than in a projection's own arguments (`Self::Input<'a>`).)
            let constrained = ast.child(f, Kind::Params).is_some_and(|ps| {
                let toks: Vec<&str> = ast.tokens_of(ps).iter().map(|t| t.0).collect();
                toks.iter().enumerate().any(|(i, &t)| {
                    if t != name {
                        return false;
                    }
                    // Back to the `<` that opens the arguments it is in.
                    let mut depth = 0i32;
                    let mut j = i;
                    while j > 0 {
                        j -= 1;
                        match toks[j] {
                            ">" => depth += 1,
                            "<" if depth == 0 => return !(j >= 2 && toks[j - 2] == "::" && toks[j - 1].chars().next().is_some_and(|c| c.is_alphabetic() || c == '_')),
                            "<" => depth -= 1,
                            "(" | ")" | ":" if depth == 0 && toks[j] != ":" => return true,
                            _ => {}
                        }
                    }
                    true
                })
            });
            // (Not named in the arguments, but in what is returned (an `async fn` returns a future that holds all): early-bound.)
            let returned = ast.child(f, Kind::RetType).is_some_and(|r| ast.tokens_of(r).iter().any(|t| t.0 == name)) || ast.tokens_of(f).iter().take_while(|t| t.0 != "fn").any(|t| t.0 == "async");
            own_bounds || wh.contains(&name) || !constrained && returned || params.iter().any(|&q| q != p && ast.tokens_of(q).iter().any(|t| t.0 == name))
        })
        .collect()
}

/// A lifetime's name without its quote: `'r#a` is `'a`.
fn lifetime_key(t: &str) -> &str {
    t.strip_prefix("'r#").or_else(|| t.strip_prefix('\'')).unwrap_or(t)
}
