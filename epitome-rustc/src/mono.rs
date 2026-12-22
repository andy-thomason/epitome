//! Monomorphisation: from the root functions, every function (at the
//! generic arguments it is used with), closure body, vtable, static and
//! constant the program needs.
//!
//! An item's body is walked with its arguments substituted for its
//! generic parameters, and the types it then mentions normalised. The
//! calls in it come from type checking's tables:
//!
//! - a path to a function (called, or made a function pointer) is a
//!   `FnDef` with its arguments;
//! - method calls, overloaded operators, `*` and `[]`, and calls through
//!   the `Fn` traits are in `methods`; `for` and `?` in `implicit`;
//! - autoderef through `Deref` is in `adjustments`, and so is unsizing to
//!   `dyn Trait`, which needs the concrete type's vtable: every method of
//!   the trait (and its supertraits) for that type.
//!
//! A call of a trait method is resolved to the impl's method (or the
//! trait's default) by selecting the impl for the concrete `Self`. Calls
//! the compiler implements (a closure through `Fn::call`, a function
//! pointer, a `dyn` method) need nothing more here. Each item is a job on
//! the pool, and finding a new item adds a job, so the walk runs in
//! parallel.

use crate::ast::{Kind, NodeId};
use crate::hash::{FastMap, FastSet};
use crate::pool;
use crate::resolve::{DefId, DefKind, Ns, Res, Resolver};
use crate::session::{ParsedCrate, Session};
use crate::ty::collect::subst;
use crate::ty::{ClosureId, List, Mutbl, Ty, TyCtxt, TyKind};
use crate::typeck::{Adjust, Index, Solver, TypeckResults};
use std::sync::Mutex;

/// Something the program needs code or data for.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, PartialOrd, Ord)]
pub enum Item {
    /// A function with a body, at its arguments (its parents' parameters
    /// first, as `TyCtxt::all_params` orders them).
    Fn(DefId, List),
    /// A closure's body, in its function at the function's arguments.
    Closure(ClosureId, DefId, List),
    /// A compiler intrinsic, at its arguments.
    Intrinsic(DefId, List),
    /// A function from an `extern` block (or with no body), by name.
    Foreign(DefId),
    /// A `static`.
    Static(DefId),
    /// A constant expression written in a type (an array length), by
    /// crate, file and node: only for evaluating it (`eval.rs`).
    ConstExpr(u32, u32, NodeId),
    /// A `const` (or associated constant) at its arguments, computed where
    /// it is used.
    Const(DefId, List),
    /// The vtable of a concrete type for a `dyn` trait, at the trait's
    /// arguments (after `Self`).
    VTable(Ty, DefId, List),
    /// The drop glue of a type (`drop_in_place::<T>`): its `Drop::drop`,
    /// then the drop glue of each part it holds.
    DropGlue(Ty),
}

/// What monomorphisation found.
pub struct MonoItems {
    /// Every item, sorted.
    pub items: Vec<Item>,
    /// Calls and uses found, over all bodies.
    pub uses: usize,
    /// What could not be resolved, with counts, most common first.
    pub unresolved: Vec<(String, usize)>,
    /// The vtables `type_id_vtable` may hand out: each type a `TypeId` is
    /// taken of that implements a trait one is taken of as `dyn Trait`.
    pub type_id_vtables: Vec<Item>,
}

impl Session {
    /// The items the `roots` need, transitively, with every body already
    /// type checked.
    pub fn collect_mono_items<'s>(
        &'s self,
        crates: &[ParsedCrate<'s>],
        r: &Resolver<'s>,
        tcx: &TyCtxt<'s>,
        index: &Index<'s>,
        typeck: &TypeckResults,
        roots: Vec<Item>,
    ) -> MonoItems {
        let mut c = Collect::new(tcx, &roots);
        c.round(self, crates, r, tcx, index, typeck, roots, false);
        loop {
            let more = c.type_id_vtable_items(r, tcx, crates, index, typeck);
            if more.is_empty() {
                break;
            }
            c.round(self, crates, r, tcx, index, typeck, more, false);
        }
        c.finish()
    }

    /// The items the `roots` need, type checking only the bodies they
    /// reach: an item whose body (or the body that says what an `impl
    /// Trait` it uses is) has not been checked waits, and the bodies the
    /// waiting items need are checked together, in parallel, before the
    /// next round. `typeck` starts empty (`TypeckResults::empty`) or with
    /// what is already checked.
    pub fn collect_mono_items_lazily<'s>(
        &'s self,
        crates: &[ParsedCrate<'s>],
        r: &Resolver<'s>,
        tcx: &TyCtxt<'s>,
        index: &Index<'s>,
        typeck: &mut TypeckResults,
        roots: Vec<Item>,
    ) -> MonoItems {
        let mut c = Collect::new(tcx, &roots);
        let mut pending = roots;
        while !pending.is_empty() {
            let (waiting, needs) = c.round(self, crates, r, tcx, index, typeck, pending, true);
            let needs: Vec<DefId> = needs.into_iter().filter(|d| !typeck.checked.contains(d)).collect();
            if needs.is_empty() {
                // Nothing more to check: what still waits is walked as it is.
                c.round(self, crates, r, tcx, index, typeck, waiting, false);
                // (The vtables `type_id_vtable` may give, and what they need.)
                let more = c.type_id_vtable_items(r, tcx, crates, index, typeck);
                if more.is_empty() {
                    break;
                }
                pending = more;
                continue;
            }
            self.typeck_owners(crates, r, tcx, index, &needs, typeck);
            pending = waiting;
        }
        c.finish()
    }
}

/// What monomorphisation has found so far.
struct Collect {
    seen: FastSet<Item>,
    unresolved: FastMap<String, usize>,
    uses: usize,
    drops: crate::drops::DropInfo,
    type_id_vtables: Vec<Item>,
}

impl Collect {
    fn new(tcx: &TyCtxt, roots: &[Item]) -> Collect {
        Collect { seen: roots.iter().copied().collect(), unresolved: FastMap::default(), uses: 0, drops: crate::drops::DropInfo::new(tcx), type_id_vtables: Vec::new() }
    }

