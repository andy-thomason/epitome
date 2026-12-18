//! The rest of the `llvm.x86.*` vector intrinsics `target_simd.rs` does not
//! take: AES, carry-less multiplication, string comparison, permutes,
//! gathers, masked moves, and the bit manipulation instructions.

use super::body::{Fx, Operand, Pv, R, Val};
use crate::ty::Ty;
use epitome_ir::module::{BinOp, CastOp, ConstKind, Constant, FCmpPred, Global, ICmpPred, Linkage, Value};

/// `a * b` in GF(2^8), modulo `x^8 + x^4 + x^3 + x + 1`.
fn gf_mul(mut a: u8, mut b: u8) -> u8 {
    let mut p = 0;
    while b != 0 {
        if b & 1 != 0 {
            p ^= a;
        }
        let carry = a & 0x80;
        a <<= 1;
        if carry != 0 {
            a ^= 0x1b;
        }
        b >>= 1;
    }
    p
}

/// AES's substitution box: the inverse in GF(2^8) (zero for zero), then an
/// affine map.
pub(super) fn sbox() -> [u8; 256] {
    let mut t = [0u8; 256];
    for x in 0..256usize {
        let mut inv = 0u8;
        if x != 0 {
            for y in 1..256usize {
                if gf_mul(x as u8, y as u8) == 1 {
                    inv = y as u8;
                    break;
                }
            }
        }
        t[x] = inv ^ inv.rotate_left(1) ^ inv.rotate_left(2) ^ inv.rotate_left(3) ^ inv.rotate_left(4) ^ 0x63;
    }
    t
}

pub(super) fn inverse_sbox() -> [u8; 256] {
    let s = sbox();
    let mut t = [0u8; 256];
    for (x, &y) in s.iter().enumerate() {
        t[y as usize] = x as u8;
    }
    t
}

impl Fx<'_, '_, '_, '_> {
    /// The address of a constant table of bytes, made once.
    pub(super) fn byte_table(&mut self, name: &str, bytes: &[u8]) -> Value {
        let m = self.b.module();
        if let Some(g) = m.find_global(name) {
            return m.global_value(g);
        }
        let i8t = m.types.int(8);
        let ty = m.types.array(bytes.len() as u64, i8t);
        let init = Value::Const(m.consts.intern(Constant { ty, kind: ConstKind::Bytes(bytes.to_vec()) }));
        let g = Global::builder(name).init(init).constant().linkage(Linkage::Private).align(1).build(m);
        m.global_value(g)
    }

    /// `x * 2` in GF(2^8), for a byte.
    fn xtime(&mut self, x: Value) -> Value {
        let (one, seven) = (self.cint(8, 1), self.cint(8, 7));
        let hi = self.b.lshr(x, seven);
        let m = self.cint(8, 0x1b);
        let red = self.b.mul(hi, m);
        let sh = self.b.shl(x, one);
        self.b.xor(sh, red)
    }

    /// `x * c` in GF(2^8), for a constant `c`.
    pub(super) fn gf_const_mul(&mut self, x: Value, c: u8) -> Value {
        let mut acc: Option<Value> = None;
        let mut p = x;
        for bit in 0..8 {
            if c >> bit & 1 != 0 {
                acc = Some(match acc {
                    None => p,
                    Some(a) => self.b.xor(a, p),
                });
            }
            if (c >> (bit + 1)) != 0 {
                p = self.xtime(p);
            }
        }
        acc.unwrap_or_else(|| self.cint(8, 0))
    }

    /// The 16 bytes at `base`, as values.
    pub(super) fn load_bytes(&mut self, base: Value) -> Vec<Value> {
        let i8t = self.int_t(8);
        (0..16).map(|i| {
            let at = self.offset(base, i);
            self.load_imm(i8t, at, 1)
        }).collect()
    }

    /// `table[x]` for a byte `x`.
    pub(super) fn table_lookup(&mut self, table: Value, x: Value) -> Value {
        let i8t = self.int_t(8);
        let i64t = self.int_t(64);
        let idx = self.b.zext(x, i64t);
        let i8p = self.i8t();
        let at = self.b.gep(i8p, table, &[idx]);
        self.load_imm(i8t, at, 1)
    }

