//! How C functions are called on x86-64 System V: which arguments and results
//! cross as scalars, as pieces of a struct in registers, or through memory.
//!
//! The classification is made from the C types alone, so the declaration, the
//! definition and every call (direct or through a pointer) agree on the IR
//! signature. Scalars are passed as themselves. A struct or union of at most 16
//! bytes is split in eightbytes, each of which is an integer (anything but
//! floating point in it) or SSE (only `float` and `double`), and passed as that many
//! scalars; if the registers left do not hold them all, or it is larger, it goes through
//! memory: a result at an address passed first (`sret`, which the callee gives back),
//! an argument as a `byval` copy.

use super::ctype::{CFunc, TyKind};
use super::{CTy, Lowerer};
use epitome_ir::module::Attr;
use epitome_ir::types::{Type, TypeId, Types};

#[derive(Clone, PartialEq, Eq, Debug)]
pub(crate) enum Pass {
    /// A scalar (or nothing, for `void`), as itself.
    Own,
    /// A struct in registers: each piece is `(offset, scalar type)`, an IR value of its own.
    Direct(Vec<(u64, TypeId)>),
    /// Through memory: `ty` is the bytes of the value, for the attribute.
    Indirect { ty: TypeId },
}

#[derive(Clone, Debug)]
pub(crate) struct FnAbi {
    pub ret: Pass,
    pub params: Vec<Pass>,
    pub variadic: bool,
}

impl FnAbi {
    pub fn sret(&self) -> bool {
        matches!(self.ret, Pass::Indirect { .. })
    }
}

/// A scalar of a struct: where it is, how big, and whether it is `float` or `double`.
type Leaf = (u64, u64, bool);

impl<'a> Lowerer<'a> {
    /// The scalars `ty` is made of at `off`; `false` if one makes it MEMORY class (long double).
    fn leaves(&self, ty: CTy, off: u64, out: &mut Vec<Leaf>) -> bool {
        match self.types.kind(ty).clone() {
            TyKind::Bool | TyKind::Int { .. } | TyKind::Ptr(_) => {
                out.push((off, self.types.size_of(ty).unwrap_or(0), false));
                true
            }
            TyKind::Float { bits } if bits == 32 || bits == 64 => {
                out.push((off, bits as u64 / 8, true));
                true
            }
            TyKind::Float { .. } => false,
            TyKind::Array(e, Some(n)) => {
                let es = self.types.size_of(e).unwrap_or(0);
                (0..n).all(|i| self.leaves(e, off + i * es, out))
            }
            TyKind::Record(id) => {
                let ms = self.types.records[id as usize].members.clone().unwrap_or_default();
                ms.iter().all(|m| {
                    if m.bits.is_some() {
                        out.push((off + m.offset, self.types.size_of(m.ty).unwrap_or(0), false));
                        true
                    } else {
                        self.leaves(m.ty, off + m.offset, out)
                    }
                })
            }
            _ => true,
        }
    }

    /// How a struct or union crosses a call: in the pieces of its eightbytes, or through memory.
    fn classify_record(&self, types: &mut Types, ty: CTy) -> Pass {
        let size = self.types.size_of(ty).unwrap_or(0);
        let i8t = types.int(8);
        let bytes = Pass::Indirect { ty: types.array(size, i8t) };
        let mut leaves = Vec::new();
        if !self.leaves(ty, 0, &mut leaves) || size > 16 || leaves.iter().any(|&(o, s, _)| o % s.min(8).max(1) != 0) {
            return bytes;
        }
        let n = size.div_ceil(8) as usize;
        let (mut any, mut int) = (vec![false; n], vec![false; n]);
        for &(o, s, fl) in &leaves {
            for k in (o / 8)..(o + s.max(1)).div_ceil(8) {
                any[k as usize] = true;
                int[k as usize] |= !fl;
            }
        }
        let mut pieces = Vec::new();
        for k in 0..n {
            let b = (size - 8 * k as u64).min(8);
            let t = if any[k] && !int[k] {
                if b <= 4 { types.float() } else { types.double() }
            } else {
                types.int(b.next_power_of_two() as u32 * 8)
            };
            pieces.push((8 * k as u64, t));
        }
        // An eightbyte of padding alone, at the end, is not passed.
        while pieces.len() > 1 && !any[pieces.len() - 1] {
            pieces.pop();
        }
        if size == 0 {
            pieces.clear();
        }
        Pass::Direct(pieces)
    }