    /// Walks `items` and everything they lead to. With `lazy`, an item
    /// whose body is not checked yet waits: the items that wait, and the
    /// bodies they need checked.
    #[allow(clippy::too_many_arguments)]
    fn round<'s>(
        &mut self,
        session: &'s Session,
        crates: &[ParsedCrate<'s>],
        r: &Resolver<'s>,
        tcx: &TyCtxt<'s>,
        index: &Index<'s>,
        typeck: &TypeckResults,
        items: Vec<Item>,
        lazy: bool,
    ) -> (Vec<Item>, Vec<DefId>) {
        let seen: Mutex<&mut FastSet<Item>> = Mutex::new(&mut self.seen);
        let unresolved: Mutex<&mut FastMap<String, usize>> = Mutex::new(&mut self.unresolved);
        let uses = std::sync::atomic::AtomicUsize::new(0);
        let waiting: Mutex<(Vec<Item>, FastSet<DefId>)> = Mutex::new((Vec::new(), FastSet::default()));
        let drops = &self.drops;
        pool::run(session.threads(), items, |item, q| {
            let mut w = Walk {
                tcx,
                r,
                crates,
                typeck,
                solver: {
                    let mut s = Solver::new(tcx, r, crates, index);
                    s.set_hidden(&typeck.hidden);
                    s
                },
                found: Vec::new(),
                unresolved: FastMap::default(),
                drops,
                lazy,
                needs: Vec::new(),
            };
            w.item(item);
            if !w.needs.is_empty() {
                let mut wt = waiting.lock().unwrap();
                wt.0.push(item);
                wt.1.extend(w.needs);
                return;
            }
            uses.fetch_add(w.found.len(), std::sync::atomic::Ordering::Relaxed);
            {
                let mut seen = seen.lock().unwrap();
                for f in w.found {
                    if seen.insert(f) {
                        q.push(f);
                    }
                }
            }
            let mut u = unresolved.lock().unwrap();
            for (k, v) in w.unresolved {
                *u.entry(k).or_default() += v;
            }
        });
        self.uses += uses.into_inner();
        let (mut items, needs) = waiting.into_inner().unwrap();
        items.sort();
        let mut needs: Vec<DefId> = needs.into_iter().collect();
        needs.sort();
        (items, needs)
    }


    /// If `type_id_vtable` is used: the vtables for each pair of a type a
    /// `TypeId` is taken of and a `dyn Trait` one is taken of (those not
    /// found before).
    fn type_id_vtable_items<'s>(&mut self, r: &Resolver<'s>, tcx: &TyCtxt<'s>, crates: &[ParsedCrate<'s>], index: &Index<'s>, typeck: &TypeckResults) -> Vec<Item> {
        let name = |d: DefId| r.defs[d.0 as usize].name;
        let mut used = false;
        let mut tys: Vec<Ty> = Vec::new();
        for it in &self.seen {
            let Item::Intrinsic(f, l) = it else { continue };
            match name(*f) {
                "type_id_vtable" => used = true,
                "type_id" => {
                    if let Some(&t) = tcx.tys(*l).first()
                        && !has_param_or_infer(tcx, t)
                    {
                        tys.push(t);
                    }
                }
                _ => {}
            }
        }
        if !used {
            return Vec::new();
        }
        tys.sort();
        tys.dedup();
        let mut solver = Solver::new(tcx, r, crates, index);
        solver.set_hidden(&typeck.hidden);
        let mut out = Vec::new();
        for &d in &tys {
            let TyKind::Dyn(dd) = tcx.kind(d) else { continue };
            let Some(tr) = tcx.dyn_of(dd).traits.first().cloned() else { continue };
            for &t in &tys {
                if matches!(tcx.kind(t), TyKind::Dyn(_) | TyKind::Slice(_) | TyKind::Str) {
                    continue;
                }
                let item = Item::VTable(t, tr.def, tr.args);
                if self.type_id_vtables.contains(&item) {
                    continue;
                }
                if solver.select(t, tr.def, &tcx.tys(tr.args)).is_some() {
                    self.type_id_vtables.push(item);
                    if !self.seen.contains(&item) {
                        self.seen.insert(item);
                        out.push(item);
                    }
                }
            }
        }
        out
    }

    fn finish(self) -> MonoItems {
        let mut items: Vec<Item> = self.seen.into_iter().collect();
        items.sort();
        let mut unresolved: Vec<(String, usize)> = self.unresolved.into_iter().collect();
        unresolved.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
        let mut type_id_vtables = self.type_id_vtables;
        type_id_vtables.sort();
        MonoItems { items, uses: self.uses, unresolved, type_id_vtables }
    }
}

/// The roots of crate `k`: its `main` if it has one (and it is not
/// compiled as a library, `lib`), else every function that is not generic
/// and has a body (not an intrinsic's declaration).
pub fn roots(r: &Resolver, tcx: &TyCtxt, crates: &[ParsedCrate], k: u32, lib: bool) -> Vec<Item> {
    let defined = |d: DefId| {
        let def = &r.defs[d.0 as usize];
        matches!(def.kind, DefKind::Fn | DefKind::AssocFn)
            && tcx.all_params(d).is_empty()
            && crates[def.krate as usize].files[def.file as usize].ast.child(def.node, Kind::Block).is_some()
    };
    let fns: Vec<DefId> = (0..r.defs.len() as u32).map(DefId).filter(|&d| r.defs[d.0 as usize].krate == k && defined(d)).collect();
    let empty = tcx.list(Vec::new());
    let is_main = |d: DefId| r.defs[d.0 as usize].name == "main" && r.defs[d.0 as usize].kind == DefKind::Fn;
    // Functions exported by name (`#[no_mangle]`, as the allocator shim
    // is) are kept with `main`: other crates call them.
    let exported = |d: DefId| {
        let def = &r.defs[d.0 as usize];
        let ast = &crates[def.krate as usize].files[def.file as usize].ast;
        crate::session::has_attribute(ast, def.node, "no_mangle") || crate::session::attribute_value(ast, def.node, "export_name").is_some()
    };
    let checks = check_roots(r, tcx);
    match fns.iter().find(|&&d| !lib && is_main(d)) {
        Some(&m) => {
            let mut v = vec![Item::Fn(m, empty)];
            v.extend(checks);
            // With `std`, `main` is run by its `lang_start::<T>` (`T` what
            // `main` returns), which the entry point lowering adds calls.
            if let Some(&start) = tcx.lang.get("start")
                && let Some(sig) = tcx.fn_sig[m.0 as usize]
            {
                v.push(Item::Fn(start, tcx.list(vec![tcx.sig_of(sig).output])));
                // What the standard library's crates define for each other
                // by name (`#[rustc_std_internal_symbol]`: `std`'s own
                // allocator, `__rust_start_panic` and the rest), where
                // something declares it or the allocator shim calls it. One
                // nothing names is left out, as a linker would leave it:
                // `std`'s `__isPlatformVersionAtLeast`, for C code's
                // `@available`.
                v.extend(internal_roots(r, tcx, crates, k, &defined));
            }
            v.extend(fns.iter().filter(|&&d| d != m && exported(d)).map(|&d| Item::Fn(d, empty)));
            v
        }
        None => {
            // A library with `std` (a proc macro's host): its panic runtime
            // and the rest are named by `std`.
            let mut v: Vec<Item> = fns.into_iter().map(|d| Item::Fn(d, empty)).collect();
            if tcx.lang.contains_key("start") {
                v.extend(internal_roots(r, tcx, crates, k, &defined));
            }
            v
        }
    }
}

