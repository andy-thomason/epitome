//! `Dst: TransmuteFrom<Src, ASSUME>`: whether every value of `Src` is, byte
//! for byte, a value of `Dst`. As rustc does it, a type is the byte strings
//! its values may be, here a graph: one value is one path from start to
//! end. `Dst` is transmutable from `Src` if every path of `Src` (one of
//! them, if the caller promises validity) can be followed in `Dst`.

use crate::hash::{FastMap, FastSet};
use crate::layout::{LayoutCx, TargetData, Variants};
use crate::resolve::DefId;
use crate::ty::collect::subst;
use crate::ty::{AdtKind, Const, IntTy, Mutbl, Ty, TyKind, UintTy};
use super::check::FnCtxt;
use crate::ty::Pred;

/// What the caller says need not be checked.
#[derive(Clone, Copy, Default)]
struct Assume {
    alignment: bool,
    safety: bool,
    validity: bool,
    lifetimes: bool,
}

/// Why a type has no graph.
enum No {
    /// Its layout is not defined (`repr(Rust)`): nothing may be said of
    /// its bytes.
    Undefined,
    /// Not known here (a parameter), or not followed (very large).
    Unknown,
}

/// A set of byte values.
type Bytes = [u64; 4];

fn bytes(lo: u8, hi: u8) -> Bytes {
    let mut s = [0u64; 4];
    for b in lo..=hi {
        s[b as usize / 64] |= 1 << (b % 64);
    }
    s
}

#[derive(Clone, Copy)]
enum Edge {
    /// Nothing read.
    Free,
    Byte(Bytes),
    /// A byte that need not be initialised.
    Uninit,
    /// A whole reference, to be judged by what it points at.
    Ref(Mutbl, Ty),
}

#[derive(Default)]
struct Graph {
    edges: Vec<Vec<(Edge, usize)>>,
    end: usize,
}

impl Graph {
    fn node(&mut self) -> usize {
        self.edges.push(Vec::new());
        self.edges.len() - 1
    }

    fn step(&mut self, from: usize, e: Edge) -> usize {
        let to = self.node();
        self.edges[from].push((e, to));
        to
    }

    /// Removes the paths that never reach the end (through `!`).
    fn prune(&mut self) {
        let mut live = vec![false; self.edges.len()];
        live[self.end] = true;
        // (Edges go only to later nodes, but for `Free` joins.)
        loop {
            let mut changed = false;
            for n in (0..self.edges.len()).rev() {
                if !live[n] && self.edges[n].iter().any(|e| live[e.1]) {
                    live[n] = true;
                    changed = true;
                }
            }
            if !changed {
                break;
            }
        }
        for out in &mut self.edges {
            out.retain(|e| live[e.1]);
        }
    }

    /// `set` and what is reached from it reading nothing.
    fn closure(&self, mut set: Vec<usize>) -> Vec<usize> {
        let mut i = 0;
        while i < set.len() {
            for &(e, to) in &self.edges[set[i]] {
                if matches!(e, Edge::Free) && !set.contains(&to) {
                    set.push(to);
                }
            }
            i += 1;
        }
        set.sort_unstable();
        set.dedup();
        set
    }
}

/// The most bytes of one type that are followed.
const MOST: u64 = 4096;

struct Builder<'c, 'a, 's> {
    cx: &'c LayoutCx<'a, 's>,
    graph: Graph,
    /// Whether any struct, enum or union is in it: one may have rules of
    /// its own about its bytes.
    named: bool,
}

