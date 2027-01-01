//! Uses of what is private where they are: fields read (E0616) or named in
//! struct expressions and patterns (E0451), and associated items (E0624).

use super::TypeckResults;
use crate::ast::{Kind, NodeId};
use crate::borrowck::Diagnostic;
use crate::error::ErrorKind;
use crate::hash::FastSet;
use crate::resolve::{DefId, DefKind, ModId, Ns, Resolver, Vis};
use crate::session::{ParsedCrate, Session};
use crate::ty::{AdtKind, Ty, TyCtxt, TyKind};

struct Walk<'a, 's> {
    session: &'a Session,
    tcx: &'a TyCtxt<'s>,
    r: &'a Resolver<'s>,
    crates: &'a [ParsedCrate<'s>],
    res: &'a TypeckResults,
    inherent: &'a FastSet<DefId>,
    k: u32,
    f: u32,
    out: Vec<Diagnostic>,
}

impl Walk<'_, '_> {
    /// The ADT `t` is, through references and boxes.
    fn adt(&self, mut t: Ty) -> Option<DefId> {
        loop {
            match self.tcx.kind(t) {
                TyKind::Ref(_, to) => t = to,
                TyKind::Adt(d, l) if self.tcx.lang.get("owned_box") == Some(&d) => t = *self.tcx.tys(l).first()?,
                TyKind::Adt(d, _) => return Some(d),
                _ => return None,
            }
        }
    }

    /// Whether field `name` of the struct or union `d` is private to `from`.
    fn hidden_field(&self, d: DefId, name: &str, from: ModId) -> bool {
        let Some(adt) = self.tcx.adts.get(&d) else { return false };
        if adt.kind == AdtKind::Enum {
            return false;
        }
        let Some(i) = adt.variants.first().and_then(|v| v.fields.iter().position(|f| f.name == name)) else { return false };
        let def = &self.r.defs[d.0 as usize];
        let ast = &self.crates[def.krate as usize].files[def.file as usize].ast;
        let Some(fields) = ast.child(def.node, Kind::NamedFields).or_else(|| ast.child(def.node, Kind::TupleFields)) else { return false };
        let Some(&field) = ast.children(fields).iter().filter(|&&c| matches!(ast.kind(c), Kind::FieldDef | Kind::TupleField)).nth(i) else { return false };
        let Some(at) = def.parent else { return false };
        let normal = self.r.modules[at.0 as usize].normal;
        let vis = match ast.child(field, Kind::Visibility) {
            None => Vis::Restricted(normal),
            Some(v) => match ast.child(v, Kind::Path).map(|p| ast.text(p)) {
                None => Vis::Public,
                Some(p) if p == "crate" => Vis::Restricted(self.r.roots[def.krate as usize]),
                Some(p) if p == "self" => Vis::Restricted(normal),
                Some(p) if p == "super" => match self.r.modules[normal.0 as usize].parent {
                    Some(m) => Vis::Restricted(self.r.modules[m.0 as usize].normal),
                    None => Vis::Public,
                },
                // `pub(in path)`: the module the path names, if it does.
                Some(p) => {
                    let mut segs = p.split("::").map(str::trim).filter(|s| !s.is_empty() && *s != "in");
                    let mut at = match segs.next() {
                        Some("crate") => Some(self.r.roots[def.krate as usize]),
                        Some("self") => Some(normal),
                        Some("super") => self.r.modules[normal.0 as usize].parent.map(|m| self.r.modules[m.0 as usize].normal),
                        Some(first) => self.r.lookup(self.r.roots[def.krate as usize], first, Ns::Type, normal).and_then(|x| self.r.module_of_res(&x)),
                        None => None,
                    };
                    for s in segs {
                        at = match (at, s) {
                            (Some(m), "super") => self.r.modules[m.0 as usize].parent.map(|m| self.r.modules[m.0 as usize].normal),
                            (Some(m), s) => self.r.lookup(m, s, Ns::Type, m).and_then(|x| self.r.module_of_res(&x)),
                            (None, _) => None,
                        };
                    }
                    match at {
                        Some(m) => Vis::Restricted(m),
                        None => Vis::Public,
                    }
                }
            },
        };
        !self.r.visible(vis, from)
    }