/// What the standard library's crates define for each other by name
/// (`#[rustc_std_internal_symbol]`: `std`'s own allocator, `__rust_start_panic`
/// and the rest), where something declares it or the allocator shim calls
/// it. One nothing names is left out, as a linker would leave it: `std`'s
/// `__isPlatformVersionAtLeast`, for C code's `@available`.
fn internal_roots(r: &Resolver, tcx: &TyCtxt, crates: &[ParsedCrate], k: u32, defined: &dyn Fn(DefId) -> bool) -> Vec<Item> {
    let empty = tcx.list(Vec::new());
    let mut out = Vec::new();
    let mut named: FastSet<String> = crate::lower::DEFAULT_ALLOCATOR.iter().map(|&(_, t)| t.to_string()).collect();
    for def in &r.defs {
        if matches!(def.kind, DefKind::ForeignFn | DefKind::ForeignStatic) {
            named.insert(def.name.to_string());
            let ast = &crates[def.krate as usize].files[def.file as usize].ast;
            if let Some(l) = crate::session::attribute_value(ast, def.node, "link_name") {
                named.insert(l);
            }
        }
    }
    out.extend(
        (0..r.defs.len() as u32)
            .map(DefId)
            .filter(|&d| {
                let def = &r.defs[d.0 as usize];
                def.krate != k
                    && def.kind == DefKind::Fn
                    && named.contains(def.name)
                    && defined(d)
                    && crate::session::has_attribute(&crates[def.krate as usize].files[def.file as usize].ast, def.node, "rustc_std_internal_symbol")
            })
            .map(|d| Item::Fn(d, empty)),
    );
    out
}

/// What lowering's own checks call: `core`'s `panic_bounds_check` (an
/// index out of bounds) and the `panic_const_*` of division.
pub fn check_roots(r: &Resolver, tcx: &TyCtxt) -> Vec<Item> {
    let empty = tcx.list(Vec::new());
    (0..r.defs.len() as u32)
        .map(DefId)
        .filter(|&d| {
            let def = &r.defs[d.0 as usize];
            def.kind == DefKind::Fn
                && (def.name == "panic_bounds_check" && tcx.lang.get("panic_bounds_check") == Some(&d)
                    || tcx.lang.get("eh_personality") == Some(&d)
                    || tcx.lang.get("panic_in_cleanup") == Some(&d)
                    || tcx.lang.get("panic_cannot_unwind") == Some(&d)
                    || PANIC_CONSTS.contains(&def.name) && r.def_path(d).starts_with("core::panicking::panic_const::"))
        })
        .map(|d| Item::Fn(d, empty))
        .collect()
}

struct Walk<'a, 's> {
    tcx: &'a TyCtxt<'s>,
    r: &'a Resolver<'s>,
    crates: &'a [ParsedCrate<'s>],
    typeck: &'a TypeckResults,
    solver: Solver<'a, 's>,
    found: Vec<Item>,
    unresolved: FastMap<String, usize>,
    drops: &'a crate::drops::DropInfo,
    /// Whether to wait for bodies not checked yet (`needs`) rather than
    /// walk without them.
    lazy: bool,
    /// The bodies this item needs checked before it can be walked.
    needs: Vec<DefId>,
}

impl<'a, 's> Walk<'a, 's> {
    /// Notes that the item needs the body of `d` checked, if it is not.
    fn need(&mut self, d: DefId) -> bool {
        if self.lazy && !self.typeck.checked.contains(&d) {
            self.needs.push(d);
            return true;
        }
        false
    }

    /// Notes the bodies that would say what each `impl Trait` in `t` is,
    /// where none has yet.
    fn need_hidden(&mut self, t: Ty) {
        if !self.lazy {
            return;
        }
        let tcx = self.tcx;
        let mut stack = vec![t];
        while let Some(t) = stack.pop() {
            match tcx.kind(t) {
                TyKind::Opaque(o, l) => {
                    if !self.typeck.hidden.contains_key(&o) {
                        let owner = tcx.opaque(o).owner;
                        self.need(owner);
                    }
                    stack.extend(tcx.tys(l));
                }
                TyKind::Adt(_, l) | TyKind::Tuple(l) | TyKind::FnDef(_, l) | TyKind::Projection(_, l) | TyKind::Closure(_, _, l) => stack.extend(tcx.tys(l)),
                TyKind::Ref(_, x) | TyKind::Ptr(_, x) | TyKind::Slice(x) | TyKind::Array(x, _) | TyKind::Pat(x, ..) => stack.push(x),
                TyKind::FnPtr(s) => {
                    let s = tcx.sig_of(s);
                    stack.extend(tcx.tys(s.inputs));
                    stack.push(s.output);
                }
                _ => {}
            }
        }
    }

    fn is_kernel(&self, f: DefId) -> bool {
        let def = &self.r.defs[f.0 as usize];
        crate::device::kernel_target(&self.crates[def.krate as usize].files[def.file as usize].ast, def.node).is_some()
    }

    fn miss(&mut self, why: String) {
        *self.unresolved.entry(why).or_default() += 1;
    }

    fn item(&mut self, item: Item) {
        // A body not checked yet: the item waits for it.
        let owner = match item {
            Item::Fn(d, _) | Item::Const(d, _) | Item::Static(d) => Some(d),
            _ => None,
        };
        if let Some(d) = owner
            && self.need(d)
        {
            return;
        }
        match item {
            Item::Fn(d, args) => self.body(d, args),
            Item::Const(d, args) => self.body(d, args),
            Item::Static(d) => {
                let empty = self.tcx.list(Vec::new());
                self.body(d, empty)
            }
            Item::VTable(t, tr, l) => self.vtable(t, tr, l),
            Item::DropGlue(t) => self.drop_glue(t),
            Item::ConstExpr(k, f, n) => {
                let mut nodes = vec![n];
                crate::typeck::collect_nodes(&self.crates[k as usize].files[f as usize].ast, n, &mut nodes);
                self.nodes(k as usize, f as usize, nodes, None, &[], &[]);
            }
            Item::Closure(..) | Item::Intrinsic(..) | Item::Foreign(_) => {}
        }
    }

    fn needs_drop(&mut self, t: Ty) -> bool {
        !has_param_or_infer(self.tcx, t) && self.drops.needs_drop(self.tcx, self.typeck, &mut self.solver, t)
    }

    /// The drop glue of `t`: its `Drop::drop`, and the glue of each part.
    fn drop_glue(&mut self, t: Ty) {
        let tcx = self.tcx;
        if let TyKind::Adt(d, _) = tcx.kind(t)
            && self.drops.has_impl(d)
            && let Some(&tr) = tcx.lang.get("drop")
            && let Some(m) = self.method_of(tr, "drop")
        {
            self.call(m, vec![t]);
        }
        for p in crate::drops::parts(tcx, self.typeck, &mut self.solver, t) {
            if self.needs_drop(p) {
                self.found.push(Item::DropGlue(p));
            }
        }
    }

    /// Walks the body of `d` at `args`.
    fn body(&mut self, d: DefId, args: List) {
        let tcx = self.tcx;
        let def = &self.r.defs[d.0 as usize];
        let (k, f) = (def.krate as usize, def.file as usize);
        let ast = &self.crates[k].files[f].ast;
        let params = tcx.all_params(d);
        let args = tcx.tys(args);
        let mut nodes = Vec::new();
        crate::typeck::collect_nodes(ast, def.node, &mut nodes);
        // An `async fn`: its future's `poll` is its body.
        if let Some(s) = tcx.fn_sig.get(d.0 as usize).copied().flatten()
            && let TyKind::AsyncBlock(c, _, _) = tcx.kind(tcx.sig_of(s).output)
            && tcx.closure_at(c).2 == def.node
        {
            self.found.push(Item::Closure(c, d, tcx.list(args.to_vec())));
        }
        self.nodes(k, f, nodes, Some(d), &params, &args);
    }