impl Builder<'_, '_, '_> {
    fn size(&self, t: Ty) -> Result<u64, No> {
        self.cx.layout_of(t).map(|l| l.size).map_err(|_| No::Unknown)
    }

    fn uninit(&mut self, mut at: usize, count: u64) -> usize {
        for _ in 0..count {
            at = self.graph.step(at, Edge::Uninit);
        }
        at
    }

    /// `size` bytes of `value`, little end first.
    fn exactly(&mut self, mut at: usize, value: u128, size: u64) -> usize {
        for i in 0..size {
            let b = (value >> (8 * i)) as u8;
            at = self.graph.step(at, Edge::Byte(bytes(b, b)));
        }
        at
    }

    /// The paths of `t` from `at`; the node they end at.
    fn ty(&mut self, at: usize, t: Ty, depth: u32) -> Result<usize, No> {
        let tcx = self.cx.tcx;
        if depth > 16 || self.graph.edges.len() as u64 > 4 * MOST {
            return Err(No::Unknown);
        }
        // No path, whatever its layout.
        if self.uninhabited(t, 0) {
            self.named |= matches!(tcx.kind(t), TyKind::Adt(..));
            return Ok(self.graph.node());
        }
        match tcx.kind(t) {
            TyKind::Bool => Ok(self.graph.step(at, Edge::Byte(bytes(0, 1)))),
            TyKind::Int(_) | TyKind::Uint(_) | TyKind::Float(_) => {
                let mut at = at;
                for _ in 0..self.size(t)? {
                    at = self.graph.step(at, Edge::Byte(bytes(0, 255)));
                }
                Ok(at)
            }
            // `0..=0xD7FF` and `0xE000..=0x10FFFF`.
            TyKind::Char => {
                let end = self.graph.node();
                for [a, b, c, d] in [
                    [(0, 255), (0, 0xD7), (0, 0), (0, 0)],
                    [(0, 255), (0xE0, 255), (0, 0), (0, 0)],
                    [(0, 255), (0, 255), (1, 0x10), (0, 0)],
                ] {
                    let mut n = at;
                    for (lo, hi) in [a, b, c, d] {
                        n = self.graph.step(n, Edge::Byte(bytes(lo, hi)));
                    }
                    self.graph.edges[n].push((Edge::Free, end));
                }
                Ok(end)
            }
            TyKind::Tuple(l) if tcx.tys(l).is_empty() => Ok(at),
            // A tuple is laid out as it is (its fields in the order the layout gives them).
            TyKind::Tuple(l) => {
                let layout = self.cx.layout_of(t).map_err(|_| No::Unknown)?;
                if layout.size > MOST {
                    return Err(No::Unknown);
                }
                let f = tcx.tys(l).to_vec();
                let offsets: Vec<u64> = (0..f.len()).map(|i| layout.offset(i)).collect();
                self.fields(at, &f, &offsets, 0, layout.size, depth)
            }
            TyKind::Array(e, _) => {
                let each = self.size(e)?;
                let all = self.size(t)?;
                let count = match self.cx.layout_of(t).map_err(|_| No::Unknown)?.fields {
                    crate::layout::Fields::Array { count, .. } => count,
                    _ => return Err(No::Unknown),
                };
                if all > i64::MAX as u64 {
                    return Err(No::Undefined);
                }
                if all > MOST || each == 0 && count > MOST {
                    return Err(No::Unknown);
                }
                // (Even with no element, the element's layout must be
                // defined.)
                let probe = self.graph.node();
                self.ty(probe, e, depth + 1)?;
                let mut at = at;
                for _ in 0..count {
                    at = self.ty(at, e, depth + 1)?;
                }
                Ok(at)
            }
            TyKind::Ref(m, x) => Ok(self.graph.step(at, Edge::Ref(m, x))),
            TyKind::Adt(d, l) => self.adt(at, t, d, &tcx.tys(l), depth),
            TyKind::Str | TyKind::Slice(_) | TyKind::Dyn(_) | TyKind::Tuple(_) | TyKind::Ptr(..) | TyKind::FnPtr(_) => Err(No::Undefined),
            TyKind::Param(_) | TyKind::Projection(..) => Err(No::Undefined),
            _ => Err(No::Unknown),
        }
    }

    /// Whether `t` has no value.
    fn uninhabited(&self, t: Ty, depth: u32) -> bool {
        let tcx = self.cx.tcx;
        if depth > 8 {
            return false;
        }
        match tcx.kind(t) {
            TyKind::Never => true,
            TyKind::Ref(_, x) => self.uninhabited(x, depth + 1),
            TyKind::Array(x, _) => self.uninhabited(x, depth + 1) && self.cx.layout_of(t).is_ok_and(|l| matches!(l.fields, crate::layout::Fields::Array { count, .. } if count > 0)),
            TyKind::Adt(d, l) => {
                let params = tcx.all_params(d);
                let args = tcx.tys(l);
                let Some(adt) = tcx.adts.get(&d).filter(|a| a.kind != AdtKind::Union && params.len() == args.len()) else { return false };
                adt.variants.iter().all(|v| v.fields.iter().any(|f| self.uninhabited(subst(tcx, f.ty, &params, &args), depth + 1)))
            }
            _ => false,
        }
    }

    /// The fields of a variant, at `offsets`, from `at` which is `from`
    /// bytes in, padded to `size`.
    fn fields(&mut self, mut at: usize, fields: &[Ty], offsets: &[u64], mut from: u64, size: u64, depth: u32) -> Result<usize, No> {
        let mut order: Vec<usize> = (0..fields.len()).collect();
        order.sort_by_key(|&i| offsets[i]);
        for i in order {
            let n = self.size(fields[i])?;
            if n == 0 {
                // (Its layout must still be defined, and it may be `!`.)
                at = self.ty(at, fields[i], depth + 1)?;
                continue;
            }
            at = self.uninit(at, offsets[i].saturating_sub(from));
            at = self.ty(at, fields[i], depth + 1)?;
            from = offsets[i] + n;
        }
        Ok(self.uninit(at, size.saturating_sub(from)))
    }

    fn adt(&mut self, at: usize, t: Ty, d: DefId, args: &[Ty], depth: u32) -> Result<usize, No> {
        let tcx = self.cx.tcx;
        let Some(adt) = tcx.adts.get(&d) else { return Err(No::Unknown) };
        let params = tcx.all_params(d);
        if params.len() != args.len() {
            return Err(No::Unknown);
        }
        self.named = true;
        // A field of a type that does not exist.
        if adt.variants.iter().flat_map(|v| &v.fields).any(|f| tcx.has_error(f.ty)) {
            return Err(No::Undefined);
        }
        let layout = self.cx.layout_of(t).map_err(|_| No::Unknown)?;
        // Larger than any object may be.
        if layout.size > i64::MAX as u64 {
            return Err(No::Undefined);
        }
        if layout.size > MOST {
            return Err(No::Unknown);
        }
        let (c, transparent, int) = self.cx.repr_kind(d);
        // No bytes, so nothing to define.
        if layout.size == 0 && int.is_none() {
            return Ok(at);
        }
        let types = |v: &crate::ty::VariantDef| -> Vec<Ty> { v.fields.iter().map(|f| subst(tcx, f.ty, &params, args)).collect() };
        match adt.kind {
            AdtKind::Struct => {
                if !c && !transparent {
                    return Err(No::Undefined);
                }
                let f = types(&adt.variants[0]);
                let offsets: Vec<u64> = (0..f.len()).map(|i| layout.offset(i)).collect();
                self.fields(at, &f, &offsets, 0, layout.size, depth)
            }
            AdtKind::Union => {
                // (Every field at offset 0: no order for `repr(Rust)` to leave open.)
                let end = self.graph.node();
                for ty in types(&adt.variants[0]) {
                    let n = self.size(ty)?;
                    let after = self.ty(at, ty, depth + 1)?;
                    let after = self.uninit(after, layout.size.saturating_sub(n));
                    self.graph.edges[after].push((Edge::Free, end));
                }
                Ok(end)
            }
            AdtKind::Enum => {
                if adt.variants.is_empty() {
                    return Ok(self.graph.node());
                }
                // An enum none of whose variants can be made has no value to lay out.
                if adt.variants.iter().all(|v| types(v).iter().any(|&x| self.cx.layout_of(x).is_ok_and(|l| l.is_uninhabited()))) {
                    return Ok(self.graph.node());
                }
                // (One with no fields at all is its tag, whatever it is declared.)
                let fieldless = adt.variants.iter().all(|v| v.fields.is_empty() || types(v).iter().any(|&x| self.cx.layout_of(x).is_ok_and(|l| l.is_uninhabited())));
                // (Or one the layout tells by a niche: which of its values say which variant is then known.)
                let niche_told = matches!(&layout.variants, Variants::Multiple { encoding: crate::layout::TagEncoding::Niche { .. }, .. });
                if !c && int.is_none() && !fieldless && !niche_told {
                    return Err(No::Undefined);
                }
                let discriminants = self.cx.discriminants(d).map_err(|_| No::Unknown)?;
                let tag = match &layout.variants {
                    Variants::Multiple { tag, .. } => tag.size(self.cx.target.ptr_size),
                    Variants::Single { .. } => int.unwrap_or(4),
                };
                let end = self.graph.node();
                for (i, v) in adt.variants.iter().enumerate() {
                    let own = match &layout.variants {
                        Variants::Multiple { variants, .. } => &variants[i],
                        Variants::Single { .. } => &*layout,
                    };
                    let f = types(v);
                    // (A variant never made has no offsets to go by.)
                    if f.iter().any(|&x| self.cx.layout_of(x).is_ok_and(|l| l.is_uninhabited())) {
                        continue;
                    }
                    let after = if let Variants::Multiple { encoding: crate::layout::TagEncoding::Niche { untagged, first, start, .. }, tag: tg, tag_offset, .. } = &layout.variants {
                        let offsets: Vec<u64> = (0..f.len()).map(|j| own.offset(j)).collect();
                        if i as u32 == *untagged {
                            self.fields(at, &f, &offsets, 0, layout.size, depth)?
                        } else {
                            // (The tag's bytes say the variant: the niche value for it.)
                            let size = tg.size(self.cx.target.ptr_size);
                            let mask = if size >= 16 { u128::MAX } else { (1u128 << (8 * size)) - 1 };
                            let value = start.wrapping_add((i as u128).wrapping_sub(*first as u128)) & mask;
                            let padded = self.uninit(at, *tag_offset);
                            let told = self.exactly(padded, value, size);
                            self.fields(told, &f, &offsets, tag_offset + size, layout.size, depth)?
                        }
                    } else {
                        let offsets: Vec<u64> = (0..f.len()).map(|j| own.offset(j).max(tag)).collect();
                        let after = self.exactly(at, discriminants[i] as u128, tag);
                        self.fields(after, &f, &offsets, tag, layout.size, depth)?
                    };
                    self.graph.edges[after].push((Edge::Free, end));
                }
                Ok(end)
            }
        }
    }
}