    /// The convention for a function type.
    pub(crate) fn abi_of(&mut self, types: &mut Types, f: &CFunc) -> FnAbi {
        let ret = if self.types.is_record(f.ret) { self.classify_record(types, f.ret) } else { Pass::Own };
        // Registers left for arguments: six for integers (one taken by an `sret` address), eight for SSE.
        let (mut gp, mut sse) = (6usize - matches!(ret, Pass::Indirect { .. }) as usize, 8usize);
        let mut params = Vec::new();
        for &p in &f.params {
            let pass = match self.types.kind(p).clone() {
                TyKind::Record(_) => match self.classify_record(types, p) {
                    Pass::Direct(pieces) => {
                        let fp = |t: TypeId| matches!(types.get(t), Type::Float | Type::Double);
                        let (ints, fps) = (pieces.iter().filter(|(_, t)| !fp(*t)).count(), pieces.iter().filter(|(_, t)| fp(*t)).count());
                        if ints <= gp && fps <= sse {
                            gp -= ints;
                            sse -= fps;
                            Pass::Direct(pieces)
                        } else {
                            let size = self.types.size_of(p).unwrap_or(0);
                            let i8t = types.int(8);
                            Pass::Indirect { ty: types.array(size, i8t) }
                        }
                    }
                    other => other,
                },
                TyKind::Float { bits: 32 | 64 } => {
                    sse = sse.saturating_sub(1);
                    Pass::Own
                }
                TyKind::Int { bits: 128, .. } => {
                    if gp >= 2 {
                        gp -= 2;
                    }
                    Pass::Own
                }
                TyKind::Float { .. } => Pass::Own,
                _ => {
                    gp = gp.saturating_sub(1);
                    Pass::Own
                }
            };
            params.push(pass);
        }
        FnAbi { ret, params, variadic: f.variadic }
    }

    /// The IR result type of a function with this convention, and its parameters' types and attributes.
    pub(crate) fn ir_signature(&mut self, types: &mut Types, f: &CFunc, abi: &FnAbi) -> (TypeId, Vec<(TypeId, Option<Attr>)>) {
        let ptr = types.ptr(0);
        let mut params = Vec::new();
        if let Pass::Indirect { ty } = abi.ret {
            params.push((ptr, Some(Attr::Type { name: "sret".into(), ty })));
        }
        for (p, pass) in f.params.iter().zip(&abi.params) {
            match pass {
                Pass::Direct(pieces) => params.extend(pieces.iter().map(|&(_, t)| (t, None))),
                Pass::Indirect { ty } => params.push((ptr, Some(Attr::Type { name: "byval".into(), ty: *ty }))),
                Pass::Own => {
                    let t = self.ir_ty(types, *p);
                    params.push((t, None));
                }
            }
        }
        let ret = match &abi.ret {
            Pass::Direct(pieces) if pieces.len() == 1 => pieces[0].1,
            Pass::Direct(pieces) if pieces.is_empty() => types.void(),
            Pass::Direct(pieces) => {
                let tys: Vec<TypeId> = pieces.iter().map(|p| p.1).collect();
                types.struct_of(&tys)
            }
            // System V's callee gives back the address it wrote at.
            Pass::Indirect { .. } => ptr,
            Pass::Own => self.ir_ty(types, f.ret),
        };
        (ret, params)
    }
}