    /// Walks `nodes`, of crate `k`'s file `f`, written in `owner`.
    fn nodes(&mut self, k: usize, f: usize, nodes: Vec<NodeId>, owner: Option<DefId>, params: &[crate::ty::ParamId], args: &[Ty]) {
        let tcx = self.tcx;
        let ast = &self.crates[k].files[f].ast;
        let types = &self.typeck.types[k][f];
        let tables = &self.typeck.tables[k][f];
        // Every value a body makes may be dropped in it: the drop glue of
        // each type its expressions and patterns have that needs it.
        let mut typed: FastSet<Ty> = FastSet::default();
        for &n in &nodes {
            if let Some(Some(t)) = types.get(n.0 as usize)
                && typed.insert(*t)
            {
                let t = self.sub(*t, params, args);
                if self.needs_drop(t) {
                    self.found.push(Item::DropGlue(t));
                }
            }
        }
        for n in nodes {
            match ast.kind(n) {
                Kind::PathExpr | Kind::IdentPat | Kind::PathPat => self.path_use(k, f, n, params, args),
                // `try { .. }` ends in `Try::from_output`.
                Kind::Block
                    if ast.children(n).iter().any(|&c| ast.kind(c) == Kind::Keyword && ast.token(c).0 == "try")
                        && let Some(Some(t)) = types.get(n.0 as usize)
                        && let Some(&tr) = tcx.lang.get("Try")
                        && let Some(Res::Def(m)) = self.r.defs[tr.0 as usize]
                            .module
                            .and_then(|m| self.r.modules[m.0 as usize].names.get(&("from_output", Ns::Value)))
                            .map(|b| &b.res) =>
                {
                    let (m, t) = (*m, self.sub(*t, params, args));
                    self.call(m, vec![t]);
                }
                // `&x as &dyn Trait`: the vtable of `x`'s type.
                Kind::Cast
                    if let Some(&e) = ast.children(n).first()
                        && let (Some(Some(from)), Some(Some(to))) = (types.get(e.0 as usize), types.get(n.0 as usize)) =>
                {
                    let (from, to) = (self.sub(*from, params, args), self.sub(*to, params, args));
                    let pointee = |t: Ty| match tcx.kind(t) {
                        TyKind::Ref(_, x) | TyKind::Ptr(_, x) => Some(x),
                        TyKind::Adt(_, l) => tcx.tys(l).first().copied(),
                        _ => None,
                    };
                    if let (Some(src), Some(dst)) = (pointee(from), pointee(to))
                        && let TyKind::Dyn(dy) = tcx.kind(dst)
                        && !matches!(tcx.kind(src), TyKind::Dyn(_))
                        && let Some(tr) = tcx.dyn_of(dy).traits.first()
                    {
                        self.found.push(Item::VTable(src, tr.def, tr.args));
                    }
                }
                // An `async` block: the `poll` of its future.
                Kind::Block
                    if let Some(Some(t)) = types.get(n.0 as usize)
                        && let TyKind::AsyncBlock(c, _, _) = tcx.kind(*t)
                        && tcx.closure_at(c).2 == n =>
                {
                    let l = tcx.list(args.to_vec());
                    if let Some(d) = owner.or_else(|| self.typeck.closure_owners.get(&c).copied()) {
                        self.found.push(Item::Closure(c, d, l));
                    }
                }
                Kind::Closure => {
                    if let Some(Some(t)) = types.get(n.0 as usize)
                        && let TyKind::Closure(c, _, _) = tcx.kind(*t)
                    {
                        let l = tcx.list(args.to_vec());
                        if let Some(d) = owner.or_else(|| self.typeck.closure_owners.get(&c).copied()) {
                            self.found.push(Item::Closure(c, d, l));
                        }
                    }
                }
                _ => {}
            }
            if let Some(&(m, margs)) = tables.methods.get(&n) {
                let margs = self.sub_list(margs, params, args);
                self.call(m, margs);
            }
            if let Some(&(c, cargs)) = tables.consts.get(&n) {
                let cargs = self.sub_list(cargs, params, args);
                self.call(c, cargs);
            }
            if let Some(calls) = tables.implicit.get(&n) {
                for &(m, margs) in calls {
                    let margs = self.sub_list(margs, params, args);
                    self.call(m, margs);
                }
            }
            if let Some(adj) = tables.adjustments.get(&n)
                && let Some(Some(t)) = types.get(n.0 as usize)
            {
                let adj = adj.clone();
                let start = self.sub(*t, params, args);
                let end = tables.adjusted.get(&n).map(|&t| self.sub(t, params, args));
                self.adjustments(start, &adj, end);
            }
        }
    }

    fn sub(&mut self, t: Ty, params: &[crate::ty::ParamId], args: &[Ty]) -> Ty {
        let t = sub(self.tcx, &self.typeck.hidden, &mut self.solver, t, params, args);
        self.need_hidden(t);
        t
    }

    fn sub_list(&mut self, l: List, params: &[crate::ty::ParamId], args: &[Ty]) -> Vec<Ty> {
        self.tcx.tys(l).into_iter().map(|t| self.sub(t, params, args)).collect()
    }

    /// A path used as a value (or in a pattern): a function, `static` or
    /// constant.
    fn path_use(&mut self, k: usize, f: usize, n: NodeId, params: &[crate::ty::ParamId], args: &[Ty]) {
        let tcx = self.tcx;
        let types = &self.typeck.types[k][f];
        let ast = &self.crates[k].files[f].ast;
        if let Some(Some(t)) = types.get(n.0 as usize)
            && let TyKind::FnDef(fd, fargs) = tcx.kind(*t)
            && ast.kind(n) == Kind::PathExpr
        {
            let fargs = self.sub_list(fargs, params, args);
            self.call(fd, fargs);
            return;
        }
        let path = if ast.kind(n) == Kind::IdentPat { n } else { ast.children(n).first().copied().unwrap_or(n) };
        if let Some(Res::Def(d)) = self.r.res_of(k, f, path) {
            let d = *d;
            match self.r.defs[d.0 as usize].kind {
                DefKind::Static => self.found.push(Item::Static(d)),
                DefKind::ForeignStatic => self.found.push(Item::Foreign(d)),
                _ => {}
            }
        }
    }

    /// A call (or use) of function `d` at `args`.
    fn call(&mut self, d: DefId, args: Vec<Ty>) {
        let tcx = self.tcx;
        if args.iter().any(|&a| has_param_or_infer(tcx, a)) {
            let a: Vec<String> = args.iter().map(|&t| tcx.display(self.r, t)).collect();
            self.miss(format!("arguments not concrete: {}<{}>", self.r.def_path(d), a.join(", ")));
            return;
        }
        // What `drop_in_place` calls, which the compiler supplies.
        if is_drop_glue(tcx, d) {
            if let Some(&t) = args.first()
                && self.needs_drop(t)
            {
                self.found.push(Item::DropGlue(t));
            }
            return;
        }
        match instance(self.r, self.crates, tcx, &mut self.solver, d, args.clone()) {
            // A kernel for another machine is launched, not run here: what
            // the host needs is the launch hook.
            Resolved::Item(Item::Fn(f, _)) if self.is_kernel(f) => {
                if let Some(h) = crate::device::launch_hook(self.r, self.crates) {
                    self.found.push(Item::Fn(h, tcx.list(Vec::new())));
                }
            }
            Resolved::Item(it) => self.found.push(it),
            Resolved::Builtin => self.builtin_call(d, &args),
            Resolved::NoImpl => self.miss("associated constant without an impl".into()),
            Resolved::None => {}
        }
    }