    /// One round of AES on `state` (16 bytes at an address), by `key`
    /// (likewise): `inverse` for decryption, `last` without the mixing.
    fn aes_round(&mut self, state: Value, key: Value, inverse: bool, last: bool, out: Value) {
        let table = if inverse { self.byte_table("epitome.aes.isbox", &inverse_sbox()) } else { self.byte_table("epitome.aes.sbox", &sbox()) };
        let s = self.load_bytes(state);
        // ShiftRows and SubBytes (which commute).
        let mut t: Vec<Value> = Vec::new();
        for i in 0..16usize {
            let (r, c) = (i % 4, i / 4);
            let src = if inverse { r + 4 * ((c + 4 - r) % 4) } else { r + 4 * ((c + r) % 4) };
            t.push(self.table_lookup(table, s[src]));
        }
        if !last {
            let mut m = Vec::new();
            for c in 0..4 {
                let a = [t[4 * c], t[4 * c + 1], t[4 * c + 2], t[4 * c + 3]];
                let coef: [[u8; 4]; 4] = if inverse { [[14, 11, 13, 9], [9, 14, 11, 13], [13, 9, 14, 11], [11, 13, 9, 14]] } else { [[2, 3, 1, 1], [1, 2, 3, 1], [1, 1, 2, 3], [3, 1, 1, 2]] };
                for row in coef {
                    let mut acc: Option<Value> = None;
                    for k in 0..4 {
                        let p = self.gf_const_mul(a[k], row[k]);
                        acc = Some(match acc {
                            None => p,
                            Some(x) => self.b.xor(x, p),
                        });
                    }
                    m.push(acc.unwrap());
                }
            }
            t = m;
        }
        let k = self.load_bytes(key);
        for i in 0..16usize {
            let v = self.b.xor(t[i], k[i]);
            let at = self.offset(out, i as u64);
            self.store_imm(v, at, 1);
        }
    }

    /// The bits of a string comparison (`pcmpestri` and kin): `IntRes2`, and
    /// the flags (carry, zero, sign, overflow) as `i1`s.
    fn string_compare(&mut self, a: Value, b: Value, la: Option<Value>, lb: Option<Value>, imm: u64) -> (Value, [Value; 4]) {
        let words = imm & 1 != 0;
        let signed = imm & 2 != 0;
        let aggregation = (imm >> 2) & 3;
        let polarity = (imm >> 4) & 3;
        let n: u32 = if words { 8 } else { 16 };
        let bits = if words { 16 } else { 8 };
        let ety = self.int_t(bits);
        let i32t = self.int_t(32);
        let esize = bits as u64 / 8;
        let load = |fx: &mut Self, base: Value, i: u32| -> Value {
            let at = fx.offset(base, i as u64 * esize);
            fx.load_imm(ety, at, esize)
        };
        let (t, f) = (self.cint(1, 1), self.cint(1, 0));
        // How many elements are valid: given, or up to a zero.
        let valid = |fx: &mut Self, len: Option<Value>, base: Value| -> Vec<Value> {
            let mut v = Vec::new();
            match len {
                Some(l) => {
                    // The length is an absolute value, at most `n`.
                    let z = fx.cint(32, 0);
                    let neg = fx.b.icmp(ICmpPred::Slt, l, z);
                    let nl = fx.b.sub(z, l);
                    let l = fx.b.select(neg, nl, l);
                    for i in 0..n {
                        let ci = fx.cint(32, i as i64);
                        v.push(fx.b.icmp(ICmpPred::Ult, ci, l));
                    }
                }
                None => {
                    let mut alive = fx.cint(1, 1);
                    for i in 0..n {
                        let e = load(fx, base, i);
                        let z = fx.b.const_int(ety, 0);
                        let nz = fx.b.icmp(ICmpPred::Ne, e, z);
                        alive = fx.b.and(alive, nz);
                        v.push(alive);
                    }
                }
            }
            v
        };
        let va = valid(self, la, a);
        let vb = valid(self, lb, b);
        let ea: Vec<Value> = (0..n).map(|i| load(self, a, i)).collect();
        let eb: Vec<Value> = (0..n).map(|i| load(self, b, i)).collect();
        let cmp = |fx: &mut Self, x: Value, y: Value, pred: ICmpPred, pred_u: ICmpPred| fx.b.icmp(if signed { pred } else { pred_u }, x, y);
        let mut res: Vec<Value> = Vec::new();
        for j in 0..n as usize {
            let r = match aggregation {
                // Equal any: some valid `a` equals this `b`.
                0 => {
                    let mut acc = f;
                    for i in 0..n as usize {
                        let e = self.b.icmp(ICmpPred::Eq, ea[i], eb[j]);
                        let v = self.b.and(va[i], vb[j]);
                        let h = self.b.and(e, v);
                        acc = self.b.or(acc, h);
                    }
                    acc
                }
                // Ranges: `b` between a pair of `a`'s.
                1 => {
                    let mut acc = f;
                    for k in 0..(n / 2) as usize {
                        let ge = cmp(self, eb[j], ea[2 * k], ICmpPred::Sge, ICmpPred::Uge);
                        let le = cmp(self, eb[j], ea[2 * k + 1], ICmpPred::Sle, ICmpPred::Ule);
                        let both = self.b.and(ge, le);
                        let v = self.b.and(va[2 * k], va[2 * k + 1]);
                        let v = self.b.and(v, vb[j]);
                        let h = self.b.and(both, v);
                        acc = self.b.or(acc, h);
                    }
                    acc
                }
                // Equal each: the same position; two invalid is equal.
                2 => {
                    let e = self.b.icmp(ICmpPred::Eq, ea[j], eb[j]);
                    let both_valid = self.b.and(va[j], vb[j]);
                    let ok = self.b.and(e, both_valid);
                    let nva = self.b.xor(va[j], t);
                    let nvb = self.b.xor(vb[j], t);
                    let both_invalid = self.b.and(nva, nvb);
                    self.b.or(ok, both_invalid)
                }
                // Equal ordered: `a` found in `b` starting here.
                _ => {
                    let mut acc = t;
                    for i in 0..n as usize - j {
                        let e = self.b.icmp(ICmpPred::Eq, ea[i], eb[i + j]);
                        let both_valid = self.b.and(va[i], vb[i + j]);
                        let ok = self.b.and(e, both_valid);
                        // `a` past its end: matched; `b` past its end with
                        // `a` still there: not.
                        let nva = self.b.xor(va[i], t);
                        let h = self.b.or(ok, nva);
                        acc = self.b.and(acc, h);
                    }
                    acc
                }
            };
            res.push(r);
        }
        // Polarity.
        let mut out: Vec<Value> = Vec::new();
        for j in 0..n as usize {
            let flip = match polarity {
                1 => t,
                3 => vb[j],
                _ => f,
            };
            out.push(self.b.xor(res[j], flip));
        }
        // As an integer.
        let mut mask = self.cint(32, 0);
        for (j, &bit) in out.iter().enumerate() {
            let w = self.b.zext(bit, i32t);
            let sh = self.cint(32, j as i64);
            let w = self.b.shl(w, sh);
            mask = self.b.or(mask, w);
        }
        let zero = self.cint(32, 0);
        let cf = self.b.icmp(ICmpPred::Ne, mask, zero);
        let zf = {
            let all_valid_b = vb.iter().fold(t, |acc, &v| self.b.and(acc, v));
            self.b.xor(all_valid_b, t)
        };
        let sf = {
            let all_valid_a = va.iter().fold(t, |acc, &v| self.b.and(acc, v));
            self.b.xor(all_valid_a, t)
        };
        let of = out[0];
        (mask, [cf, zf, sf, of])
    }