    /// Whether the path `n` names a tuple struct some field of which is
    /// private to `from`: its constructor is as private as its most
    /// private field.
    fn private_ctor(&self, n: NodeId, from: ModId) -> bool {
        let ast = &self.crates[self.k as usize].files[self.f as usize].ast;
        let path = ast.children(n).first().copied().unwrap_or(n);
        let Some(&crate::resolve::Res::Def(d)) = self.r.res_of(self.k as usize, self.f as usize, path).or_else(|| self.r.res_of(self.k as usize, self.f as usize, n)) else { return false };
        if self.r.defs[d.0 as usize].kind != DefKind::Struct {
            return false;
        }
        let Some(adt) = self.tcx.adts.get(&d) else { return false };
        let Some(v) = adt.variants.first() else { return false };
        if v.fields.is_empty() || !v.fields.iter().all(|x| x.name.parse::<usize>().is_ok()) {
            return false;
        }
        if v.fields.iter().any(|x| self.hidden_field(d, &x.name, from)) {
            return true;
        }
        // A name the module it is written through has by an import: the
        // import took no constructor its own scope cannot use.
        let text = ast.text(path);
        let names: Vec<&str> = text.split("::").map(str::trim).filter(|s| !s.is_empty()).collect();
        let normal = |m: ModId| self.r.modules[m.0 as usize].normal;
        let Some(&first) = names.first() else { return false };
        if names.len() < 2 {
            return false;
        }
        let mut at = match first {
            "crate" => Some(self.r.roots[self.k as usize]),
            "self" => Some(normal(from)),
            "super" => self.r.modules[normal(from).0 as usize].parent.map(normal),
            _ => self.r.lookup(from, first, Ns::Type, from).and_then(|x| self.r.module_of_res(&x)),
        };
        for &s in &names[1..names.len() - 1] {
            at = match (at, s) {
                (Some(m), "super") => self.r.modules[m.0 as usize].parent.map(normal),
                (Some(m), s) => self.r.lookup(m, s, Ns::Type, from).and_then(|x| self.r.module_of_res(&x)),
                (None, _) => None,
            };
        }
        let own = self.r.defs[d.0 as usize].parent.map(normal);
        at.is_some_and(|via| Some(normal(via)) != own && v.fields.iter().any(|x| self.hidden_field(d, &x.name, via)))
    }

    fn hidden_item(&self, d: DefId, from: ModId) -> bool {
        self.inherent.contains(&d) && !self.r.visible(self.r.defs[d.0 as usize].vis, from)
    }