    /// A trait method with a built-in impl: a closure, function item or
    /// pointer called through `Fn`, a method of a `dyn` (through its
    /// vtable), or `Clone::clone` of a tuple or pattern type. A function
    /// item's own body is what runs; a tuple's clone clones each element.
    fn builtin_call(&mut self, d: DefId, args: &[Ty]) {
        let tcx = self.tcx;
        let self_ty = args[0];
        if trait_of(self.r, d).is_some_and(|tr| tcx.lang.get("clone") == Some(&tr)) {
            match tcx.kind(self_ty) {
                TyKind::Tuple(l) => {
                    for t in tcx.tys(l) {
                        self.call(d, vec![t]);
                    }
                    return;
                }
                TyKind::Pat(..)
                | TyKind::Bool
                | TyKind::Char
                | TyKind::Int(_)
                | TyKind::Uint(_)
                | TyKind::Float(_)
                | TyKind::Never
                | TyKind::Ref(Mutbl::Not, _)
                | TyKind::Ptr(..)
                | TyKind::FnDef(..)
                | TyKind::FnPtr(_)
                | TyKind::Closure(..) => return,
                _ => {}
            }
        }
        let inner = match tcx.kind(self_ty) {
            TyKind::Ref(_, x) => x,
            _ => self_ty,
        };
        match tcx.kind(inner) {
            TyKind::FnDef(f, fargs) => self.call(f, tcx.tys(fargs)),
            TyKind::Closure(..) | TyKind::AsyncBlock(..) | TyKind::FnPtr(_) | TyKind::Dyn(_) => {}
            _ => {
                let name = self.r.def_path(d);
                self.miss(format!("no impl for {name} on {}", tcx.display(self.r, self_ty)));
            }
        }
    }

    /// What `adj` calls, from `start` (the expression's type); `end` is
    /// the type after them.
    fn adjustments(&mut self, start: Ty, adj: &[Adjust], end: Option<Ty>) {
        let tcx = self.tcx;
        let mut cur = start;
        for (i, a) in adj.iter().enumerate() {
            match a {
                Adjust::Deref => {
                    cur = match tcx.kind(cur) {
                        TyKind::Ref(_, x) | TyKind::Ptr(_, x) => x,
                        TyKind::Adt(_, l) => tcx.tys(l).first().copied().unwrap_or(cur),
                        _ => cur,
                    }
                }
                Adjust::OverloadedDeref => {
                    let mutable = matches!(adj.get(i + 1), Some(Adjust::Borrow(Mutbl::Mut)));
                    let Some(&deref) = tcx.lang.get("deref") else { return };
                    if let Some(m) = self.method_of(deref, "deref") {
                        self.call(m, vec![cur]);
                    }
                    if mutable
                        && let Some(&dm) = tcx.lang.get("deref_mut")
                        && let Some(m) = self.method_of(dm, "deref_mut")
                    {
                        self.call(m, vec![cur]);
                    }
                    let Some(&target) = tcx.lang.get("deref_target") else { return };
                    let p = tcx.mk(TyKind::Projection(target, tcx.list(vec![cur])));
                    cur = self.solver.normalize(p);
                }
                Adjust::Borrow(m) => cur = tcx.mk(TyKind::Ref(*m, cur)),
                Adjust::Unsize => {
                    let Some(to) = end else { return };
                    let pointee = |t: Ty| match tcx.kind(t) {
                        TyKind::Ref(_, x) | TyKind::Ptr(_, x) => Some(x),
                        TyKind::Adt(_, l) => tcx.tys(l).first().copied(),
                        _ => None,
                    };
                    if let (Some(src), Some(dst)) = (pointee(cur), pointee(to))
                        && let TyKind::Dyn(dy) = tcx.kind(dst)
                        && !matches!(tcx.kind(src), TyKind::Dyn(_))
                        && let Some(tr) = tcx.dyn_of(dy).traits.first()
                    {
                        self.found.push(Item::VTable(src, tr.def, tr.args));
                    }
                    cur = to;
                }
                _ => {}
            }
        }
    }

    fn method_of(&self, tr: DefId, name: &str) -> Option<DefId> {
        let m = self.r.defs[tr.0 as usize].module?;
        match self.r.modules[m.0 as usize].names.get(&(name, Ns::Value)).map(|b| &b.res) {
            Some(Res::Def(d)) => Some(*d),
            _ => None,
        }
    }

    /// A vtable of `t` for trait `tr` at `args`: each method of `tr` and
    /// its supertraits, for `t`.
    fn vtable(&mut self, t: Ty, tr: DefId, args: List) {
        let hidden = &self.typeck.hidden;
        let entries = vtable_entries(self.r, self.tcx, hidden, &mut self.solver, t, tr, &self.tcx.tys(args));
        for (method, args) in entries {
            self.call(method, args);
        }
        // The vtables a `dyn` of it can be upcast to.
        let hidden = &self.typeck.hidden;
        for (d, a) in vtable_supers(self.tcx, hidden, &mut self.solver, t, tr, &self.tcx.tys(args)) {
            let l = self.tcx.list(a);
            self.found.push(Item::VTable(t, d, l));
        }
        // A function item as `dyn Fn…`: the function it names.
        if let TyKind::FnDef(d, l) = self.tcx.kind(t) {
            self.call(d, self.tcx.tys(l));
        }
        if self.needs_drop(t) {
            self.found.push(Item::DropGlue(t));
        }
    }
}

/// The traits of a vtable of `tr`: `tr`, then its supertraits, those of
/// each in turn (each once).
fn vtable_traits(tcx: &TyCtxt, tr: DefId) -> Vec<DefId> {
    let mut traits = vec![tr];
    let mut i = 0;
    while i < traits.len() {
        if let Some(td) = tcx.traits.get(&traits[i]) {
            for s in &td.supertraits {
                if !traits.contains(&s.def) {
                    traits.push(s.def);
                }
            }
        }
        i += 1;
    }
    traits
}

/// The methods of a vtable of trait `tr`, in the order of its entries
/// after the drop function, size and alignment: those of each of
/// `vtable_traits`, in the order they are written. Methods with generic
/// parameters of their own are not in it (they cannot be called through
/// `dyn`).
pub(crate) fn vtable_methods(r: &Resolver, tcx: &TyCtxt, tr: DefId) -> Vec<DefId> {
    let mut out = Vec::new();
    for tr in vtable_traits(tcx, tr) {
        let Some(m) = r.defs[tr.0 as usize].module else { continue };
        let mut methods: Vec<DefId> = r.modules[m.0 as usize]
            .names
            .values()
            .filter_map(|b| match b.res {
                Res::Def(d) if r.defs[d.0 as usize].kind == DefKind::AssocFn => Some(d),
                _ => None,
            })
            .filter(|&d| tcx.all_params(d).len() == tcx.all_params(tr).len())
            .collect();
        methods.sort();
        methods.dedup();
        out.extend(methods);
    }
    out
}

