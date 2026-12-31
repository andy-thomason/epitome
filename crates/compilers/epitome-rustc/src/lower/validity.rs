//! Whether the value a constant ends with is valid for its type: a `bool`
//! that is 0 or 1, a `char` in range, an enum with a tag it has, a
//! reference that is neither null nor dangling nor misaligned, a value of
//! the never type, a scalar inside its valid range (`NonNull`, pattern
//! types). Memory the run left uninitialised is not told from zeros.

use super::image::{Alloc, Image, Ref};
use crate::layout::{Abi, Fields, LayoutCx, Prim, TagEncoding, Variants};
use crate::ty::{AdtKind, Ty, TyKind};

pub(crate) fn validate(lcx: &LayoutCx, img: &Image, t: Ty) -> Option<String> {
    V { lcx, img }.check(0, 0, t, 0)
}

struct V<'c, 'a, 's> {
    lcx: &'c LayoutCx<'a, 's>,
    img: &'c Image,
}

/// An address stored within `size` bytes of `off`.
fn has_ptr(a: &Alloc, off: u64, size: u64) -> bool {
    a.ptrs.iter().any(|q| q.0 < off + size && q.0 + 8 > off)
}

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
            TyKind::Int(_) | TyKind::Uint(_) | TyKind::Float(_) => has_ptr(a, off, l.size).then(|| NOINT.into()),
            TyKind::Bool => {
                if has_ptr(a, off, 1) {
                    return Some(NOINT.into());
                }
                let v = read(a, off, 1)?;
                (v > 1).then(|| format!("constructing invalid value: encountered {v:#x}, but expected a boolean"))
            }
            TyKind::Char => {
                if has_ptr(a, off, 4) {
                    return Some(NOINT.into());
                }
                let v = read(a, off, 4)?;
                (v > 0x10FFFF || (0xD800..0xE000).contains(&v)).then(|| format!("constructing invalid value: encountered {v:#x}, but expected a valid unicode scalar value"))
            }
            TyKind::Ref(_, x) => {
                let p = self.ptr();
                let ptr_at = a.ptrs.iter().find(|q| q.0 == off);
                let pl = self.lcx.layout_of(x).ok();
                let (size, align) = pl.as_ref().map_or((0, 1), |p| (p.size, p.align));
                let sized = pl.as_ref().is_none_or(|p| p.is_sized());
                match ptr_at {
                    None => {
                        let v = read(a, off, p)?;
                        if v == 0 {
                            return Some("constructing invalid value: encountered a null reference".into());
                        }
                        if sized && size == 0 {
                            return (v % align as u128 != 0).then(|| "constructing invalid value: encountered an unaligned reference".into());
                        }
                        Some("constructing invalid value: encountered a dangling reference".into())
                    }
                    Some((_, to, add)) => {
                        let Ref::Alloc(i) = to else { return None };
                        let target = self.img.allocs.get(*i)?;
                        let add = *add;
                        if add < 0 {
                            return None;
                        }
                        let add = add as u64;
                        let avail = (target.bytes.len() as u64).saturating_sub(add);
                        let need = if sized {
                            size
                        } else {
                            match tcx.kind(x) {
                                TyKind::Slice(e) => (read(a, off + p, p)? as u64).saturating_mul(self.lcx.layout_of(e).ok()?.size),
                                TyKind::Str => read(a, off + p, p)? as u64,
                                _ => 0,
                            }
                        };
                        if add > target.bytes.len() as u64 || need > avail {
                            return Some("constructing invalid value: encountered a dangling reference (going beyond the bounds of its allocation)".into());
                        }
                        if sized {
                            return self.check(*i, add, x, depth + 1);
                        }
                        if let TyKind::Slice(e) = tcx.kind(x) {
                            let n = read(a, off + p, p)? as u64;
                            let stride = self.lcx.layout_of(e).ok()?.size;
                            for k in 0..n.min(64) {
                                if let Some(m) = self.check(*i, add.wrapping_add(k.wrapping_mul(stride)), e, depth + 1) {
                                    return Some(m);
                                }
                            }
                        }
                        None
                    }
                }
            }
            TyKind::FnPtr(_) => {
                (a.ptrs.iter().all(|q| q.0 != off) && read(a, off, self.ptr())? == 0).then(|| "constructing invalid value: encountered a null function pointer".into())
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
            TyKind::Pat(..) => self.range(a, off, &l),
            TyKind::Adt(d, args) => {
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
                            if has_ptr(a, off + tag_offset, size) {
                                return Some(NOINT.into());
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
        if has_ptr(a, off, s.size(self.ptr())) {
            return Some(NOINT.into());
        }
        let v = read(a, off, s.size(self.ptr()))?;
        let ok = if s.start <= s.end { (s.start..=s.end).contains(&v) } else { v >= s.start || v <= s.end };
        (!ok).then(|| format!("constructing invalid value: encountered {v:#x}, but expected a value in the valid range"))
    }
}