struct Check<'c, 'a, 's> {
    cx: &'c LayoutCx<'a, 's>,
    assume: Assume,
    /// Pairs of types being judged through references, taken to hold.
    pending: FastSet<(Ty, Ty)>,
}

impl Check<'_, '_, '_> {
    fn build(&self, t: Ty) -> Result<(Graph, bool), No> {
        let mut b = Builder { cx: self.cx, graph: Graph::default(), named: false };
        let start = b.graph.node();
        b.graph.end = b.ty(start, t, 0)?;
        b.graph.prune();
        Ok((b.graph, b.named))
    }

    /// Whether `dst` is transmutable from `src`; `None`: not known.
    fn holds(&mut self, src: Ty, dst: Ty) -> Option<bool> {
        if !self.pending.insert((src, dst)) {
            return Some(true);
        }
        // The same type, but for its lifetimes (which a type here has none of): what the lifetimes assumption is for.
        if src == dst && self.assume.lifetimes {
            self.pending.remove(&(src, dst));
            return Some(true);
        }
        let result = match (self.build(src), self.build(dst)) {
            (Err(No::Unknown), _) | (_, Err(No::Unknown)) => None,
            (Err(No::Undefined), _) | (_, Err(No::Undefined)) => Some(false),
            (Ok((s, _)), Ok((d, named))) => {
                if s.edges[0].is_empty() && s.end != 0 {
                    // No value of `src` to be wrong about.
                    Some(true)
                } else if named && !self.assume.safety || d.edges[0].is_empty() && d.end != 0 {
                    Some(false)
                } else {
                    self.follow(&s, &d, 0, d.closure(vec![0]), &mut FastMap::default())
                }
            }
        };
        self.pending.remove(&(src, dst));
        result
    }

    /// Whether what `s` may still read from node `at` can be followed in
    /// `d`, now at any of `to`.
    fn follow(&mut self, s: &Graph, d: &Graph, at: usize, to: Vec<usize>, seen: &mut FastMap<(usize, Vec<usize>), Option<bool>>) -> Option<bool> {
        // All of `d` is filled: what is left of `src` is dropped.
        if to.contains(&d.end) {
            return Some(true);
        }
        if at == s.end {
            // What is left of `dst` may be left uninitialised.
            let mut to = to;
            let mut passed = FastSet::default();
            while passed.insert(to.clone()) {
                let next: Vec<usize> = to.iter().flat_map(|&n| d.edges[n].iter()).filter(|x| matches!(x.0, Edge::Uninit)).map(|x| x.1).collect();
                to = d.closure(next);
                if to.contains(&d.end) {
                    return Some(true);
                }
            }
            return Some(false);
        }
        if let Some(&r) = seen.get(&(at, to.clone())) {
            return r;
        }
        let any = self.assume.validity;
        // The ways on, and where each leaves `d`.
        let mut ways: Vec<(usize, Option<Vec<usize>>)> = Vec::new();
        let mut unknown = false;
        for &(e, next) in &s.edges[at] {
            let step = |keep: &mut dyn FnMut(Edge) -> bool| -> Option<Vec<usize>> {
                let found: Vec<usize> = to.iter().flat_map(|&n| d.edges[n].iter()).filter(|x| keep(x.0)).map(|x| x.1).collect();
                (!found.is_empty()).then(|| d.closure(found))
            };
            match e {
                Edge::Free => ways.push((next, Some(to.clone()))),
                // (With validity assumed, a padding byte may hold any value: that of a byte of `d`.)
                Edge::Uninit => ways.push((next, step(&mut |x| matches!(x, Edge::Uninit) || any && matches!(x, Edge::Byte(_))))),
                Edge::Byte(set) => {
                    let mut targets: Vec<Option<Vec<usize>>> = Vec::new();
                    for b in 0..=255u8 {
                        let has = |s: &Bytes| s[b as usize / 64] >> (b % 64) & 1 == 1;
                        if has(&set) {
                            let t = step(&mut |x| matches!(x, Edge::Uninit) || matches!(x, Edge::Byte(y) if has(&y)));
                            if !targets.contains(&t) {
                                targets.push(t);
                            }
                        }
                    }
                    ways.extend(targets.into_iter().map(|t| (next, t)));
                }
                Edge::Ref(m, x) => {
                    let mut found = Vec::new();
                    for &n in &to {
                        for &(edge, after) in &d.edges[n] {
                            if let Edge::Ref(dm, y) = edge {
                                match self.reference(m, x, dm, y) {
                                    Some(true) => found.push(after),
                                    Some(false) => {}
                                    None => unknown = true,
                                }
                            }
                        }
                    }
                    ways.push((next, (!found.is_empty()).then(|| d.closure(found))));
                }
            }
        }
        let mut result = Some(!any);
        for (next, to) in ways {
            let r = match to {
                Some(to) => self.follow(s, d, next, to, seen),
                None if unknown => None,
                None => Some(false),
            };
            match r {
                // One way is enough, or one way fails.
                Some(x) if x == any => {
                    result = Some(any);
                    break;
                }
                None => result = None,
                _ => {}
            }
        }
        seen.insert((at, to), result);
        result
    }

    /// Whether a reference of mutability `m` to `src` may become one of
    /// `dm` to `dst`.
    fn reference(&mut self, m: Mutbl, src: Ty, dm: Mutbl, dst: Ty) -> Option<bool> {
        if dm == Mutbl::Mut && m == Mutbl::Not {
            return Some(false);
        }
        let (s, d) = (self.cx.layout_of(src).ok()?, self.cx.layout_of(dst).ok()?);
        if d.size > s.size || d.align > s.align && !self.assume.alignment {
            return Some(false);
        }
        // A shared reference to what can change under it.
        if m == Mutbl::Not && self.has_cell(src, 0) || dm == Mutbl::Not && self.has_cell(dst, 0) {
            return Some(false);
        }
        match self.holds(src, dst)? {
            // What is written through `&mut` is read as `src`.
            true if dm == Mutbl::Mut => self.holds(dst, src),
            r => Some(r),
        }
    }

    fn has_cell(&self, t: Ty, depth: u32) -> bool {
        let tcx = self.cx.tcx;
        match tcx.kind(t) {
            TyKind::Array(x, _) => self.has_cell(x, depth + 1),
            TyKind::Tuple(l) => tcx.tys(l).into_iter().any(|x| self.has_cell(x, depth + 1)),
            TyKind::Adt(d, l) if depth < 8 => {
                if tcx.lang.get("unsafe_cell") == Some(&d) {
                    return true;
                }
                let params = tcx.all_params(d);
                let args = tcx.tys(l);
                params.len() == args.len()
                    && tcx.adts.get(&d).is_some_and(|a| a.variants.iter().flat_map(|v| &v.fields).any(|f| self.has_cell(subst(tcx, f.ty, &params, &args), depth + 1)))
            }
            _ => false,
        }
    }
}

