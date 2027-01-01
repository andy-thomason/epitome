//! Whether the value a constant ends with is valid for its type: a `bool`
//! that is 0 or 1, a `char` in range, an enum with a tag it has, a
//! reference that is neither null nor dangling nor misaligned, a value of
//! the never type, a scalar inside its valid range (`NonNull`, pattern
//! types). Memory the run left uninitialised is not told from zeros.

use super::image::{Alloc, Image, Ref};
use crate::layout::{Abi, Fields, LayoutCx, Prim, TagEncoding, Variants};
use crate::ty::{AdtKind, Ty, TyKind};

fn pl_sized(lcx: &LayoutCx, x: Ty) -> bool {
    lcx.layout_of(x).ok().is_none_or(|l| l.is_sized())
}

/// `locals`: the initialiser has `let`s of its own, so a reference to stack
/// memory that has gone is to one of them (and not a temporary the
/// compiler keeps for as long as the constant lives).
pub(crate) fn validate(lcx: &LayoutCx, img: &Image, t: Ty, locals: bool) -> Option<String> {
    V { lcx, img, locals }.check(0, 0, t, 0)
}

struct V<'c, 'a, 's> {
    lcx: &'c LayoutCx<'a, 's>,
    img: &'c Image,
    locals: bool,
}

/// An address stored within `size` bytes of `off`.
fn has_ptr(a: &Alloc, off: u64, size: u64) -> bool {
    a.ptrs.iter().any(|q| q.0 < off + size && q.0 + 8 > off)
}

/// Some of `size` bytes at `off` were never written.
fn uninit(a: &Alloc, off: u64, size: u64) -> bool {
    a.init.get(off as usize..(off + size) as usize).is_some_and(|f| f.iter().any(|&b| !b))
}

const NOUNINIT: &str = "constructing invalid value: encountered uninitialized memory, but expected an integer";
const NOINT: &str = "unable to turn pointer into integer";

fn read(a: &Alloc, off: u64, size: u64) -> Option<u128> {
    let b = a.bytes.get(off as usize..(off + size) as usize)?;
    Some(b.iter().rev().fold(0u128, |v, &x| v << 8 | x as u128))
}