/// Each method of a vtable of `t` for trait `tr` at `args` (after
/// `Self`), as `vtable_methods` orders them, with the arguments it is
/// called at: `t`, then its trait's (a supertrait's put in terms of
/// `tr`'s).
pub(crate) fn vtable_entries(
    r: &Resolver,
    tcx: &TyCtxt,
    hidden: &FastMap<crate::ty::OpaqueId, Ty>,
    solver: &mut Solver,
    t: Ty,
    tr: DefId,
    args: &[Ty],
) -> Vec<(DefId, Vec<Ty>)> {
    let at = vtable_trait_args(tcx, hidden, solver, t, tr, args);
    vtable_methods(r, tcx, tr)
        .into_iter()
        .filter_map(|m| {
            let a = at.get(&trait_of(r, m)?)?.clone();
            Some((m, a))
        })
        .collect()
}

/// Each trait of a vtable of `tr` for `t`, with its arguments (`Self` first).
fn vtable_trait_args(
    tcx: &TyCtxt,
    hidden: &FastMap<crate::ty::OpaqueId, Ty>,
    solver: &mut Solver,
    t: Ty,
    tr: DefId,
    args: &[Ty],
) -> FastMap<DefId, Vec<Ty>> {
    let mut at: FastMap<DefId, Vec<Ty>> = FastMap::default();
    let mut first = vec![t];
    first.extend_from_slice(args);
    at.insert(tr, first);
    for d in vtable_traits(tcx, tr) {
        let Some(own) = at.get(&d).cloned() else { continue };
        let Some(td) = tcx.traits.get(&d) else { continue };
        let params = tcx.all_params(d);
        for s in &td.supertraits {
            if at.contains_key(&s.def) {
                continue;
            }
            let mut sa = vec![t];
            sa.extend(tcx.tys(s.args).into_iter().map(|a| sub(tcx, hidden, solver, a, &params, &own)));
            at.insert(s.def, sa);
        }
    }
    at
}

/// The supertraits `dyn tr` can be upcast to, in the order a vtable of `tr`
/// ends with pointers to their vtables (for `t`), with their arguments
/// after `Self`. (Not `Sized`, which is no trait object.)
pub(crate) fn vtable_supers(
    tcx: &TyCtxt,
    hidden: &FastMap<crate::ty::OpaqueId, Ty>,
    solver: &mut Solver,
    t: Ty,
    tr: DefId,
    args: &[Ty],
) -> Vec<(DefId, Vec<Ty>)> {
    let at = vtable_trait_args(tcx, hidden, solver, t, tr, args);
    vtable_traits(tcx, tr)
        .into_iter()
        .skip(1)
        .filter(|d| tcx.lang.get("sized") != Some(d))
        .filter_map(|d| at.get(&d).map(|a| (d, a[1..].to_vec())))
        .collect()
}

/// How many methods a vtable of `tr` has, the supers' pointers' index
/// of `target` among `tr`'s supertraits, if it is one.
pub(crate) fn super_index(tcx: &TyCtxt, tr: DefId, target: DefId) -> Option<usize> {
    vtable_traits(tcx, tr).into_iter().skip(1).filter(|d| tcx.lang.get("sized") != Some(d)).position(|d| d == target)
}

/// `t` at an instance: `args` put for `params`, `impl Trait` revealed,
/// projections normalised.
pub(crate) fn sub(
    tcx: &TyCtxt,
    hidden: &FastMap<crate::ty::OpaqueId, Ty>,
    solver: &mut Solver,
    t: Ty,
    params: &[crate::ty::ParamId],
    args: &[Ty],
) -> Ty {
    let t = subst(tcx, t, params, args);
    let t = reveal(tcx, hidden, t);
    let t = solver.normalize(t);
    reveal(tcx, hidden, t)
}

/// What a use of item `d` at concrete `args` is.
pub(crate) enum Resolved {
    /// A function, intrinsic, foreign function or constant.
    Item(Item),
    /// A trait method with a built-in impl (`Fn` of a closure, `Clone` of
    /// a `Copy` type, a `dyn` method).
    Builtin,
    /// An associated constant with no impl.
    NoImpl,
    /// Not code: a constructor, say.
    None,
}

/// Whether `d` is the function whose body the compiler replaces with a
/// type's drop glue (`drop_glue`, which `drop_in_place` calls; in older
/// `core`, `drop_in_place` itself).
pub(crate) fn is_drop_glue(tcx: &TyCtxt, d: DefId) -> bool {
    tcx.lang.get("drop_glue") == Some(&d) || tcx.lang.get("drop_in_place") == Some(&d)
}

/// Whether `d` is a compiler intrinsic. `core::intrinsics::likely` and
/// `unlikely` are too: in newer `core` they are functions whose untaken
/// side calls `cold_path`, and lowered as intrinsics, the hint stays at the
/// branch that tests them (as `llvm.expect`).
pub(crate) fn is_intrinsic(r: &Resolver, crates: &[ParsedCrate], d: DefId) -> bool {
    let def = &r.defs[d.0 as usize];
    let ast = &crates[def.krate as usize].files[def.file as usize].ast;
    crate::session::has_attribute(ast, def.node, "rustc_intrinsic")
        || (matches!(def.name, "likely" | "unlikely") && r.def_path(d) == format!("core::intrinsics::{}", def.name))
}

/// The `core::panicking::panic_const` functions lowering's division
/// checks call.
pub(crate) const PANIC_CONSTS: [&str; 4] = ["panic_const_div_by_zero", "panic_const_rem_by_zero", "panic_const_div_overflow", "panic_const_rem_overflow"];

/// Whether `d` is a declaration of `core`'s `panic_impl`.
fn is_panic_impl(r: &Resolver, crates: &[ParsedCrate], d: DefId) -> bool {
    let def = &r.defs[d.0 as usize];
    def.name == "panic_impl"
        && crate::session::attribute_value(&crates[def.krate as usize].files[def.file as usize].ast, def.node, "lang").as_deref() == Some("panic_impl")
}

/// The trait an associated item is in, if it is in one.
pub(crate) fn trait_of(r: &Resolver, item: DefId) -> Option<DefId> {
    let m = r.defs[item.0 as usize].parent?;
    let d = r.modules[m.0 as usize].def?;
    (r.defs[d.0 as usize].kind == DefKind::Trait).then_some(d)
}