    /// The target intrinsics that need more than a lane at a time.
    pub fn target_intrinsic_more(&mut self, key: &str, args: &[Operand], output: Ty) -> R<Option<Pv>> {
        let scalar = |v: Value| Ok(Some(Pv::Val(Operand { ty: output, v: Val::Imm(v) })));
        match key {
            "vzeroall" | "vzeroupper" => Ok(Some(Pv::Val(self.unit()))),
            "aesenc" | "aesenclast" | "aesdec" | "aesdeclast" => {
                let (s, k) = (self.mem(args[0])?, self.mem(args[1])?);
                let out = self.temp(output)?;
                self.aes_round(s, k, key.contains("dec"), key.ends_with("last"), out.addr);
                Ok(Some(Pv::Place(out)))
            }
            // The inverse mixing alone: a round with no substitution.
            "aesimc" => {
                let s = self.mem(args[0])?;
                let out = self.temp(output)?;
                let b = self.load_bytes(s);
                let coef: [[u8; 4]; 4] = [[14, 11, 13, 9], [9, 14, 11, 13], [13, 9, 14, 11], [11, 13, 9, 14]];
                for c in 0..4 {
                    let a = [b[4 * c], b[4 * c + 1], b[4 * c + 2], b[4 * c + 3]];
                    for (r, row) in coef.iter().enumerate() {
                        let mut acc: Option<Value> = None;
                        for k in 0..4 {
                            let p = self.gf_const_mul(a[k], row[k]);
                            acc = Some(match acc {
                                None => p,
                                Some(x) => self.b.xor(x, p),
                            });
                        }
                        let at = self.offset(out.addr, (4 * c + r) as u64);
                        self.store_imm(acc.unwrap(), at, 1);
                    }
                }
                Ok(Some(Pv::Place(out)))
            }
            // `SubWord` of words 1 and 3, and that rotated, with a round
            // constant.
            "aeskeygenassist" => {
                let rcon = self.const_arg(args[1]).ok_or("a round constant that is not constant")?;
                let s = self.mem(args[0])?;
                let out = self.temp(output)?;
                let table = self.byte_table("epitome.aes.sbox", &sbox());
                let b = self.load_bytes(s);
                let i8t = self.int_t(8);
                for (word, src) in [(0usize, 4usize), (2, 12)] {
                    let sub: Vec<Value> = (0..4).map(|i| self.table_lookup(table, b[src + i])).collect();
                    for i in 0..4 {
                        let at = self.offset(out.addr, (4 * word + i) as u64);
                        self.store_imm(sub[i], at, 1);
                        // Rotated right by a byte, with the constant in byte 0
                        // of the rotated word... (its low byte after the xor).
                        let rot = sub[(i + 1) % 4];
                        let rot = if i == 0 {
                            let c = self.b.const_int(i8t, rcon as i64 & 0xff);
                            self.b.xor(rot, c)
                        } else {
                            rot
                        };
                        let at = self.offset(out.addr, (4 * (word + 1) + i) as u64);
                        self.store_imm(rot, at, 1);
                    }
                }
                Ok(Some(Pv::Place(out)))
            }
            // The carry-less product of a 64-bit half of each.
            "pclmulqdq" => {
                let imm = self.const_arg(args[2]).ok_or("a carry-less multiplication selector that is not constant")?;
                let (a, b) = (self.mem(args[0])?, self.mem(args[1])?);
                let size = self.layout(args[0].ty)?.size;
                let out = self.temp(output)?;
                let i64t = self.int_t(64);
                for g in 0..size / 16 {
                    let (pa, pb) = (self.offset(a, g * 16 + if imm & 1 != 0 { 8 } else { 0 }), self.offset(b, g * 16 + if imm & 16 != 0 { 8 } else { 0 }));
                    let (x, y) = (self.load_imm(i64t, pa, 8), self.load_imm(i64t, pb, 8));
                    let (mut lo, mut hi) = (self.cint(64, 0), self.cint(64, 0));
                    let one = self.cint(64, 1);
                    let zero = self.cint(64, 0);
                    for j in 0..64i64 {
                        let sh = self.cint(64, j);
                        let bit = self.b.lshr(y, sh);
                        let bit = self.b.and(bit, one);
                        let mask = self.b.sub(zero, bit);
                        let low = self.b.shl(x, sh);
                        let low = self.b.and(low, mask);
                        lo = self.b.xor(lo, low);
                        if j > 0 {
                            let up = self.cint(64, 64 - j);
                            let high = self.b.lshr(x, up);
                            let high = self.b.and(high, mask);
                            hi = self.b.xor(hi, high);
                        }
                    }
                    let (po, ph) = (self.offset(out.addr, g * 16), self.offset(out.addr, g * 16 + 8));
                    self.store_imm(lo, po, 8);
                    self.store_imm(hi, ph, 8);
                }
                Ok(Some(Pv::Place(out)))
            }
            // The sign bits of `a & b` and of `!a & b`.
            "vtestz.ps" | "vtestc.ps" | "vtestnzc.ps" | "vtestz.pd" | "vtestc.pd" | "vtestnzc.pd" => {
                let (a, s) = self.vec_arg(args[0])?;
                let (b, _) = self.vec_arg(args[1])?;
                let it = self.int_t(s.esize as u32 * 8);
                let (mut and_any, mut andn_any) = (self.cint(1, 0), self.cint(1, 0));
                let ones = self.b.const_int(it, -1);
                let zero = self.b.const_int(it, 0);
                for i in 0..s.lanes {
                    let (pa, pb) = (self.offset(a, i as u64 * s.esize), self.offset(b, i as u64 * s.esize));
                    let (x, y) = (self.load_imm(it, pa, s.esize), self.load_imm(it, pb, s.esize));
                    let both = self.b.and(x, y);
                    let neg = self.b.icmp(ICmpPred::Slt, both, zero);
                    and_any = self.b.or(and_any, neg);
                    let nx = self.b.xor(x, ones);
                    let only = self.b.and(nx, y);
                    let neg = self.b.icmp(ICmpPred::Slt, only, zero);
                    andn_any = self.b.or(andn_any, neg);
                }
                let t = self.cint(1, 1);
                let zf = self.b.xor(and_any, t);
                let cf = self.b.xor(andn_any, t);
                let r = match &key[..key.find('.').unwrap()] {
                    "vtestz" => zf,
                    "vtestc" => cf,
                    _ => {
                        let (nz, nc) = (self.b.xor(zf, t), self.b.xor(cf, t));
                        self.b.and(nz, nc)
                    }
                };
                let i32t = self.int_t(32);
                let r = self.b.zext(r, i32t);
                scalar(r)
            }
            // Lanes of `a` picked by the control, within each 128 bits.
            "vpermilvar.ps" | "vpermilvar.pd" => {
                let (a, s) = self.vec_arg(args[0])?;
                let (c, sc) = self.vec_arg(args[1])?;
                let out = self.temp(output)?;
                let per = 16 / s.esize as u32;
                for i in 0..s.lanes {
                    let ctl = self.lane_at(c, i, &sc);
                    let idx = if key.ends_with("ps") {
                        let m = self.b.const_int(sc.ety, 3);
                        self.b.and(ctl, m)
                    } else {
                        let one = self.b.const_int(sc.ety, 1);
                        let sh = self.b.lshr(ctl, one);
                        self.b.and(sh, one)
                    };
                    let base = self.offset(a, (i / per * 16) as u64);
                    let at = self.lane_at_dyn(base, idx, &s);
                    let v = self.load_imm(s.ety, at, s.esize);
                    self.set_lane(v, out.addr, i, &s);
                }
                Ok(Some(Pv::Place(out)))
            }
            // Eight lanes picked across the whole vector.
            "permd" | "permps" => {
                let (a, s) = self.vec_arg(args[0])?;
                let (c, sc) = self.vec_arg(args[1])?;
                let out = self.temp(output)?;
                for i in 0..s.lanes {
                    let ctl = self.lane_at(c, i, &sc);
                    let m = self.b.const_int(sc.ety, 7);
                    let idx = self.b.and(ctl, m);
                    let at = self.lane_at_dyn(a, idx, &s);
                    let v = self.load_imm(s.ety, at, s.esize);
                    self.set_lane(v, out.addr, i, &s);
                }
                Ok(Some(Pv::Place(out)))
            }
            // Dot products of lanes selected by the immediate's high bits,
            // broadcast to those its low bits select.
            "dpps" | "dppd" | "dp.ps" | "dp.pd" => {
                let imm = self.const_arg(args[2]).ok_or("a dot product mask that is not constant")?;
                let (a, s) = self.vec_arg(args[0])?;
                let (b, _) = self.vec_arg(args[1])?;
                let out = self.temp(output)?;
                let per = 16 / s.esize as u32;
                let zero = self.b.const_float(s.ety, 0.0);
                for g in 0..s.lanes / per {
                    let mut prods = Vec::new();
                    for i in 0..per {
                        let p = if imm >> (4 + i) & 1 != 0 {
                            let (x, y) = (self.lane_at(a, g * per + i, &s), self.lane_at(b, g * per + i, &s));
                            self.b.binary(BinOp::FMul, x, y)
                        } else {
                            zero
                        };
                        prods.push(p);
                    }
                    let sum = if per == 4 {
                        let l = self.b.binary(BinOp::FAdd, prods[0], prods[1]);
                        let h = self.b.binary(BinOp::FAdd, prods[2], prods[3]);
                        self.b.binary(BinOp::FAdd, l, h)
                    } else {
                        self.b.binary(BinOp::FAdd, prods[0], prods[1])
                    };
                    for i in 0..per {
                        let r = if imm >> i & 1 != 0 { sum } else { zero };
                        self.set_lane(r, out.addr, g * per + i, &s);
                    }
                }
                Ok(Some(Pv::Place(out)))
            }
            // A lane of `b` into one of `a`, then some zeroed.
            "insertps" => {
                let imm = self.const_arg(args[2]).ok_or("an `insertps` selector that is not constant")?;
                let (a, s) = self.vec_arg(args[0])?;
                let (b, _) = self.vec_arg(args[1])?;
                let out = self.temp(output)?;
                self.copy_lanes(out.addr, a, &s);
                let v = self.lane_at(b, ((imm >> 6) & 3) as u32, &s);
                self.set_lane(v, out.addr, ((imm >> 4) & 3) as u32, &s);
                let zero = self.b.const_float(s.ety, 0.0);
                for i in 0..4 {
                    if imm >> i & 1 != 0 {
                        self.set_lane(zero, out.addr, i, &s);
                    }
                }
                Ok(Some(Pv::Place(out)))
            }
            // Sums of absolute differences of 4 bytes, at offsets.
            "mpsadbw" => {
                let imm = self.const_arg(args[2]).ok_or("an `mpsadbw` selector that is not constant")?;
                let (a, sa) = self.vec_arg(args[0])?;
                let (b, _) = self.vec_arg(args[1])?;
                let so = self.simd_shape(output)?;
                let out = self.temp(output)?;
                let i16t = self.int_t(16);
                for g in 0..sa.lanes / 16 {
                    let sel = imm >> (3 * g);
                    let (ao, bo) = (g * 16 + ((sel >> 2) & 1) as u32 * 4, g * 16 + (sel & 3) as u32 * 4);
                    for i in 0..8u32 {
                        let mut acc = self.cint(16, 0);
                        for k in 0..4u32 {
                            let (x, y) = (self.lane_at(a, ao + i + k, &sa), self.lane_at(b, bo + k, &sa));
                            let (x, y) = (self.b.zext(x, i16t), self.b.zext(y, i16t));
                            let c = self.b.icmp(ICmpPred::Ult, x, y);
                            let (hi, lo) = (self.b.select(c, y, x), self.b.select(c, x, y));
                            let d = self.b.sub(hi, lo);
                            acc = self.b.add(acc, d);
                        }
                        self.set_lane(acc, out.addr, g * 8 + i, &so);
                    }
                }
                Ok(Some(Pv::Place(out)))
            }
            // The smallest of eight words, and where it is.
            "phminposuw" => {
                let (a, s) = self.vec_arg(args[0])?;
                let out = self.temp(output)?;
                let mut best = self.lane_at(a, 0, &s);
                let mut at = self.cint(16, 0);
                for i in 1..8u32 {
                    let x = self.lane_at(a, i, &s);
                    let c = self.b.icmp(ICmpPred::Ult, x, best);
                    best = self.b.select(c, x, best);
                    let ci = self.cint(16, i as i64);
                    at = self.b.select(c, ci, at);
                }
                let zero = self.cint(16, 0);
                self.set_lane(best, out.addr, 0, &s);
                self.set_lane(at, out.addr, 1, &s);
                for i in 2..8 {
                    self.set_lane(zero, out.addr, i, &s);
                }
                Ok(Some(Pv::Place(out)))
            }
            // Strings: the index, the mask or a flag of a comparison.
            k if k.starts_with("pcmpestr") || k.starts_with("pcmpistr") => {
                let explicit = k.starts_with("pcmpestr");
                let what = &k[8..9]; // `i` or `m`
                let flag = k[9..].trim_end_matches("128");
                let (a, b) = if explicit { (self.mem(args[0])?, self.mem(args[2])?) } else { (self.mem(args[0])?, self.mem(args[1])?) };
                let imm = self.const_arg(*args.last().unwrap()).ok_or("a string comparison mode that is not constant")?;
                // Given lengths, or "up to a zero".
                let (la, lb) = if explicit { (Some(self.imm(args[1])?), Some(self.imm(args[3])?)) } else { (None, None) };
                let (mask, flags) = self.string_compare(a, b, la, lb, imm);
                let words = imm & 1 != 0;
                let n: i64 = if words { 8 } else { 16 };
                let i32t = self.int_t(32);
                match what {
                    "m" => {
                        let out = self.temp(output)?;
                        let so = self.simd_shape(output)?;
                        let _ = so;
                        let size = 16u64;
                        // Zero, then the bits (as a mask) or each as a lane of ones.
                        for byte in 0..size {
                            let z = self.cint(8, 0);
                            let at = self.offset(out.addr, byte);
                            self.store_imm(z, at, 1);
                        }
                        if imm & 0x40 == 0 {
                            let i16t = self.int_t(16);
                            let m = self.b.trunc(mask, i16t);
                            self.store_imm(m, out.addr, 2);
                        } else {
                            let esize: u64 = if words { 2 } else { 1 };
                            let et = self.int_t(esize as u32 * 8);
                            for j in 0..n {
                                let sh = self.cint(32, j);
                                let bit = self.b.lshr(mask, sh);
                                let one = self.cint(32, 1);
                                let bit = self.b.and(bit, one);
                                let i1t = self.int_t(1);
                                let bit1 = self.b.trunc(bit, i1t);
                                let v = self.b.sext(bit1, et);
                                let at = self.offset(out.addr, j as u64 * esize);
                                self.store_imm(v, at, esize);
                            }
                        }
                        Ok(Some(Pv::Place(out)))
                    }
                    _ => match flag {
                        "" => {
                            // The index of the lowest (or highest) bit, or `n`.
                            let mut r = self.cint(32, n);
                            if imm & 0x40 == 0 {
                                for j in (0..n).rev() {
                                    let sh = self.cint(32, j);
                                    let bit = self.b.lshr(mask, sh);
                                    let one = self.cint(32, 1);
                                    let bit = self.b.and(bit, one);
                                    let z32 = self.cint(32, 0);
                                    let set = self.b.icmp(ICmpPred::Ne, bit, z32);
                                    let cj = self.cint(32, j);
                                    r = self.b.select(set, cj, r);
                                }
                            } else {
                                for j in 0..n {
                                    let sh = self.cint(32, j);
                                    let bit = self.b.lshr(mask, sh);
                                    let one = self.cint(32, 1);
                                    let bit = self.b.and(bit, one);
                                    let z32 = self.cint(32, 0);
                                    let set = self.b.icmp(ICmpPred::Ne, bit, z32);
                                    let cj = self.cint(32, j);
                                    r = self.b.select(set, cj, r);
                                }
                            }
                            scalar(r)
                        }
                        f => {
                            let [cf, zf, sf, of] = flags;
                            let r = match f {
                                "c" => cf,
                                "z" => zf,
                                "s" => sf,
                                "o" => of,
                                _ => {
                                    let t = self.cint(1, 1);
                                    let (ncf, nzf) = (self.b.xor(cf, t), self.b.xor(zf, t));
                                    self.b.and(ncf, nzf)
                                }
                            };
                            let r = self.b.zext(r, i32t);
                            scalar(r)
                        }
                    },
                }
            }
            // `pdep`, `pext` and `bzhi`.
            "pdep.32" | "pdep.64" | "pext.32" | "pext.64" | "bzhi.32" | "bzhi.64" => {
                let bits: u32 = if key.ends_with("64") { 64 } else { 32 };
                let t = self.int_t(bits);
                let (x, m) = (self.imm(args[0])?, self.imm(args[1])?);
                let one = self.b.const_int(t, 1);
                if key.starts_with("bzhi") {
                    let i = {
                        let mask = self.b.const_int(t, 0xff);
                        self.b.and(m, mask)
                    };
                    let width = self.b.const_int(t, bits as i64);
                    let big = self.b.icmp(ICmpPred::Uge, i, width);
                    let sh = self.b.shl(one, i);
                    let low = self.b.sub(sh, one);
                    let kept = self.b.and(x, low);
                    let r = self.b.select(big, x, kept);
                    return scalar(r);
                }
                let mut r = self.b.const_int(t, 0);
                let mut k = self.b.const_int(t, 0);
                let deposit = key.starts_with("pdep");
                for pos in 0..bits as i64 {
                    let p = self.b.const_int(t, pos);
                    let mb = self.b.lshr(m, p);
                    let mb = self.b.and(mb, one);
                    if deposit {
                        let sb = self.b.lshr(x, k);
                        let sb = self.b.and(sb, one);
                        let bit = self.b.and(sb, mb);
                        let bit = self.b.shl(bit, p);
                        r = self.b.or(r, bit);
                    } else {
                        let sb = self.b.lshr(x, p);
                        let sb = self.b.and(sb, one);
                        let bit = self.b.and(sb, mb);
                        let bit = self.b.shl(bit, k);
                        r = self.b.or(r, bit);
                    }
                    k = self.b.add(k, mb);
                }
                scalar(r)
            }
            // Singles to halves, rounded to nearest.
            "vcvtps2ph" => {
                let (a, sa) = self.vec_arg(args[0])?;
                let so = self.simd_shape(output)?;
                let out = self.temp(output)?;
                let half = self.b.module().types.half();
                let i16t = self.int_t(16);
                for i in 0..so.lanes {
                    let r = if i < sa.lanes {
                        let x = self.lane_at(a, i, &sa);
                        let h = self.b.cast(CastOp::FPTrunc, x, half);
                        self.b.bitcast(h, i16t)
                    } else {
                        self.cint(16, 0)
                    };
                    self.set_lane(r, out.addr, i, &so);
                }
                Ok(Some(Pv::Place(out)))
            }
            // A load, loads where the mask says (zero elsewhere), stores likewise.
            "ldu.dq" => {
                let p = self.imm(args[0])?;
                let out = self.temp(output)?;
                let size = self.layout(output)?.size;
                for byte in 0..size {
                    let i8t = self.int_t(8);
                    let src = self.offset(p, byte);
                    let v = self.load_imm(i8t, src, 1);
                    let at = self.offset(out.addr, byte);
                    self.store_imm(v, at, 1);
                }
                Ok(Some(Pv::Place(out)))
            }
            k if k.starts_with("maskload.") => {
                let p = self.imm(args[0])?;
                let (m, sm) = self.vec_arg(args[1])?;
                let so = self.simd_shape(output)?;
                let out = self.temp(output)?;
                let zero = if let crate::ty::TyKind::Float(_) = self.cx.tcx.kind(so.elem) { self.b.const_float(so.ety, 0.0) } else { self.b.const_int(so.ety, 0) };
                for i in 0..so.lanes {
                    let set = self.lane_msb(m, i, &sm);
                    let at = self.offset(p, i as u64 * so.esize);
                    let v = self.load_imm(so.ety, at, so.esize);
                    let r = self.b.select(set, v, zero);
                    self.set_lane(r, out.addr, i, &so);
                }
                Ok(Some(Pv::Place(out)))
            }
            k if k.starts_with("maskstore.") => {
                let p = self.imm(args[0])?;
                let (m, sm) = self.vec_arg(args[1])?;
                let (v, sv) = self.vec_arg(args[2])?;
                for i in 0..sv.lanes {
                    let set = self.lane_msb(m, i, &sm);
                    let x = self.lane_at(v, i, &sv);
                    let at = self.offset(p, i as u64 * sv.esize);
                    // Stored where set; elsewhere what is there is stored back.
                    let old = self.load_imm(sv.ety, at, sv.esize);
                    let r = self.b.select(set, x, old);
                    self.store_imm(r, at, sv.esize);
                }
                Ok(Some(Pv::Val(self.unit())))
            }
            // `maskmovdqu`: bytes of `a` stored where `mask`'s top bit is set.
            "maskmov.dqu" => {
                let (a, s) = self.vec_arg(args[0])?;
                let (m, _) = self.vec_arg(args[1])?;
                let p = self.imm(args[2])?;
                for i in 0..s.lanes {
                    let set = self.lane_msb(m, i, &s);
                    let x = self.lane_at(a, i, &s);
                    let at = self.offset(p, i as u64);
                    let old = self.load_imm(s.ety, at, 1);
                    let r = self.b.select(set, x, old);
                    self.store_imm(r, at, 1);
                }
                Ok(Some(Pv::Val(self.unit())))
            }
            // Gathers: lanes loaded from `base + index * scale` where the
            // mask's top bit is set, else from the source.
            k if k.starts_with("gather.") => {
                let (src, ss) = self.vec_arg(args[0])?;
                let base = self.imm(args[1])?;
                let (idx, si) = self.vec_arg(args[2])?;
                let (m, sm) = self.vec_arg(args[3])?;
                let scale = self.imm(args[4])?;
                let so = self.simd_shape(output)?;
                let out = self.temp(output)?;
                let i64t = self.int_t(64);
                let scale = self.int_to(scale, i64t, false);
                let i8p = self.i8t();
                let zero = if let crate::ty::TyKind::Float(_) = self.cx.tcx.kind(so.elem) { self.b.const_float(so.ety, 0.0) } else { self.b.const_int(so.ety, 0) };
                for i in 0..so.lanes {
                    if i >= si.lanes {
                        self.set_lane(zero, out.addr, i, &so);
                        continue;
                    }
                    let set = self.lane_msb(m, i, &sm);
                    let ix = self.lane_at(idx, i, &si);
                    let ix = self.int_to(ix, i64t, true);
                    let off = self.b.mul(ix, scale);
                    let at = self.b.gep(i8p, base, &[off]);
                    // Loaded only if the lane is set: a lane that is not may
                    // have an index that points nowhere.
                    let safe = self.scratch_lane(&so)?;
                    let at = self.b.select(set, at, safe);
                    let v = self.load_imm(so.ety, at, so.esize);
                    let old = self.lane_at(src, i, &ss);
                    let r = self.b.select(set, v, old);
                    self.set_lane(r, out.addr, i, &so);
                }
                Ok(Some(Pv::Place(out)))
            }
            _ => self.target_intrinsic_avx512(key, args, output),
        }
    }
}

// (`FCmpPred` is used by the string and vector code through the builder.)
#[allow(dead_code)]
fn _unused(_: FCmpPred) {}