    fn walk(&mut self, n: NodeId, module: ModId, callee: bool) {
        let (k, f) = (self.k as usize, self.f as usize);
        let ast = &self.crates[k].files[f].ast;
        if matches!(ast.kind(n), Kind::MacroRules | Kind::MacroDef | Kind::TokenTree | Kind::Attribute) {
            return;
        }
        let module = self.r.module_of.get(&(self.k, self.f, n)).copied().unwrap_or(module);
        let kids = ast.children(n);
        let tables = &self.res.tables[k][f];
        let types = &self.res.types[k][f];
        let mut found = Vec::new();
        match ast.kind(n) {
            // `offset_of!(S, a.b)`: each field on the way (of what was passed
            // to the macro of `core`).
            Kind::Builtin if kids.len() > 2 && ast.token(kids[0]).0 == "offset_of" => {
                let mut path = crate::ty::lower::field_path(&ast.text(kids[2]));
                let mut cur = types[kids[1].0 as usize];
                while let Some(t) = cur
                    && !path.is_empty()
                {
                    let Some((_, _, ft, used)) = self.tcx.field_step(t, &path) else { break };
                    if let TyKind::Adt(d, _) = self.tcx.kind(t)
                        && self.hidden_field(d, &path[0], module)
                    {
                        found.push((n, ErrorKind::PrivateField));
                    }
                    path.drain(..used);
                    cur = Some(ft);
                }
            }
            // `reuse Tr::f { block }` of a function that returns `Self`: the result is
            // put in the impl's type, by its (tuple) constructor.
            Kind::Delegation if ast.child(n, Kind::Block).is_some() => {
                let block = ast.child(n, Kind::Block).unwrap();
                let target = ast.child(n, Kind::Path).and_then(|p| self.r.res_of(k, f, p));
                if let Some(&crate::resolve::Res::Def(d)) = target
                    && self.r.defs[d.0 as usize].kind == DefKind::AssocFn
                    && let Some(tr) = self.tcx.generics[d.0 as usize].parent
                    && self.r.defs[tr.0 as usize].kind == DefKind::Trait
                    && let Some(sig) = self.tcx.fn_sig[d.0 as usize]
                    && let TyKind::Param(p) = self.tcx.kind(self.tcx.sig_of(sig).output)
                    && self.tcx.all_params(tr).first() == Some(&p)
                    && let Some(me) = types[n.0 as usize].and_then(|t| self.adt(t))
                    && self.r.defs[me.0 as usize].kind == DefKind::Struct
                    && self.tcx.adts.get(&me).and_then(|a| a.variants.first()).is_some_and(|v| v.fields.iter().any(|x| self.hidden_field(me, x.name, module)))
                {
                    found.push((block, ErrorKind::PrivateFieldNamed));
                }
            }
            // `field_of!(S, a.b)`: each field on the way.
            Kind::BuiltinType => {
                let used = self.tcx.field_of_uses.lock().unwrap().get(&(self.k, self.f, n)).cloned();
                if let Some((mut cur, mut path)) = used {
                    while !path.is_empty() {
                        let Some((_, _, ft, used)) = self.tcx.field_step(cur, &path) else { break };
                        if let TyKind::Adt(d, _) = self.tcx.kind(cur)
                            && self.hidden_field(d, &path[0], module)
                        {
                            found.push((n, ErrorKind::PrivateField));
                            break;
                        }
                        path.drain(..used);
                        cur = ft;
                    }
                }
            }
            // (What a macro wrote is seen from where the macro is.)
            _ if self.r.def_site_module(ast.token(n).0).is_some() => {}
            Kind::Field if !callee => {
                if let [base, name] = kids {
                    let t = tables.adjusted.get(base).copied().or(types[base.0 as usize]);
                    if let Some(d) = t.and_then(|t| self.adt(t))
                        && self.hidden_field(d, ast.token(*name).ident_name(), module)
                    {
                        found.push((n, ErrorKind::PrivateField));
                    }
                }
            }
            // `m::T::P`: a type of an inherent impl of `T`, private to where the impl is.
            Kind::PathType => {
                if let Some(&path) = kids.first()
                    && let Some(crate::resolve::Res::Partial(base, 1)) = self.r.res_of(k, f, path)
                    && let crate::resolve::Res::Def(adt) = &**base
                    && matches!(self.r.defs[adt.0 as usize].kind, DefKind::Struct | DefKind::Enum | DefKind::Union)
                    && let Some(last) = ast.children(path).iter().copied().rfind(|&s| ast.kind(s) == Kind::Segment)
                {
                    let name = ast.token(last).0;
                    for imp in &self.tcx.impls {
                        if imp.trait_ref.is_some() || !matches!(self.tcx.kind(imp.self_ty), TyKind::Adt(e, _) if e == *adt) {
                            continue;
                        }
                        let idef = &self.r.defs[imp.def.0 as usize];
                        let Some(m) = idef.module.or_else(|| self.r.module_of.get(&(idef.krate, idef.file, idef.node)).copied()) else { continue };
                        if let Some(crate::resolve::Res::Def(a)) = self.r.lookup(m, name, Ns::Type, m)
                            && self.r.defs[a.0 as usize].kind == DefKind::AssocType
                        {
                            if !self.r.visible(self.r.defs[a.0 as usize].vis, module) {
                                found.push((n, ErrorKind::PrivateItem));
                            }
                            break;
                        }
                    }
                }
            }
            Kind::MethodCall => {
                if let Some(&(d, _)) = tables.methods.get(&n)
                    && self.hidden_item(d, module)
                {
                    found.push((n, ErrorKind::PrivateItem));
                }
            }
            Kind::PathExpr | Kind::TupleStructPat if self.private_ctor(n, module) => {
                // (Written as a path through modules it is the constructor that is private; as a name in scope there is no such function.)
                let pattern = ast.kind(n) == Kind::TupleStructPat;
                let text = if pattern { ast.text(kids[0]) } else { ast.text(n) };
                let mut segs = text.rsplit("::").skip(1);
                // (Through its own module; by a re-export it is a name with no such function.)
                let own = segs.next().is_some_and(|m| {
                    let Some(&crate::resolve::Res::Def(d)) = self.r.res_of(self.k as usize, self.f as usize, ast.children(n).first().copied().unwrap_or(n)) else { return false };
                    let def = &self.r.defs[d.0 as usize];
                    def.parent.and_then(|p| self.r.modules[p.0 as usize].def).is_some_and(|md| {
                        let md = &self.r.defs[md.0 as usize];
                        // (A crate root has its crate's name, or the one `extern crate` gave.)
                        md.name == m.trim() || md.parent.is_none() && self.r.extern_prelude(self.k, m.trim()) == def.parent
                    })
                });
                let kind = match (own, pattern) {
                    (true, _) => ErrorKind::PrivateName,
                    (false, false) => ErrorKind::StructAsValue,
                    (false, true) => ErrorKind::NotAPatternCtor,
                };
                found.push((n, kind));
            }
            Kind::PathExpr => {
                let named = tables.consts.get(&n).map(|x| x.0).or_else(|| match types[n.0 as usize].map(|t| self.tcx.kind(t)) {
                    Some(TyKind::FnDef(d, _)) if self.r.defs[d.0 as usize].kind == DefKind::AssocFn => Some(d),
                    _ => None,
                });
                if named.is_some_and(|d| self.hidden_item(d, module)) {
                    found.push((n, ErrorKind::PrivateItem));
                }
            }
            // `Self(a)` of a tuple struct with private fields: its
            // constructor is not to be had here.
            Kind::TupleStructPat if kids.first().is_some_and(|&p| ast.text(p) == "Self") => {
                if let Some(d) = types[n.0 as usize].and_then(|t| self.adt(t))
                    && let Some(v) = self.tcx.adts.get(&d).and_then(|a| a.variants.first())
                    && v.fields.iter().any(|x| x.name.parse::<usize>().is_ok() && self.hidden_field(d, x.name, module))
                {
                    found.push((n, ErrorKind::PrivateName));
                }
            }
            Kind::StructExpr | Kind::StructPat => {
                // (A box is no struct a pattern of one reaches through.)
                let of = types[n.0 as usize].map(|mut t| {
                    while let TyKind::Ref(_, to) = self.tcx.kind(t) {
                        t = to;
                    }
                    t
                });
                if let Some(d) = of.and_then(|t| if let TyKind::Adt(d, _) = self.tcx.kind(t) { Some(d) } else { None }) {
                    // (One error says every private field the expression names or takes.)
                    let mut hidden: Vec<NodeId> = Vec::new();
                    // `S { a, ..base }` takes the fields it leaves out from `base`.
                    if ast.kind(n) == Kind::StructExpr
                        && let Some(&base) = kids.iter().find(|&&c| ast.kind(c) == Kind::StructBase)
                        && let Some(adt) = self.tcx.adts.get(&d)
                        && adt.kind == AdtKind::Struct
                        && let Some(v) = adt.variants.first()
                    {
                        let named: Vec<&str> = kids[1..]
                            .iter()
                            .filter(|&&c| ast.kind(c) == Kind::FieldInit)
                            .filter_map(|&c| ast.children(c).iter().copied().find(|&x| ast.kind(x) == Kind::Name))
                            .map(|x| ast.token(x).ident_name())
                            .collect();
                        if v.fields.iter().any(|x| !named.contains(&x.name) && self.hidden_field(d, x.name, module)) {
                            hidden.push(base);
                        }
                    }
                    for &c in &kids[1..] {
                        let name = match ast.kind(c) {
                            Kind::FieldInit => ast.children(c).iter().copied().find(|&x| ast.kind(x) == Kind::Name),
                            Kind::FieldPat => ast.child(c, Kind::Name).or_else(|| ast.children(c).last().and_then(|&p| ast.child(p, Kind::Name))),
                            _ => None,
                        };
                        // (`0: _`: a position, written as a number.)
                        let numbered = (ast.kind(c) == Kind::FieldPat && ast.children(c).len() == 2).then(|| ast.token(ast.children(c)[0]).ident_name()).filter(|t| t.chars().all(|ch| ch.is_ascii_digit()));
                        let text = name.map(|n| ast.token(n).ident_name()).or(numbered);
                        if let Some(text) = text
                            && self.hidden_field(d, text, module)
                        {
                            hidden.push(c);
                        }
                    }
                    if let Some(&first) = hidden.iter().min_by_key(|n| n.0) {
                        found.push((first, ErrorKind::PrivateFieldNamed));
                    }
                }
            }
            _ => {}
        }
        for (at, kind) in found {
            self.out.push(self.session.diagnostic_at(ast, at, self.k, kind));
        }
        for (i, &c) in kids.iter().enumerate() {
            self.walk(c, module, ast.kind(n) == Kind::Call && i == 0 && ast.kind(c) == Kind::Field);
        }
    }
}