impl V<'_, '_, '_> {
    fn ptr(&self) -> u64 {
        self.lcx.ptr_bits() as u64 / 8
    }

    fn check(&self, al: usize, off: u64, t: Ty, depth: u32) -> Option<String> {
        let tcx = self.lcx.tcx;
        let l = self.lcx.layout_of(t).ok()?;
        let a = self.img.allocs.get(al)?;
        if l.is_uninhabited() {
            return Some("constructing invalid value: encountered a value of an uninhabited type".into());
        }
        if depth > 6 {
            return None;
        }
        match tcx.kind(t) {
            TyKind::Int(_) | TyKind::Uint(_) | TyKind::Float(_) => {
                if uninit(a, off, l.size) {
                    return Some(NOUNINIT.into());
                }
                has_ptr(a, off, l.size).then(|| NOINT.into())
            }
            TyKind::Bool => {
                if uninit(a, off, 1) {
                    return Some(NOUNINIT.into());
                }
                if has_ptr(a, off, 1) {
                    return Some(NOINT.into());
                }
                let v = read(a, off, 1)?;
                (v > 1).then(|| format!("constructing invalid value: encountered {v:#x}, but expected a boolean"))
            }
            TyKind::Char => {
                if uninit(a, off, 4) {
                    return Some(NOUNINIT.into());
                }
                if has_ptr(a, off, 4) {
                    return Some(NOINT.into());
                }
                let v = read(a, off, 4)?;
                (v > 0x10FFFF || (0xD800..0xE000).contains(&v)).then(|| format!("constructing invalid value: encountered {v:#x}, but expected a valid unicode scalar value"))
            }
            TyKind::Ref(_, x) => {
                let p = self.ptr();
                if uninit(a, off, p) {
                    return Some(NOUNINIT.into());
                }
                // A struct whose tail is an `extern type` has no known offset for it.
                if let TyKind::Adt(d, _) = tcx.kind(x)
                    && let Some(adt) = tcx.adts.get(&d)
                    && adt.kind == AdtKind::Struct
                    && adt.variants.first().is_some_and(|v| v.fields.iter().enumerate().any(|(j, f)| matches!(tcx.kind(f.ty), TyKind::Foreign(_)) && v.fields[..j].iter().any(|e| self.lcx.layout_of(e.ty).ok().is_some_and(|l| l.size > 0))))
                {
                    return Some("`extern type` field does not have a known offset".into());
                }
                if !pl_sized(self.lcx, x) {
                    if let Some(m) = self.meta(a, off + p, x) {
                        return Some(m);
                    }
                }
                let ptr_at = a.ptrs.iter().find(|q| q.0 == off);
                let pl = self.lcx.layout_of(x).ok();
                let (size, align) = pl.as_ref().map_or((0, 1), |p| (p.size, p.align));
                let sized = pl.as_ref().is_none_or(|p| p.is_sized());
                match ptr_at {
                    None if a.tid.iter().any(|&o| o <= off && off < o + 16) => {
                        return Some("constructing invalid value: encountered a maybe-null reference".into());
                    }
                    None => {
                        let v = read(a, off, p)?;
                        if v == 0 {
                            return Some("constructing invalid value: encountered a null reference".into());
                        }
                        let (need, elem_dead) = if sized {
                            (size, false)
                        } else {
                            match tcx.kind(self.unsized_tail(x)) {
                                TyKind::Slice(e) => {
                                    let el = self.lcx.layout_of(e).ok()?;
                                    let n = read(a, off + p, p)?;
                                    ((n as u64).saturating_mul(el.size), el.is_uninhabited() && n > 0)
                                }
                                TyKind::Str => (read(a, off + p, p)? as u64, false),
                                _ => (1, false),
                            }
                        };
                        if elem_dead || (sized && pl.as_ref().is_some_and(|l| l.is_uninhabited())) {
                            return Some("constructing invalid value: encountered a reference to an uninhabited type".into());
                        }
                        if need == 0 {
                            return (v % align as u128 != 0).then(|| "constructing invalid value: encountered an unaligned reference".into());
                        }
                        Some("constructing invalid value: encountered a dangling reference".into())
                    }
                    Some((_, to, add)) => {
                        let Ref::Alloc(i) = to else { return None };
                        let target = self.img.allocs.get(*i)?;
                        // (A temporary that holds an address is one the compiler promotes: `&&STATIC`.)
                        if target.dead && self.locals && target.ptrs.is_empty() {
                            return Some("constructing invalid value: encountered a dangling reference (use-after-free)".into());
                        }
                        let add = *add;
                        if add < 0 {
                            return None;
                        }
                        let add = add as u64;
                        let avail = (target.bytes.len() as u64).saturating_sub(add);
                        let need = if sized {
                            size
                        } else {
                            match tcx.kind(self.unsized_tail(x)) {
                                TyKind::Slice(e) => (read(a, off + p, p)? as u64).saturating_mul(self.lcx.layout_of(e).ok()?.size),
                                TyKind::Str => read(a, off + p, p)? as u64,
                                _ => 0,
                            }
                        };
                        if !sized && need > i64::MAX as u64 {
                            return Some("constructing invalid value: encountered invalid reference metadata: slice is bigger than largest supported object".into());
                        }
                        if add > target.bytes.len() as u64 || need > avail {
                            return Some("constructing invalid value: encountered a dangling reference (going beyond the bounds of its allocation)".into());
                        }
                        // Aligned for what it holds, as far as the block's alignment says.
                        if target.align != 0 && sized && align > 1 {
                            let eff = if add == 0 { target.align } else { target.align.min(1u64 << add.trailing_zeros()) };
                            if eff < align {
                                return Some("constructing invalid value: encountered an unaligned reference".into());
                            }
                        }
                        if sized {
                            return self.check(*i, add, x, depth + 1);
                        }
                        let n = read(a, off + p, p)? as u64;
                        self.check_unsized(*i, add, x, n, depth + 1)
                    }
                }
            }
            TyKind::FnPtr(_) => {
                if uninit(a, off, self.ptr()) {
                    return Some(NOUNINIT.into());
                }
                match a.ptrs.iter().find(|q| q.0 == off) {
                    Some((_, Ref::Alloc(_), _)) => Some("constructing invalid value: encountered a data pointer, but expected a function pointer".into()),
                    Some(_) => None,
                    None => Some("constructing invalid value: encountered a dangling or null function pointer".into()),
                }
            }
            TyKind::Ptr(_, x) => {
                let p = self.ptr();
                if uninit(a, off, p) {
                    return Some(NOUNINIT.into());
                }
                if has_ptr(a, off, p) && false {
                    return None;
                }
                if self.lcx.layout_of(x).ok().is_some_and(|l| !l.is_sized()) { self.meta(a, off + p, x) } else { None }
            }
            TyKind::Tuple(ts) => {
                for (i, e) in tcx.tys(ts).into_iter().enumerate() {
                    if let Some(m) = self.check(al, off + l.offset(i), e, depth + 1) {
                        return Some(m);
                    }
                }
                None
            }
            TyKind::Array(e, _) => {
                let Fields::Array { stride, count } = l.fields else { return None };
                for k in 0..count.min(64) {
                    if let Some(m) = self.check(al, off.wrapping_add(k.wrapping_mul(stride)), e, depth + 1) {
                        return Some(m);
                    }
                }
                None
            }
            TyKind::Pat(_, _, hi) => {
                // An exclusive end at the type's minimum: `1..0` (see `pattern_range`).
                if let crate::ty::Const::Value(h) = tcx.const_of(hi)
                    && h > u64::MAX as u128
                {
                    return Some("exclusive range end at minimum value of type".into());
                }
                self.range(a, off, &l)
            }
            TyKind::Adt(d, args) => {
                // A box is a reference to what it holds.
                if tcx.lang.get("owned_box") == Some(&d) {
                    let inner = *tcx.tys(args).first()?;
                    let r = tcx.mk(TyKind::Ref(crate::ty::Mutbl::Not, inner));
                    return self.check(al, off, r, depth);
                }
                if matches!(self.lcx.r.defs[d.0 as usize].name, "MaybeDangling" | "MaybeUninit") {
                    return None;
                }
                let adt = tcx.adts.get(&d)?;
                let params = tcx.all_params(d);
                let args: Vec<Ty> = tcx.tys(args).into_iter().collect();
                let field = |v: usize, j: usize| crate::ty::collect::subst(tcx, adt.variants[v].fields[j].ty, &params, &args);
                match adt.kind {
                    AdtKind::Union => None,
                    AdtKind::Struct => {
                        if let Some(m) = self.range(a, off, &l) {
                            return Some(m);
                        }
                        for j in 0..adt.variants[0].fields.len() {
                            if let Some(m) = self.check(al, off + l.offset(j), field(0, j), depth + 1) {
                                return Some(m);
                            }
                        }
                        None
                    }
                    AdtKind::Enum => match &l.variants {
                        Variants::Single { index } => {
                            let v = *index as usize;
                            // A fieldless enum of one variant with a `repr`: its tag.
                            if adt.variants.len() == 1 && adt.variants[0].fields.is_empty() && (1..=16).contains(&l.size) {
                                if has_ptr(a, off, l.size) {
                                    return Some(NOINT.into());
                                }
                                let raw = read(a, off, l.size)?;
                                let mask = if l.size >= 16 { u128::MAX } else { (1u128 << (l.size * 8)) - 1 };
                                let d = *self.lcx.discriminants(d).ok()?.first()?;
                                if d as u128 & mask != raw {
                                    return Some(format!("constructing invalid value: encountered {raw:#x}, but expected a valid enum tag"));
                                }
                            }
                            for j in 0..adt.variants.get(v)?.fields.len() {
                                if let Some(m) = self.check(al, off + l.offset(j), field(v, j), depth + 1) {
                                    return Some(m);
                                }
                            }
                            None
                        }
                        Variants::Multiple { tag, tag_offset, encoding, discriminants, variants } => {
                            let size = tag.size(self.ptr());
                            if uninit(a, off + tag_offset, size) {
                                return Some(NOUNINIT.into());
                            }
                            if has_ptr(a, off + tag_offset, size) {
                                // (A niche that holds a pointer: the variant with the data.)
                                let TagEncoding::Niche { untagged, .. } = encoding else { return Some(NOINT.into()) };
                                let (v, vl) = (*untagged as usize, variants.get(*untagged as usize)?);
                                for j in 0..adt.variants.get(v)?.fields.len() {
                                    if let Some(m) = self.check(al, off + vl.offset(j), field(v, j), depth + 1) {
                                        return Some(m);
                                    }
                                }
                                return None;
                            }
                            let raw = read(a, off + tag_offset, size)?;
                            let mask = if size >= 16 { u128::MAX } else { (1u128 << (size * 8)) - 1 };
                            let v = match encoding {
                                TagEncoding::Direct => discriminants.iter().position(|&d| d as u128 & mask == raw),
                                TagEncoding::Niche { untagged, first, last, start } => {
                                    let rel = raw.wrapping_sub(*start) & mask;
                                    if rel <= (*last - *first) as u128 { None } else { Some(*untagged as usize) }
                                }
                            };
                            if matches!(encoding, TagEncoding::Direct) && v.is_none() {
                                return Some(format!("constructing invalid value: encountered {raw:#x}, but expected a valid enum tag"));
                            }
                            let v = v?;
                            let vl = variants.get(v)?;
                            for j in 0..adt.variants.get(v)?.fields.len() {
                                if let Some(m) = self.check(al, off + vl.offset(j), field(v, j), depth + 1) {
                                    return Some(m);
                                }
                            }
                            None
                        }
                    },
                }
            }
            _ => None,
        }
    }

    /// What a struct ending in an unsized field ends in: a slice, `str`
    /// or trait object (or `x` itself).
    fn unsized_tail(&self, mut x: Ty) -> Ty {
        let tcx = self.lcx.tcx;
        for _ in 0..8 {
            let TyKind::Adt(d, args) = tcx.kind(x) else { break };
            let Some(adt) = tcx.adts.get(&d) else { break };
            if adt.kind != AdtKind::Struct {
                break;
            }
            let Some(f) = adt.variants[0].fields.last() else { break };
            let params = tcx.all_params(d);
            let args: Vec<Ty> = tcx.tys(args).into_iter().collect();
            x = crate::ty::collect::subst(tcx, f.ty, &params, &args);
        }
        x
    }

    /// The contents of an unsized value `n` long (of its tail) at `off` of
    /// allocation `al`.
    fn check_unsized(&self, al: usize, off: u64, x: Ty, n: u64, depth: u32) -> Option<String> {
        let tcx = self.lcx.tcx;
        let a = self.img.allocs.get(al)?;
        match tcx.kind(x) {
            TyKind::Slice(e) => {
                let stride = self.lcx.layout_of(e).ok()?.size;
                for k in 0..n.min(64) {
                    if let Some(m) = self.check(al, off.wrapping_add(k.wrapping_mul(stride)), e, depth) {
                        return Some(m);
                    }
                }
                None
            }
            TyKind::Str => (0..n.min(64)).any(|k| uninit(a, off + k, 1)).then(|| NOUNINIT.into()),
            TyKind::Adt(d, args) => {
                let adt = tcx.adts.get(&d)?;
                if adt.kind != AdtKind::Struct {
                    return None;
                }
                let l = self.lcx.layout_of(x).ok()?;
                let params = tcx.all_params(d);
                let args: Vec<Ty> = tcx.tys(args).into_iter().collect();
                let fields = &adt.variants[0].fields;
                for (j, f) in fields.iter().enumerate() {
                    let t = crate::ty::collect::subst(tcx, f.ty, &params, &args);
                    let at = off + l.offset(j);
                    let m = if j + 1 == fields.len() { self.check_unsized(al, at, t, n, depth) } else { self.check(al, at, t, depth) };
                    if m.is_some() {
                        return m;
                    }
                }
                None
            }
            _ => None,
        }
    }

    /// The length or vtable half of a pointer to something unsized.
    fn meta(&self, a: &Alloc, off: u64, x: Ty) -> Option<String> {
        let x = self.unsized_tail(x);
        let p = self.ptr();
        if uninit(a, off, p) {
            return Some(NOUNINIT.into());
        }
        let at = a.ptrs.iter().find(|q| q.0 == off);
        match self.lcx.tcx.kind(x) {
            TyKind::Dyn(_) => match at {
                None => Some("constructing invalid value: encountered something that is not a vtable pointer, but expected a vtable pointer".into()),
                // A block of the image that is not one of the compiler's vtables.
                Some((_, Ref::Alloc(i), add)) => {
                    let vt = self.img.allocs.get(*i)?;
                    let add = *add as u64;
                    let bad = || Some("constructing invalid value: encountered a pointer that is not a vtable pointer, but expected a vtable pointer".to_string());
                    if (vt.bytes.len() as u64) < add + 3 * p {
                        return bad();
                    }
                    None
                }
                _ => None,
            },
            TyKind::Slice(_) | TyKind::Str => at.map(|_| NOINT.into()),
            _ => None,
        }
    }

    /// A scalar value outside the range its layout allows.
    fn range(&self, a: &Alloc, off: u64, l: &crate::layout::Layout) -> Option<String> {
        let Abi::Scalar(s) = l.abi else { return None };
        if matches!(s.prim, Prim::Float { .. }) || s.available(self.ptr()) == 0 {
            return None;
        }
        if matches!(s.prim, Prim::Pointer) && a.ptrs.iter().any(|q| q.0 == off) {
            return None;
        }
        if s.available(self.ptr()) == 0 {
            return None;
        }
        if uninit(a, off, s.size(self.ptr())) {
            return Some(NOUNINIT.into());
        }
        if has_ptr(a, off, s.size(self.ptr())) {
            return Some(NOINT.into());
        }
        let v = read(a, off, s.size(self.ptr()))?;
        let ok = if s.start <= s.end { (s.start..=s.end).contains(&v) } else { v >= s.start || v <= s.end };
        (!ok).then(|| format!("constructing invalid value: encountered {v:#x}, but expected a value in the valid range"))
    }
}