/// Resolves a use of `d` at `args` (all concrete): a trait method to the
/// impl's method (or the trait's default), an associated constant to the
/// impl's.
pub(crate) fn instance(r: &Resolver, crates: &[ParsedCrate], tcx: &TyCtxt, solver: &mut Solver, d: DefId, args: Vec<Ty>) -> Resolved {
    let kind = r.defs[d.0 as usize].kind;
    match kind {
        // `core`'s `panic_impl` (declared twice) is the program's
        // `#[panic_handler]`.
        DefKind::ForeignFn
            if let Some(&h) = tcx.lang.get("panic_handler")
                && is_panic_impl(r, crates, d) =>
        {
            Resolved::Item(Item::Fn(h, tcx.list(Vec::new())))
        }
        DefKind::ForeignFn => Resolved::Item(Item::Foreign(d)),
        DefKind::Const => Resolved::Item(Item::Const(d, tcx.list(args))),
        // An inherent impl's constant is itself; a trait's, the impl's.
        DefKind::AssocConst if trait_of(r, d).is_none() => Resolved::Item(Item::Const(d, tcx.list(args))),
        DefKind::AssocConst => match solver.resolve_method(d, &args) {
            Some((c, a)) => Resolved::Item(Item::Const(c, tcx.list(a))),
            None => Resolved::NoImpl,
        },
        DefKind::Fn | DefKind::AssocFn => {
            let (f, a) = if kind == DefKind::AssocFn && trait_of(r, d).is_some() {
                match solver.resolve_method(d, &args) {
                    Some(x) => x,
                    None => return Resolved::Builtin,
                }
            } else {
                (d, args)
            };
            let l = tcx.list(a);
            let def = &r.defs[f.0 as usize];
            let ast = &crates[def.krate as usize].files[def.file as usize].ast;
            // (An intrinsic with a body of its own for the machines that have
            // nothing better: `prefetch`es, the contract checks, `return_address`.)
            let fallback = matches!(def.name, "prefetch_read_data" | "prefetch_read_instruction" | "prefetch_write_data" | "prefetch_write_instruction" | "contract_check_requires" | "contract_check_ensures" | "return_address" | "va_copy" | "va_end")
                && ast.child(def.node, Kind::Block).is_some();
            Resolved::Item(if is_intrinsic(r, crates, f) && !fallback {
                Item::Intrinsic(f, l)
            } else if ast.child(def.node, Kind::Block).is_none() {
                Item::Foreign(f)
            } else {
                Item::Fn(f, l)
            })
        }
        _ => Resolved::None,
    }
}

/// Whether a type still has generic parameters or variables in it.
pub(crate) fn has_param_or_infer(tcx: &TyCtxt, t: Ty) -> bool {
    match tcx.kind(t) {
        TyKind::Param(_) | TyKind::Infer(_) | TyKind::Error => true,
        TyKind::Tuple(l) | TyKind::Adt(_, l) | TyKind::FnDef(_, l) | TyKind::Projection(_, l) => {
            tcx.tys(l).into_iter().any(|x| has_param_or_infer(tcx, x))
        }
        TyKind::Ref(_, x) | TyKind::Ptr(_, x) | TyKind::Slice(x) | TyKind::Pat(x, ..) => has_param_or_infer(tcx, x),
        TyKind::Array(x, c) => {
            has_param_or_infer(tcx, x) || matches!(tcx.const_of(c), crate::ty::Const::Param(_) | crate::ty::Const::Infer(_) | crate::ty::Const::Error)
        }
        TyKind::FnPtr(s) => {
            let s = tcx.sig_of(s);
            has_param_or_infer(tcx, s.output) || tcx.tys(s.inputs).into_iter().any(|x| has_param_or_infer(tcx, x))
        }
        TyKind::Closure(_, s, l) => {
            let s = tcx.sig_of(s);
            has_param_or_infer(tcx, s.output)
                || tcx.tys(s.inputs).into_iter().any(|x| has_param_or_infer(tcx, x))
                || tcx.tys(l).into_iter().any(|x| has_param_or_infer(tcx, x))
        }
        TyKind::AsyncBlock(_, o, l) | TyKind::Coroutine(_, o, l) | TyKind::GenBlock(_, o, l, _) => {
            has_param_or_infer(tcx, o) || has_param_or_infer_list(tcx, &tcx.tys(l))
        }
        // Not revealed: its owner's body did not say what it is.
        TyKind::Opaque(..) => true,
        TyKind::ConstArg(c) => matches!(tcx.const_of(c), crate::ty::Const::Param(_) | crate::ty::Const::Infer(_) | crate::ty::Const::Error),
        _ => false,
    }
}

/// Whether any of `ts` still has generic parameters or variables in it.
pub(crate) fn has_param_or_infer_list(tcx: &TyCtxt, ts: &[Ty]) -> bool {
    ts.iter().any(|&t| has_param_or_infer(tcx, t))
}

/// `t` with each `impl Trait` in it replaced by what it is (its hidden
/// type, at its arguments). One that is part of itself is left as it is.
pub fn reveal(tcx: &TyCtxt, hidden: &FastMap<crate::ty::OpaqueId, Ty>, t: Ty) -> Ty {
    reveal_in(tcx, hidden, t, &mut Vec::new())
}

/// `reveal`, inside the `impl Trait`s `open`.
fn reveal_in(tcx: &TyCtxt, hidden: &FastMap<crate::ty::OpaqueId, Ty>, t: Ty, open: &mut Vec<Ty>) -> Ty {
    let mut list = |l: List, open: &mut Vec<Ty>| tcx.list(tcx.tys(l).into_iter().map(|x| reveal_in(tcx, hidden, x, open)).collect());
    match tcx.kind(t) {
        TyKind::Opaque(o, l) => match hidden.get(&o) {
            // (Or one that grows each time round.)
            Some(&h) if !open.contains(&t) && open.len() < 64 => {
                let owner = tcx.opaque(o).owner;
                let h = subst(tcx, h, &tcx.all_params(owner), &tcx.tys(l));
                open.push(t);
                let h = reveal_in(tcx, hidden, h, open);
                open.pop();
                h
            }
            _ => t,
        },
        TyKind::Tuple(l) => tcx.mk(TyKind::Tuple(list(l, open))),
        TyKind::Adt(d, l) => tcx.mk(TyKind::Adt(d, list(l, open))),
        TyKind::FnDef(d, l) => tcx.mk(TyKind::FnDef(d, list(l, open))),
        TyKind::Projection(d, l) => tcx.mk(TyKind::Projection(d, list(l, open))),
        TyKind::Ref(m, x) => tcx.mk(TyKind::Ref(m, reveal_in(tcx, hidden, x, open))),
        TyKind::Ptr(m, x) => tcx.mk(TyKind::Ptr(m, reveal_in(tcx, hidden, x, open))),
        TyKind::Slice(x) => tcx.mk(TyKind::Slice(reveal_in(tcx, hidden, x, open))),
        TyKind::Array(x, c) => tcx.mk(TyKind::Array(reveal_in(tcx, hidden, x, open), c)),
        TyKind::Pat(x, a, b) => tcx.mk(TyKind::Pat(reveal_in(tcx, hidden, x, open), a, b)),
        TyKind::FnPtr(s) => {
            let mut sig = tcx.sig_of(s);
            sig.inputs = list(sig.inputs, open);
            sig.output = reveal_in(tcx, hidden, sig.output, open);
            tcx.mk(TyKind::FnPtr(tcx.sig(sig)))
        }
        TyKind::Closure(c, s, l) => {
            let mut sig = tcx.sig_of(s);
            sig.inputs = list(sig.inputs, open);
            sig.output = reveal_in(tcx, hidden, sig.output, open);
            tcx.mk(TyKind::Closure(c, tcx.sig(sig), list(l, open)))
        }
        TyKind::AsyncBlock(c, o, l) => tcx.mk(TyKind::AsyncBlock(c, reveal_in(tcx, hidden, o, open), list(l, open))),
        TyKind::Coroutine(c, o, l) => tcx.mk(TyKind::Coroutine(c, reveal_in(tcx, hidden, o, open), list(l, open))),
        TyKind::GenBlock(c, y, l, a) => tcx.mk(TyKind::GenBlock(c, reveal_in(tcx, hidden, y, open), list(l, open), a)),
        _ => t,
    }
}

