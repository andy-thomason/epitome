//! `core::mem::type_info`: what a `TypeId` says of its type.
//!
//! A `TypeId` is a hash of the type (`type_id`, in `intrinsic.rs`), and every
//! type a program takes one of is noted as it is lowered (`note`). If the
//! program calls `type_of`, `define` makes, once everything is lowered, a
//! constant `Type` for each noted type (and for each type that those name:
//! a field's, an element's), with the layouts of `core`'s own `Type`,
//! `TypeKind`, `Field` and the rest, and a function `epitome.type_of` that
//! copies out the one for an id. The values are made only if `type_of` is
//! called, and only once each.
//!
//! A value is described as a `V` and written by the layout of the Rust type
//! it is a value of, so what `core` calls its fields is all it has to be
//! told: no layout is known here but the one that `core`'s definitions give.

use super::Cx;
use crate::layout::{TagEncoding, Variants};
use crate::ty::{AdtKind, Ty, TyKind};
use epitome_ir::module::{Constant, ConstKind, GlobalId, Linkage, Module, Value};
use std::sync::atomic::Ordering;

/// A value to write: of a struct (by field name), of an enum's variant
/// (by name, its fields in order), or of the plain kinds.
pub(super) enum V {
    Int(u128),
    /// A `TypeId`: 128 bits.
    TypeId(u128),
    Str(String),
    /// `&'static [T]`: its elements.
    Slice(Vec<V>),
    Struct(Vec<(&'static str, V)>),
    Variant(&'static str, Vec<V>),
}

/// The noted types, by their ids.
pub(super) fn note(cx: &Cx, t: Ty, hash: u128) {
    cx.typeids.lock().unwrap().insert(hash, t);
}

/// The id of `t`.
fn id_of(cx: &Cx, t: Ty) -> u128 {
    let mut key = String::new();
    cx.type_key(t, &mut key);
    let h = super::intrinsic::fnv128(key.as_bytes());
    note(cx, t, h);
    h
}

/// Bytes with the addresses of globals in them.
struct Img {
    bytes: Vec<u8>,
    relocs: Vec<(usize, GlobalId)>,
}

struct Maker<'a, 'c, 's> {
    cx: &'a Cx<'c, 's>,
    m: &'a mut Module,
    count: usize,
}

impl<'a, 'c, 's> Maker<'a, 'c, 's> {
    fn ptr(&self) -> usize {
        self.cx.lcx.target.ptr_size as usize
    }

    fn put(&self, img: &mut Img, at: usize, value: u128, size: usize) {
        for k in 0..size.min(16) {
            // (A value outside its image, of a type with no layout: nothing.)
            if let Some(b) = img.bytes.get_mut(at + k) {
                *b = (value >> (8 * k)) as u8;
            }
        }
    }

    /// A global holding `img`, as a packed struct of runs of bytes and
    /// addresses.
    fn global(&mut self, mut img: Img, align: u64, name: &str) -> GlobalId {
        let ps = self.ptr();
        img.relocs.sort();
        let (i8t, ptr) = (self.m.types.int(8), self.m.types.ptr(0));
        let mut fields = Vec::new();
        let mut parts = Vec::new();
        let mut at = 0;
        let mut run = |m: &mut Module, from: usize, to: usize, fields: &mut Vec<_>, parts: &mut Vec<_>, bytes: &[u8]| {
            if to > from {
                let ty = m.types.array((to - from) as u64, i8t);
                let c = m.consts.intern(Constant { ty, kind: ConstKind::Bytes(bytes[from..to].to_vec()) });
                fields.push(ty);
                parts.push(c);
            }
        };
        for &(off, g) in &img.relocs {
            run(self.m, at, off, &mut fields, &mut parts, &img.bytes);
            let c = self.m.consts.intern(Constant { ty: ptr, kind: ConstKind::Global(g) });
            fields.push(ptr);
            parts.push(c);
            at = off + ps;
        }
        run(self.m, at, img.bytes.len(), &mut fields, &mut parts, &img.bytes);
        let sty = self.m.types.intern(epitome_ir::types::Type::Struct { packed: true, fields });
        let c = self.m.consts.intern(Constant { ty: sty, kind: ConstKind::Struct(parts) });
        self.count += 1;
        let name = format!("epitome.reflect.{name}.{}", self.count);
        epitome_ir::module::Global::builder(&name).ty(sty).init(Value::Const(c)).constant().linkage(Linkage::Private).align(align.max(1)).build(self.m)
    }

    fn field_ty(&self, d: crate::resolve::DefId, l: crate::ty::List, variant: usize, i: usize) -> Result<Ty, String> {
        let tcx = self.cx.tcx;
        let f = tcx.adts[&d].variants.get(variant).and_then(|v| v.fields.get(i)).ok_or_else(|| format!("no field {i} in variant {variant}"))?;
        Ok(crate::ty::collect::subst(tcx, f.ty, &tcx.all_params(d), &tcx.tys(l)))
    }

    /// Writes `v`, a value of type `ty`, at `at` in `img`.
    fn write(&mut self, img: &mut Img, ty: Ty, at: usize, v: &V) -> Result<(), String> {
        let tcx = self.cx.tcx;
        let ps = self.ptr();
        match v {
            V::Int(x) => {
                let size = self.cx.layout(ty).map_err(|e| format!("{e:?}"))?.size as usize;
                self.put(img, at, *x, size);
            }
            V::TypeId(h) => self.put(img, at, *h, 16),
            V::Str(s) => {
                let i8t = self.m.types.int(8);
                let aty = self.m.types.array(s.len() as u64, i8t);
                let init = self.m.consts.intern(Constant { ty: aty, kind: ConstKind::Bytes(s.as_bytes().to_vec()) });
                let g = self.global_of_bytes(init, s.len());
                img.relocs.push((at, g));
                self.put(img, at + ps, s.len() as u128, ps);
            }
            V::Slice(items) => {
                let TyKind::Ref(_, p) = tcx.kind(ty) else { return Err("a slice not behind a reference".into()) };
                let TyKind::Slice(elem) = tcx.kind(p) else { return Err("a slice of no slice type".into()) };
                let l = self.cx.layout(elem).map_err(|e| format!("{e:?}"))?;
                let stride = l.size as usize;
                let mut sub = Img { bytes: vec![0; stride * items.len()], relocs: Vec::new() };
                for (i, item) in items.iter().enumerate() {
                    self.write(&mut sub, elem, i * stride, item)?;
                }
                if items.is_empty() {
                    // (A dangling, aligned address: any is as good.)
                    self.put(img, at, l.align as u128, ps);
                } else {
                    let g = self.global(sub, l.align, "slice");
                    img.relocs.push((at, g));
                }
                self.put(img, at + ps, items.len() as u128, ps);
            }
            V::Struct(fields) => {
                let TyKind::Adt(d, l) = tcx.kind(ty) else { return Err("a struct value of a type that is not an ADT".into()) };
                let layout = self.cx.layout(ty).map_err(|e| format!("{e:?}"))?;
                let names: Vec<&str> = tcx.adts[&d].variants[0].fields.iter().map(|f| f.name).collect();
                for (name, value) in fields {
                    let i = names.iter().position(|n| n == name).ok_or_else(|| format!("no field `{name}`"))?;
                    let fty = self.field_ty(d, l, 0, i)?;
                    self.write(img, fty, at + layout.offset(i) as usize, value)?;
                }
            }
            V::Variant(name, payload) => {
                let TyKind::Adt(d, l) = tcx.kind(ty) else { return Err("a variant of a type that is not an ADT".into()) };
                let adt = &tcx.adts[&d];
                if adt.kind != AdtKind::Enum {
                    return Err("a variant of a type that is not an enum".into());
                }
                let idx = adt.variants.iter().position(|v| v.name == *name).ok_or_else(|| format!("no variant `{name}`"))?;
                let layout = self.cx.layout(ty).map_err(|e| format!("{e:?}"))?;
                let offsets = match &layout.variants {
                    Variants::Multiple { tag, tag_offset, encoding, discriminants, variants } => {
                        let size = tag.size(self.cx.lcx.target.ptr_size) as usize;
                        match encoding {
                            TagEncoding::Direct => self.put(img, at + *tag_offset as usize, discriminants[idx] as u128, size),
                            TagEncoding::Niche { untagged, first, start, .. } => {
                                if idx as u32 != *untagged {
                                    let v = start.wrapping_add((idx as u32 - first) as u128);
                                    self.put(img, at + *tag_offset as usize, v, size);
                                }
                            }
                        }
                        Some(&variants[idx])
                    }
                    _ => None,
                };
                for (i, value) in payload.iter().enumerate() {
                    let fty = self.field_ty(d, l, idx, i)?;
                    let off = offsets.map_or_else(|| layout.offset(i), |v| v.offset(i));
                    self.write(img, fty, at + off as usize, value)?;
                }
            }
        }
        Ok(())
    }

    fn global_of_bytes(&mut self, init: epitome_ir::module::ConstId, len: usize) -> GlobalId {
        self.count += 1;
        let name = format!("epitome.reflect.str.{}", self.count);
        let i8t = self.m.types.int(8);
        let ty = self.m.types.array(len as u64, i8t);
        epitome_ir::module::Global::builder(&name).ty(ty).init(Value::Const(init)).constant().linkage(Linkage::Private).align(1).build(self.m)
    }
}


/// The type a const parameter is written to have (`u64`, `bool`).
fn prim_ty(cx: &Cx, name: &str) -> Ty {
    use crate::ty::{IntTy::*, UintTy::*};
    let tcx = cx.tcx;
    match name {
        "u8" => tcx.mk(TyKind::Uint(U8)),
        "u16" => tcx.mk(TyKind::Uint(U16)),
        "u32" => tcx.mk(TyKind::Uint(U32)),
        "u64" => tcx.mk(TyKind::Uint(U64)),
        "u128" => tcx.mk(TyKind::Uint(U128)),
        "i8" => tcx.mk(TyKind::Int(I8)),
        "i16" => tcx.mk(TyKind::Int(I16)),
        "i32" => tcx.mk(TyKind::Int(I32)),
        "i64" => tcx.mk(TyKind::Int(I64)),
        "i128" => tcx.mk(TyKind::Int(I128)),
        "isize" => tcx.mk(TyKind::Int(Isize)),
        "bool" => tcx.mk(TyKind::Bool),
        "char" => tcx.mk(TyKind::Char),
        _ => tcx.mk(TyKind::Uint(Usize)),
    }
}

/// The generic parameters of the type `t`, as `core::mem::type_info`
/// lists them: lifetimes too, in the order they are written.
fn generics_of(cx: &Cx, t: Ty) -> Vec<V> {
    use crate::ast::Kind;
    let tcx = cx.tcx;
    let TyKind::Adt(d, l) = tcx.kind(t) else { return Vec::new() };
    let args = tcx.tys(l);
    let def = &cx.r.defs[d.0 as usize];
    let ast = &cx.crates[def.krate as usize].files[def.file as usize].ast;
    let Some(g) = ast.child(def.node, Kind::Generics) else { return Vec::new() };
    let mut next = 0;
    let mut out = Vec::new();
    for &p in ast.children(g) {
        match ast.kind(p) {
            Kind::LifetimeParam => out.push(V::Variant("Lifetime", vec![V::Struct(Vec::new())])),
            Kind::TypeParam => {
                if let Some(&a) = args.get(next) {
                    out.push(V::Variant("Type", vec![V::Struct(vec![("ty", V::TypeId(id_of(cx, a)))])]));
                }
                next += 1;
            }
            Kind::ConstParam => {
                let name = ast.children(p).iter().rev().find(|&&c| ast.kind(c) == Kind::PathType).map(|&c| ast.text(c)).unwrap_or_default();
                out.push(V::Variant("Const", vec![V::Struct(vec![("ty", V::TypeId(id_of(cx, prim_ty(cx, &name))))])]));
                next += 1;
            }
            _ => {}
        }
    }
    out
}

/// What `core::mem::type_info::Type` holds of `t`.
fn info(cx: &Cx, t: Ty) -> V {
    let tcx = cx.tcx;
    let ps = cx.lcx.target.ptr_size as u128;
    let field = |name: String, ty: Ty, offset: u64| {
        V::Struct(vec![("name", V::Str(name)), ("ty", V::TypeId(id_of(cx, ty))), ("offset", V::Int(offset as u128))])
    };
    let unit = || V::Struct(Vec::new());
    let kind = match tcx.kind(t) {
        TyKind::Bool => V::Variant("Bool", vec![unit()]),
        TyKind::Char => V::Variant("Char", vec![unit()]),
        TyKind::Str => V::Variant("Str", vec![unit()]),
        TyKind::Int(i) => {
            use crate::ty::IntTy::*;
            let bits = match i {
                I8 => 8,
                I16 => 16,
                I32 => 32,
                I64 => 64,
                I128 => 128,
                Isize => ps * 8,
            };
            V::Variant("Int", vec![V::Struct(vec![("bits", V::Int(bits)), ("signed", V::Int(1))])])
        }
        TyKind::Uint(u) => {
            use crate::ty::UintTy::*;
            let bits = match u {
                U8 => 8,
                U16 => 16,
                U32 => 32,
                U64 => 64,
                U128 => 128,
                Usize => ps * 8,
            };
            V::Variant("Int", vec![V::Struct(vec![("bits", V::Int(bits)), ("signed", V::Int(0))])])
        }
        TyKind::Float(f) => {
            use crate::ty::FloatTy::*;
            let bits = match f {
                F16 => 16,
                F32 => 32,
                F64 => 64,
                F128 => 128,
            };
            V::Variant("Float", vec![V::Struct(vec![("bits", V::Int(bits))])])
        }
        TyKind::Array(e, c) => {
            let len = cx.lcx.eval_const(c, &Default::default()).unwrap_or(0) as u128;
            V::Variant("Array", vec![V::Struct(vec![("element_ty", V::TypeId(id_of(cx, e))), ("len", V::Int(len))])])
        }
        TyKind::Slice(e) => V::Variant("Slice", vec![V::Struct(vec![("element_ty", V::TypeId(id_of(cx, e)))])]),
        TyKind::Ref(m, x) => V::Variant(
            "Reference",
            vec![V::Struct(vec![("pointee", V::TypeId(id_of(cx, x))), ("mutable", V::Int((m == crate::ty::Mutbl::Mut) as u128))])],
        ),
        TyKind::Ptr(m, x) => V::Variant(
            "Pointer",
            vec![V::Struct(vec![("pointee", V::TypeId(id_of(cx, x))), ("mutable", V::Int((m == crate::ty::Mutbl::Mut) as u128))])],
        ),
        TyKind::Tuple(l) => {
            let layout = cx.layout(t).ok();
            let fields = tcx
                .tys(l)
                .into_iter()
                .enumerate()
                .map(|(i, ft)| field(i.to_string(), ft, layout.as_ref().map_or(0, |l| l.offset(i))))
                .collect();
            V::Variant("Tuple", vec![V::Struct(vec![("fields", V::Slice(fields))])])
        }
        TyKind::Adt(d, l) => {
            let adt = &tcx.adts[&d];
            let layout = cx.layout(t).ok();
            let def = &cx.r.defs[d.0 as usize];
            let ast = &cx.crates[def.krate as usize].files[def.file as usize].ast;
            let non_exhaustive = crate::session::has_attribute(ast, def.node, "non_exhaustive") as u128;
            let generics = V::Slice(generics_of(cx, t));
            let fields_of = |v: usize| -> Vec<V> {
                adt.variants[v]
                    .fields
                    .iter()
                    .enumerate()
                    .map(|(i, f)| {
                        let ft = crate::ty::collect::subst(tcx, f.ty, &tcx.all_params(d), &tcx.tys(l));
                        let off = layout.as_ref().map_or(0, |lay| match &lay.variants {
                            Variants::Multiple { variants, .. } => variants[v].offset(i),
                            _ => lay.offset(i),
                        });
                        field(f.name.to_string(), ft, off)
                    })
                    .collect()
            };
            match adt.kind {
                AdtKind::Struct => {
                    V::Variant("Struct", vec![V::Struct(vec![("generics", generics), ("fields", V::Slice(fields_of(0))), ("non_exhaustive", V::Int(non_exhaustive))])])
                }
                AdtKind::Union => V::Variant("Union", vec![V::Struct(vec![("generics", generics), ("fields", V::Slice(fields_of(0)))])]),
                AdtKind::Enum => {
                    let variants = (0..adt.variants.len())
                        .map(|v| {
                            let vd = adt.variants[v].def;
                            let vne = vd.is_some_and(|vd| {
                                let vdef = &cx.r.defs[vd.0 as usize];
                                crate::session::has_attribute(&cx.crates[vdef.krate as usize].files[vdef.file as usize].ast, vdef.node, "non_exhaustive")
                            });
                            V::Struct(vec![
                                ("name", V::Str(adt.variants[v].name.to_string())),
                                ("fields", V::Slice(fields_of(v))),
                                ("non_exhaustive", V::Int(vne as u128)),
                            ])
                        })
                        .collect();
                    V::Variant("Enum", vec![V::Struct(vec![("generics", generics), ("variants", V::Slice(variants)), ("non_exhaustive", V::Int(non_exhaustive))])])
                }
            }
        }
        TyKind::FnPtr(s) => {
            let sig = tcx.sig_of(s);
            let abi = match sig.abi {
                crate::ty::Abi::Rust => V::Variant("ExternRust", Vec::new()),
                crate::ty::Abi::C => V::Variant("ExternC", Vec::new()),
                crate::ty::Abi::CUnwind => V::Variant("Named", vec![V::Str("C-unwind".to_string())]),
                crate::ty::Abi::System => V::Variant("Named", vec![V::Str("system".to_string())]),
                crate::ty::Abi::SystemUnwind => V::Variant("Named", vec![V::Str("system-unwind".to_string())]),
                crate::ty::Abi::Other => V::Variant("Named", vec![V::Str("other".to_string())]),
            };
            V::Variant(
                "FnPtr",
                vec![V::Struct(vec![
                    ("unsafety", V::Int(sig.unsafety as u128)),
                    ("abi", abi),
                    ("inputs", V::Slice(tcx.tys(sig.inputs).into_iter().map(|i| V::TypeId(id_of(cx, i))).collect())),
                    ("output", V::TypeId(id_of(cx, sig.output))),
                    ("variadic", V::Int(sig.variadic as u128)),
                    ("is_splatted", V::Int(sig.splat.is_some() as u128)),
                    ("splatted_index", V::Int(sig.splat.unwrap_or(0) as u128)),
                ])],
            )
        }
        // Each trait of it, as the `dyn` of that one.
        TyKind::Dyn(d) => {
            let predicates = tcx
                .dyn_of(d)
                .traits
                .iter()
                .map(|tr| {
                    let one = tcx.mk(TyKind::Dyn(tcx.dyn_(crate::ty::DynData { traits: vec![tr.clone()] })));
                    let auto = tcx.traits.get(&tr.def).is_some_and(|t| t.is_auto);
                    V::Struct(vec![("trait_ty", V::Struct(vec![("ty", V::TypeId(id_of(cx, one))), ("is_auto", V::Int(auto as u128))]))])
                })
                .collect();
            V::Variant("DynTrait", vec![V::Struct(vec![("predicates", V::Slice(predicates))])])
        }
        _ => V::Variant("Other", Vec::new()),
    };
    V::Struct(vec![("kind", kind)])
}


/// What is asked of a type, apart from its `Type`.
struct Shape {
    /// Each variant's fields (a struct, tuple or union is one variant).
    variants: Vec<Vec<(String, Ty, u64)>>,
    signed: bool,
    non_exhaustive: bool,
    /// Whether it is an enum (its variants are `variants`; else one).
    is_enum: bool,
}

fn shape(cx: &Cx, t: Ty) -> Shape {
    let tcx = cx.tcx;
    let layout = cx.layout(t).ok();
    let mut s = Shape { variants: vec![Vec::new()], signed: false, non_exhaustive: false, is_enum: false };
    match tcx.kind(t) {
        TyKind::Int(_) => s.signed = true,
        TyKind::Tuple(l) => {
            s.variants = vec![tcx.tys(l).into_iter().enumerate().map(|(i, ft)| (i.to_string(), ft, layout.as_ref().map_or(0, |l| l.offset(i)))).collect()];
        }
        TyKind::Adt(d, l) => {
            let adt = &tcx.adts[&d];
            let def = &cx.r.defs[d.0 as usize];
            let ast = &cx.crates[def.krate as usize].files[def.file as usize].ast;
            s.non_exhaustive = crate::session::has_attribute(ast, def.node, "non_exhaustive");
            s.is_enum = adt.kind == AdtKind::Enum;
            s.variants = (0..adt.variants.len())
                .map(|v| {
                    adt.variants[v]
                        .fields
                        .iter()
                        .enumerate()
                        .map(|(i, f)| {
                            let ft = crate::ty::collect::subst(tcx, f.ty, &tcx.all_params(d), &tcx.tys(l));
                            let off = layout.as_ref().map_or(0, |lay| match &lay.variants {
                                Variants::Multiple { variants, .. } => variants[v].offset(i),
                                _ => lay.offset(i),
                            });
                            (f.name.to_string(), ft, off)
                        })
                        .collect()
                })
                .collect();
        }
        _ => {}
    }
    s
}

/// The id of the type that stands for field `f` of variant `v` of the
/// type with id `h`: a hash of the three.
pub(super) fn frt_id(h: u128, v: u64, f: u64) -> u128 {
    let mut key = h.to_le_bytes().to_vec();
    key.extend_from_slice(&v.to_le_bytes());
    key.extend_from_slice(&f.to_le_bytes());
    super::intrinsic::fnv128(&key) ^ 0x_f1e1_d000_0000_0000_0000_0000_0000_0001
}

/// One answer to a question about a type: by the id's low half, and up to
/// two more numbers (a variant, a field).
struct Entry {
    lo: u64,
    a: Option<u64>,
    b: Option<u64>,
    img: GlobalId,
    size: u64,
}

/// `epitome.q.<name>(out, lo, hi, a, b)`: copies the entry for `lo` (`a`,
/// `b`) to `out`; zeros where there is none.
fn query_fn(m: &mut Module, name: &str, entries: &[Entry]) -> Result<(), String> {
    let (void, ptr, i64t) = (m.types.void(), m.types.ptr(0), m.types.int(64));
    let fname = format!("epitome.q.{name}");
    let mut b = m.function(&fname, void, &[("out", ptr), ("lo", i64t), ("hi", i64t), ("a", i64t), ("b", i64t)]);
    let (out, lo, a, bb) = (b.param(0), b.param(1), b.param(2 + 1), b.param(4));
    let start = b.block("start");
    let _ = start;
    let none = b.new_block("none");
    // Per low half, a block that selects further.
    let mut by_lo: std::collections::BTreeMap<u64, Vec<&Entry>> = std::collections::BTreeMap::new();
    for e in entries {
        by_lo.entry(e.lo).or_default().push(e);
    }
    let lo_blocks: Vec<(u64, epitome_ir::module::BlockId)> = by_lo.keys().map(|&k| (k, b.new_block(&format!("by.lo.{k:x}")))).collect();
    let cases: Vec<(i64, epitome_ir::module::BlockId)> = lo_blocks.iter().map(|&(k, blk)| (k as i64, blk)).collect();
    b.switch(lo, none, &cases);
    let copy = |b: &mut epitome_ir::build::FunctionBuilder, e: &Entry| {
        let src = b.module().global_value(e.img);
        let isz = b.module().types.int(64);
        let i1 = b.module().types.int(1);
        let size = b.const_int(isz, e.size as i64);
        let no = b.const_int(i1, 0);
        let (void, ptr) = (b.module().types.void(), b.module().types.ptr(0));
        let memcpy = b.module().declare("llvm.memcpy.p0.p0.i64", void, &[ptr, ptr, isz, i1], false);
        b.call(memcpy, &[out, src, size, no]);
        b.ret_void();
    };
    for (k, blk) in lo_blocks {
        let lo_k = k;
        b.at(blk);
        let es = &by_lo[&k];
        if es.len() == 1 && es[0].a.is_none() {
            copy(&mut b, es[0]);
            continue;
        }
        // By `a`, then `b`.
        let mut by_a: std::collections::BTreeMap<u64, Vec<&Entry>> = std::collections::BTreeMap::new();
        for e in es {
            by_a.entry(e.a.unwrap_or(0)).or_default().push(e);
        }
        let a_blocks: Vec<(u64, epitome_ir::module::BlockId)> = by_a.keys().map(|&k| (k, b.new_block(&format!("by.a.{lo_k:x}.{k:x}")))).collect();
        let cases: Vec<(i64, epitome_ir::module::BlockId)> = a_blocks.iter().map(|&(k, blk)| (k as i64, blk)).collect();
        b.switch(a, none, &cases);
        for (ak, ablk) in a_blocks {
            b.at(ablk);
            let es = &by_a[&ak];
            if es.len() == 1 && es[0].b.is_none() {
                copy(&mut b, es[0]);
                continue;
            }
            let b_blocks: Vec<(u64, epitome_ir::module::BlockId)> = es.iter().map(|e| (e.b.unwrap_or(0), b.new_block(&format!("by.b.{lo_k:x}.{ak:x}.{:x}", e.b.unwrap_or(0))))).collect();
            let cases: Vec<(i64, epitome_ir::module::BlockId)> = b_blocks.iter().map(|&(k, blk)| (k as i64, blk)).collect();
            b.switch(bb, none, &cases);
            for ((_, bblk), e) in b_blocks.into_iter().zip(es.iter()) {
                b.at(bblk);
                copy(&mut b, e);
            }
        }
    }
    b.at(none);
    let trap = b.module().declare("llvm.trap", void, &[], false);
    b.call(trap, &[]);
    b.unreachable();
    b.finish().map_err(|e| format!("{e:?}"))?;
    Ok(())
}

/// Makes the constants and the functions `epitome.q.*` that answer what is
/// asked of a `TypeId`, if the program asked.
pub(super) fn define(cx: &Cx, m: &mut Module) -> Result<(), String> {
    if !cx.reflect.load(Ordering::Relaxed) {
        return Ok(());
    }
    let tcx = cx.tcx;
    let Some(&type_def) = tcx.lang.get("type_info") else { return Ok(()) };
    let adt = |d| tcx.mk(TyKind::Adt(d, tcx.list(Vec::new())));
    let type_ty = adt(type_def);
    let usize_ty = tcx.mk(TyKind::Uint(crate::ty::UintTy::Usize));
    let bool_ty = tcx.mk(TyKind::Bool);
    let typeid_ty = tcx.lang.get("type_id").map(|&d| adt(d));
    let str_ref = tcx.mk(TyKind::Ref(crate::ty::Mutbl::Not, tcx.mk(TyKind::Str)));
    let generics_ty = tcx.lang.get("type_info_generic").map(|&d| tcx.mk(TyKind::Ref(crate::ty::Mutbl::Not, tcx.mk(TyKind::Slice(adt(d))))));
    let option_usize = *cx.option_usize.lock().unwrap();
    let mut maker = Maker { cx, m, count: 0 };
    let mut queries: std::collections::BTreeMap<&str, Vec<Entry>> = std::collections::BTreeMap::new();
    let mut done: std::collections::BTreeSet<u128> = std::collections::BTreeSet::new();
    let mut put = |maker: &mut Maker, q: &'static str, lo: u128, a: Option<u64>, b: Option<u64>, ty: Ty, v: V| -> Result<(), String> {
        let l = maker.cx.layout(ty).map_err(|e| format!("{e:?}"))?;
        let mut img = Img { bytes: vec![0; l.size as usize], relocs: Vec::new() };
        maker.write(&mut img, ty, 0, &v)?;
        let g = maker.global(img, l.align, q);
        queries.entry(q).or_default().push(Entry { lo: lo as u64, a, b, img: g, size: l.size });
        Ok(())
    };
    // Each type once; those that its answers name are added as they are met.
    loop {
        let todo: Vec<(u128, Ty)> = cx.typeids.lock().unwrap().iter().filter(|(h, _)| !done.contains(*h)).map(|(&h, &t)| (h, t)).collect();
        if todo.is_empty() {
            break;
        }
        for (h, t) in todo {
            done.insert(h);
            let sh = shape(cx, t);
            put(&mut maker, "type_of", h, None, None, type_ty, info(cx, t))?;
            if let Some(ou) = option_usize {
                let sized = cx.layout(t).ok().filter(|l| l.is_sized());
                let v = match sized {
                    Some(l) => V::Variant("Some", vec![V::Int(l.size as u128)]),
                    None => V::Variant("None", Vec::new()),
                };
                put(&mut maker, "size", h, None, None, ou, v)?;
            }
            let nvar = match tcx.kind(t) {
                TyKind::Never => 0,
                _ => sh.variants.len(),
            };
            put(&mut maker, "variants", h, None, None, usize_ty, V::Int(nvar as u128))?;
            put(&mut maker, "signed", h, None, None, bool_ty, V::Int(sh.signed as u128))?;
            put(&mut maker, "non_exhaustive", h, None, None, bool_ty, V::Int(sh.non_exhaustive as u128))?;
            if let Some(gt) = generics_ty {
                let generics = generics_of(cx, t);
                put(&mut maker, "generics", h, None, None, gt, V::Slice(generics))?;
            }
            for (v, fields) in sh.variants.iter().enumerate() {
                put(&mut maker, "fields", h, Some(v as u64), None, usize_ty, V::Int(fields.len() as u128))?;
                for (f, (name, ft, off)) in fields.iter().enumerate() {
                    let frt = frt_id(h, v as u64, f as u64);
                    if let Some(tid) = typeid_ty {
                        put(&mut maker, "frt", h, Some(v as u64), Some(f as u64), tid, V::TypeId(frt))?;
                        put(&mut maker, "frt_type", frt, None, None, tid, V::TypeId(id_of(cx, *ft)))?;
                    }
                    put(&mut maker, "frt_name", frt, None, None, str_ref, V::Str(name.clone()))?;
                    put(&mut maker, "frt_offset", frt, None, None, usize_ty, V::Int(*off as u128))?;
                }
            }
        }
    }
    let _ = &mut put;
    // `type_id_vtable`: for each pair of a type and a `dyn Trait`, the
    // vtable (a pointer, `None` where there is none).
    if !cx.type_id_vtables.is_empty() || cx.vtable_names.lock().unwrap().len() > 0 {
        let noted: Vec<(u128, Ty)> = cx.typeids.lock().unwrap().iter().map(|(&h, &t)| (h, t)).collect();
        let names = cx.vtable_names.lock().unwrap().clone();
        let mut entries = Vec::new();
        for &(dh, d) in &noted {
            let TyKind::Dyn(dd) = tcx.kind(d) else { continue };
            let Some(tr) = tcx.dyn_of(dd).traits.first().cloned() else { continue };
            for &(th, t) in &noted {
                let mut img = Img { bytes: vec![0; 8], relocs: Vec::new() };
                if let Some(g) = names.get(&(t, tr.def)).and_then(|n| maker.m.find_global(n)) {
                    img.relocs.push((0, g));
                }
                let gid = maker.global(img, 8, "vtable");
                entries.push(Entry { lo: th as u64, a: Some(dh as u64), b: Some((dh >> 64) as u64), img: gid, size: 8 });
            }
        }
        if !entries.is_empty() {
            queries.insert("vtable", entries);
        }
    }
    for (name, entries) in &queries {
        query_fn(maker.m, name, entries)?;
    }
    Ok(())
}