impl Session {
    /// The private things the crates `only` use.
    pub fn privacy_diagnostics(&self, crates: &[ParsedCrate<'_>], r: &Resolver<'_>, tcx: &TyCtxt<'_>, res: &TypeckResults, only: &[u32]) -> Vec<Diagnostic> {
        let impls: FastSet<DefId> = tcx.impls.iter().filter(|i| i.trait_ref.is_none()).map(|i| i.def).collect();
        let inherent: FastSet<DefId> = (0..r.defs.len() as u32)
            .map(DefId)
            .filter(|d| matches!(r.defs[d.0 as usize].kind, DefKind::AssocFn | DefKind::AssocConst) && tcx.generics[d.0 as usize].parent.is_some_and(|p| impls.contains(&p)))
            .collect();
        let mut out = Vec::new();
        for &k in only {
            for (f, file) in crates[k as usize].files.iter().enumerate() {
                let mut w = Walk { session: self, tcx, r, crates, res, inherent: &inherent, k, f: f as u32, out: Vec::new() };
                w.walk(file.ast.root, r.file_modules[k as usize][f], false);
                out.append(&mut w.out);
            }
        }
        // A name that is no constructor, or a path to one that is private, is
        // found before what is private is checked: that is not said.
        let early: FastSet<u32> = out.iter().filter(|d| matches!(d.kind, ErrorKind::StructAsValue | ErrorKind::PrivateName)).map(|d| d.krate).collect();
        out.retain(|d| !early.contains(&d.krate) || !matches!(d.kind, ErrorKind::PrivateField | ErrorKind::PrivateFieldNamed | ErrorKind::PrivateItem));
        out.sort_by(|a, b| (a.krate, &a.file, a.line, a.col).cmp(&(b.krate, &b.file, b.line, b.col)));
        out.dedup();
        out
    }
}