/// An item's path, with an impl's item as `<Type as Trait>::name` (or
/// `<Type>::name`) rather than `{impl}::name`.
pub fn item_path(r: &Resolver, tcx: &TyCtxt, d: DefId) -> String {
    let def = &r.defs[d.0 as usize];
    if let Some(m) = def.parent
        && let Some(i) = r.modules[m.0 as usize].def
        && r.defs[i.0 as usize].kind == DefKind::Impl
        && let Some(&ix) = tcx.impl_index.get(&i)
    {
        let imp = &tcx.impls[ix];
        let self_ty = tcx.display(r, imp.self_ty);
        return match &imp.trait_ref {
            Some(t) => format!("<{self_ty} as {}>::{}", r.def_path(t.def), def.name),
            None => format!("<{self_ty}>::{}", def.name),
        };
    }
    r.def_path(d)
}

impl MonoItems {
    /// One item per line, for `--dump-mono`.
    pub fn dump(&self, r: &Resolver, tcx: &TyCtxt) -> String {
        use std::fmt::Write;
        let args = |l: List| {
            let v = tcx.tys(l);
            if v.is_empty() {
                String::new()
            } else {
                let s: Vec<String> = v.into_iter().map(|t| tcx.display(r, t)).collect();
                format!("<{}>", s.join(", "))
            }
        };
        let mut lines: Vec<String> = self
            .items
            .iter()
            .map(|it| match *it {
                Item::ConstExpr(k, f, n) => format!("constant expression {k}:{f}:{}", n.0),
                Item::Fn(d, l) => format!("fn {}{}", item_path(r, tcx, d), args(l)),
                Item::Closure(c, d, l) => format!("closure @{} in {}{}", tcx.closure_at(c).2.0, r.def_path(d), args(l)),
                Item::Intrinsic(d, l) => format!("intrinsic {}{}", r.def_path(d), args(l)),
                Item::Foreign(d) => format!("foreign {}", r.def_path(d)),
                Item::Static(d) => format!("static {}", r.def_path(d)),
                Item::Const(d, l) => format!("const {}{}", r.def_path(d), args(l)),
                Item::VTable(t, tr, _) => format!("vtable {} as {}", tcx.display(r, t), r.def_path(tr)),
                Item::DropGlue(t) => format!("drop glue {}", tcx.display(r, t)),
            })
            .collect();
        lines.sort();
        let mut out = String::new();
        for l in lines {
            let _ = writeln!(out, "{l}");
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use crate::session::{CrateRoot, Options, Session};

    /// `core` from the toolchain's rust-src, if it is installed.
    fn core_src() -> Option<std::path::PathBuf> {
        let out = std::process::Command::new("rustc").args(["--print", "sysroot"]).output().ok()?;
        let root = std::path::PathBuf::from(String::from_utf8(out.stdout).ok()?.trim());
        let core = root.join("lib/rustlib/src/rust/library/core/src/lib.rs");
        core.exists().then_some(core)
    }

    #[test]
    fn program_items() {
        let Some(core) = core_src() else {
            eprintln!("no rust-src: skipped");
            return;
        };
        let file = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/mono/program.rs");
        let session = Session::new(Options { threads: 4, cfg: Some(crate::cfg::CfgSet::host()), ..Default::default() });
        let mut crates = session.parse_crates(vec![CrateRoot::new("core", core), CrateRoot::new("program", &file)]);
        session.expand(&mut crates);
        let r = session.resolve(&crates);
        let tcx = session.collect_types(&crates, &r);
        let index = crate::typeck::Index::new(&tcx, &r);
        let res = session.typeck_with(&crates, &r, &tcx, &index);
        let roots = super::roots(&r, &tcx, &crates, 1, false);
        let mono = session.collect_mono_items(&crates, &r, &tcx, &index, &res, roots);
        let dump = mono.dump(&r, &tcx);
        assert!(mono.unresolved.is_empty(), "not resolved: {:?}", mono.unresolved);
        for want in [
            // Generic functions at their arguments, and trait methods
            // resolved to the impl (or the trait's default body).
            "fn program::total<Square>",
            "fn program::Area::twice<Rect>",
            "fn <Square as program::Area>::area",
            "fn <u64 as core::convert::From>::from",
            "fn core::cmp::Ord::max<u64>",
            // `?` through `Try` and `FromResidual`.
            "fn <Option<T> as core::ops::try_trait::Try>::branch<u32>",
            "fn <Option<T> as core::ops::try_trait::FromResidual>::from_residual<u32>",
            // `for` through `IntoIterator` and `Iterator::next`.
            "fn <Iter<T> as core::iter::traits::iterator::Iterator>::next<&dyn Area>",
            // Iterators in core, with the closure `map_fold` returns
            // (`impl FnMut`) seen through.
            "fn <Iter<T> as core::iter::traits::iterator::Iterator>::fold<Square, u64, {closure}(u64, &Square) -> u64>",
            // `impl Trait` as a parameter and as a result.
            "fn program::apply<{closure}(u64) -> u64>",
            "fn program::adder",
            // Unsizing to `dyn Area` needs each type's vtable.
            "vtable Rect as program::Area",
            "vtable Square as program::Area",
        ] {
            assert!(dump.lines().any(|l| l == want), "no `{want}` in:\n{dump}");
        }
        assert!(
            dump.lines().any(|l| l.starts_with("closure @") && l.ends_with("in program::adder")),
            "no closure of adder in:\n{dump}"
        );
    }

    /// Checking only the bodies monomorphisation reaches finds the same
    /// items as checking every body first, with far fewer bodies checked.
    #[test]
    fn lazy_type_checking_finds_the_same_items() {
        let Some(core) = core_src() else {
            eprintln!("no rust-src: skipped");
            return;
        };
        let file = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/mono/program.rs");
        let session = Session::new(Options { threads: 4, cfg: Some(crate::cfg::CfgSet::host()), ..Default::default() });
        let mut crates = session.parse_crates(vec![CrateRoot::new("core", core), CrateRoot::new("program", &file)]);
        session.expand(&mut crates);
        let r = session.resolve(&crates);
        let tcx = session.collect_types(&crates, &r);
        let index = crate::typeck::Index::new(&tcx, &r);
        let all = session.typeck_with(&crates, &r, &tcx, &index);
        let roots = super::roots(&r, &tcx, &crates, 1, false);
        let eager = session.collect_mono_items(&crates, &r, &tcx, &index, &all, roots.clone());
        let mut some = crate::typeck::TypeckResults::empty(&crates);
        let lazy = session.collect_mono_items_lazily(&crates, &r, &tcx, &index, &mut some, roots);
        assert_eq!(eager.dump(&r, &tcx), lazy.dump(&r, &tcx));
        assert!(some.stats.bodies * 10 < all.stats.bodies, "{} of {} bodies checked", some.stats.bodies, all.stats.bodies);
    }
}