impl FnCtxt<'_, '_> {
    /// Whether `dst: TransmuteFrom<src, assume>` is certainly not so.
    pub(super) fn transmute_fails(&mut self, dst: Ty, args: &[Ty]) -> bool {
        let tcx = self.tcx;
        let [src, assume] = args else { return false };
        // (A `where` clause may give it.)
        let tr = tcx.lang.get("transmute_trait");
        if self.env_preds.iter().any(|p| matches!(p, Pred::Trait(_, r) if Some(&r.def) == tr)) {
            return false;
        }
        let generic = |t: Ty| matches!(tcx.kind(t), TyKind::Param(_) | TyKind::Projection(..));
        let assume = match self.assumed_of(*assume) {
            Some(a) => a,
            None if generic(dst) || generic(*src) => return true,
            None => return false,
        };
        let cx = LayoutCx::new(tcx, self.r, self.env.crates, self.index, TargetData::default());
        Check { cx: &cx, assume, pending: FastSet::default() }.holds(*src, dst) == Some(false)
    }

    /// The `Assume` written: read from its constants' names and fields.
    fn assumed_of(&self, t: Ty) -> Option<Assume> {
        let TyKind::ConstArg(c) = self.tcx.kind(t) else { return None };
        let Const::Expr(k, f, n) = self.tcx.const_of(c) else { return None };
        let text: String = self.env.ast(k, f).text(n).chars().filter(|c| !c.is_whitespace()).collect();
        if !text.contains("Assume") {
            return None;
        }
        let has = |constant: &str, field: &str| text.contains(&format!("Assume::{constant}")) || text.contains(&format!("{field}:true"));
        Some(Assume { alignment: has("ALIGNMENT", "alignment"), safety: has("SAFETY", "safety"), validity: has("VALIDITY", "validity"), lifetimes: has("LIFETIMES", "lifetimes") })
    }
}
