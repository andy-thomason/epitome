//! C types and their layout (x86-64 System V: LP64).
//!
//! Types are interned: `CTy` is an index, and equal types are the same
//! index. A qualified type (`const int`) is a different index from `int`
//! but has the same `kind`, so code that looks at what a type is does not
//! see the qualifiers; `unqual` and `quals` do. They change no code
//! generated, but decide what is a constraint violation (assignment to a
//! `const`, a pointer that drops a qualifier) and which `_Generic`
//! association matches.
//! `char` is `Int { 8, signed }`, as on x86, and `long long` is `long`.

use crate::pp::{FxMap, Sym};

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CTy(pub u32);

#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub enum TyKind {
    Void,
    Bool,
    Int { bits: u8, signed: bool },
    Float { bits: u8 },
    Ptr(CTy),
    /// An array; `None` for an incomplete one (`int a[]`).
    Array(CTy, Option<u64>),
    Func(CFunc),
    /// A struct or union, by index into `CTypes::records`.
    Record(u32),
    /// `__bf16`, the 16-bit brain float.
    BFloat,
    /// `_Atomic(T)`: loads and stores of it are atomic.
    Atomic(CTy),
    /// A GNU vector type, `__attribute__((vector_size(N)))`: `n` elements of a scalar type.
    Vector(CTy, u64),
}

#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub struct CFunc {
    pub ret: CTy,
    pub params: Vec<CTy>,
    pub variadic: bool,
}

#[derive(Clone, Debug)]
pub struct Member {
    pub name: Option<Sym>,
    pub ty: CTy,
    pub offset: u64,
    /// For a bit-field: the bit offset from `offset` and the width.
    pub bits: Option<(u32, u32)>,
}

#[derive(Clone, Debug)]
pub struct Record {
    pub name: Option<Sym>,
    pub union: bool,
    /// `None` while incomplete.
    pub members: Option<Vec<Member>>,
    pub size: u64,
    pub align: u64,
}

/// Qualifier bits of a type.
pub const CONST: u8 = 1;
pub const VOLATILE: u8 = 2;
pub const RESTRICT: u8 = 4;
/// Not a qualifier: what makes `long long` a different type from `long`, and plain `char` from
/// `signed char`, which they are the size and signedness of. It stays when the qualifiers are taken
/// off (`unqual`).
pub const DISTINCT: u8 = 8;

/// An array whose length is this or more is a variable length array: the length minus this is an
/// identifier, and the length itself is known in the function that declared it, at run time.
pub const VLA_BASE: u64 = 1 << 40;

pub struct CTypes {
    kinds: Vec<TyKind>,
    /// Each type's qualifier bits, the type of its kind with none, and the type with the qualifiers
    /// off (but the `DISTINCT` bit kept).
    quals: Vec<u8>,
    kbase: Vec<CTy>,
    unq: Vec<CTy>,
    map: FxMap<TyKind, CTy>,
    qmap: FxMap<(CTy, u8), CTy>,
    pub records: Vec<Record>,
}

impl CTypes {
    pub fn new() -> CTypes {
        CTypes { kinds: Vec::new(), quals: Vec::new(), kbase: Vec::new(), unq: Vec::new(), map: FxMap::default(), qmap: FxMap::default(), records: Vec::new() }
    }

    pub fn intern(&mut self, k: TyKind) -> CTy {
        if let Some(&t) = self.map.get(&k) {
            return t;
        }
        let t = CTy(self.kinds.len() as u32);
        self.kinds.push(k.clone());
        self.quals.push(0);
        self.kbase.push(t);
        self.unq.push(t);
        self.map.insert(k, t);
        t
    }

    /// `t` without qualifiers.
    pub fn unqual(&self, t: CTy) -> CTy {
        self.unq[t.0 as usize]
    }

    /// Whether two types are the same, or are structures or unions of one tag with the same members
    /// (C23 makes those compatible, however they were declared).
    pub fn same_or_equivalent_record(&self, a: CTy, b: CTy) -> bool {
        let (a, b) = (self.unqual(a), self.unqual(b));
        if a == b {
            return true;
        }
        let (TyKind::Record(i), TyKind::Record(j)) = (self.kind(a), self.kind(b)) else { return false };
        let (ra, rb) = (&self.records[*i as usize], &self.records[*j as usize]);
        if ra.name.is_none() || ra.name != rb.name || ra.union != rb.union {
            return false;
        }
        match (&ra.members, &rb.members) {
            (Some(x), Some(y)) => {
                x.len() == y.len()
                    && x.iter().zip(y).all(|(p, q)| p.name == q.name && p.bits.map(|t| t.1) == q.bits.map(|t| t.1) && (p.ty == q.ty || (p.ty != a && self.same_or_equivalent_record(p.ty, q.ty))))
            }
            _ => false,
        }
    }

    /// The identifier of a variable length array type (see `VLA_BASE`), if `t` is one.
    pub fn vla_id(&self, t: CTy) -> Option<u32> {
        match self.kind(t) {
            TyKind::Array(_, Some(n)) if *n >= VLA_BASE => Some((*n - VLA_BASE) as u32),
            _ => None,
        }
    }

    /// Whether `t` is, or is an array of, a variable length array.
    pub fn has_vla(&self, t: CTy) -> bool {
        match self.kind(t) {
            TyKind::Array(e, n) => n.map_or(false, |n| n >= VLA_BASE) || self.has_vla(*e),
            _ => false,
        }
    }

    /// `long long`, a type of its own: 64 bits, as `long`.
    pub fn long_long(&mut self, signed: bool) -> CTy {
        let l = self.int(64, signed);
        self.qualified(l, DISTINCT)
    }

    /// The qualifiers of `t` (`CONST`, `VOLATILE`, `RESTRICT`).
    pub fn quals(&self, t: CTy) -> u8 {
        self.quals[t.0 as usize] & (CONST | VOLATILE | RESTRICT)
    }

    /// `t` with the qualifiers `q` added to its own.
    pub fn qualified(&mut self, t: CTy, q: u8) -> CTy {
        // The qualifiers of an array type are those of its elements.
        if let TyKind::Array(e, n) = self.kind(t).clone() {
            if q == 0 {
                return t;
            }
            let e = self.qualified(e, q);
            return self.array(e, n);
        }
        let q = q | self.quals[t.0 as usize];
        let b = self.kbase[t.0 as usize];
        if q == 0 {
            return b;
        }
        if let Some(&x) = self.qmap.get(&(b, q)) {
            return x;
        }
        // The type with the qualifiers off: itself if it has none but the identity bit.
        let ident = if q & DISTINCT == 0 {
            b
        } else if q == DISTINCT {
            CTy(self.kinds.len() as u32)
        } else {
            self.qualified(b, DISTINCT)
        };
        let x = CTy(self.kinds.len() as u32);
        let k = self.kinds[b.0 as usize].clone();
        self.kinds.push(k);
        self.quals.push(q);
        self.kbase.push(b);
        self.unq.push(if ident == x || q == DISTINCT { x } else { ident });
        self.qmap.insert((b, q), x);
        x
    }

    pub fn kind(&self, t: CTy) -> &TyKind {
        &self.kinds[t.0 as usize]
    }

    pub fn void(&mut self) -> CTy {
        self.intern(TyKind::Void)
    }

    pub fn boolean(&mut self) -> CTy {
        self.intern(TyKind::Bool)
    }

    pub fn int(&mut self, bits: u8, signed: bool) -> CTy {
        self.intern(TyKind::Int { bits, signed })
    }

    pub fn float(&mut self, bits: u8) -> CTy {
        self.intern(TyKind::Float { bits })
    }

    pub fn ptr(&mut self, to: CTy) -> CTy {
        self.intern(TyKind::Ptr(to))
    }

    pub fn array(&mut self, of: CTy, n: Option<u64>) -> CTy {
        self.intern(TyKind::Array(of, n))
    }

    pub fn func(&mut self, ret: CTy, params: Vec<CTy>, variadic: bool) -> CTy {
        self.intern(TyKind::Func(CFunc { ret, params, variadic }))
    }

    /// `int`, `unsigned`, `long` and so on.
    pub fn char(&mut self) -> CTy {
        let c = self.int(8, true);
        self.qualified(c, DISTINCT)
    }

    pub fn int32(&mut self) -> CTy {
        self.int(32, true)
    }

    pub fn long(&mut self) -> CTy {
        self.int(64, true)
    }

    pub fn ulong(&mut self) -> CTy {
        self.int(64, false)
    }

    pub fn new_record(&mut self, name: Option<Sym>, union: bool) -> CTy {
        let id = self.records.len() as u32;
        self.records.push(Record { name, union, members: None, size: 0, align: 1 });
        self.intern(TyKind::Record(id))
    }

    // ---- what a type is ----

    pub fn is_void(&self, t: CTy) -> bool {
        matches!(self.kind(t), TyKind::Void)
    }

    pub fn is_integer(&self, t: CTy) -> bool {
        matches!(self.kind(t), TyKind::Bool | TyKind::Int { .. })
    }

    pub fn is_float(&self, t: CTy) -> bool {
        matches!(self.kind(t), TyKind::Float { .. } | TyKind::BFloat)
    }

    /// The type without `_Atomic`.
    pub fn strip_atomic(&self, t: CTy) -> CTy {
        match self.kind(t) {
            TyKind::Atomic(i) => *i,
            _ => t,
        }
    }

    pub fn is_vector(&self, t: CTy) -> bool {
        matches!(self.kind(t), TyKind::Vector(..))
    }

    pub fn is_arith(&self, t: CTy) -> bool {
        self.is_integer(t) || self.is_float(t)
    }

    pub fn is_ptr(&self, t: CTy) -> bool {
        matches!(self.kind(t), TyKind::Ptr(_))
    }

    pub fn is_scalar(&self, t: CTy) -> bool {
        self.is_arith(t) || self.is_ptr(t)
    }

    pub fn is_record(&self, t: CTy) -> bool {
        matches!(self.kind(t), TyKind::Record(_))
    }

    pub fn is_array(&self, t: CTy) -> bool {
        matches!(self.kind(t), TyKind::Array(..))
    }

    pub fn is_func(&self, t: CTy) -> bool {
        matches!(self.kind(t), TyKind::Func(_))
    }

    pub fn is_signed(&self, t: CTy) -> bool {
        matches!(self.kind(t), TyKind::Int { signed: true, .. })
    }

    pub fn pointee(&self, t: CTy) -> Option<CTy> {
        match self.kind(t) {
            TyKind::Ptr(p) => Some(*p),
            TyKind::Array(e, _) => Some(*e),
            _ => None,
        }
    }

    pub fn record(&self, t: CTy) -> Option<&Record> {
        match self.kind(t) {
            TyKind::Record(id) => Some(&self.records[*id as usize]),
            _ => None,
        }
    }

    /// The size and alignment in bytes. `None` for a type with no size.
    pub fn size_align(&self, t: CTy) -> Option<(u64, u64)> {
        Some(match self.kind(t) {
            TyKind::Void | TyKind::Func(_) => return None,
            TyKind::Bool => (1, 1),
            TyKind::Int { bits, .. } => {
                let b = (*bits as u64) / 8;
                (b, b)
            }
            TyKind::Float { bits } => match bits {
                80 => (16, 16),
                b => ((*b as u64) / 8, (*b as u64) / 8),
            },
            TyKind::BFloat => (2, 2),
            TyKind::Atomic(t) => self.size_align(*t)?,
            TyKind::Vector(e, n) => {
                let (s, _) = self.size_align(*e)?;
                (s * n, (s * n).next_power_of_two().min(64))
            }
            TyKind::Ptr(_) => (8, 8),
            TyKind::Array(e, n) => {
                let (s, a) = self.size_align(*e)?;
                let n = (*n)?;
                if n >= VLA_BASE {
                    return None;
                }
                (s * n, a)
            }
            TyKind::Record(id) => {
                let r = &self.records[*id as usize];
                r.members.as_ref()?;
                (r.size, r.align)
            }
        })
    }

    pub fn size_of(&self, t: CTy) -> Option<u64> {
        self.size_align(t).map(|x| x.0)
    }

    /// Fix the members of an incomplete record, working out the layout.
    /// A bit-field takes bits from the storage unit of its declared type.
    pub fn complete_record(&mut self, t: CTy, members: Vec<Member>, packed: bool) {
        self.complete_record_aligned(t, members, packed, &[]);
    }

    /// `complete_record`, where member `i` has at least `aligns[i]` alignment (an `alignas`; 0 or
    /// missing for none).
    pub fn complete_record_aligned(&mut self, t: CTy, mut members: Vec<Member>, packed: bool, aligns: &[u64]) {
        let TyKind::Record(id) = self.kind(t).clone() else { return };
        let union = self.records[id as usize].union;
        let (mut size, mut align) = (0u64, 1u64);
        // The bit position, from the start, of the next bit-field.
        let mut bitpos: u64 = 0;
        for (k, m) in members.iter_mut().enumerate() {
            let (msize, malign) = self.size_align(m.ty).unwrap_or((0, 1));
            let malign = if packed { 1 } else { malign }.max(aligns.get(k).copied().unwrap_or(0));
            match m.bits {
                Some((_, width)) if !union => {
                    let unit = (msize * 8).max(1);
                    let w = width as u64;
                    if w == 0 {
                        bitpos = bitpos.div_ceil(unit) * unit;
                        m.offset = bitpos / 8;
                        m.bits = Some((0, 0));
                        continue;
                    }
                    // Move to the next unit if the field would cross a boundary of its type.
                    if (bitpos / unit) != ((bitpos + w - 1) / unit) && !packed {
                        bitpos = bitpos.div_ceil(unit) * unit;
                    }
                    let unit_start = (bitpos / unit) * unit;
                    m.offset = unit_start / 8;
                    m.bits = Some(((bitpos - unit_start) as u32, width));
                    bitpos += w;
                    align = align.max(malign);
                    size = size.max(bitpos.div_ceil(8));
                }
                Some((_, _)) => {
                    m.offset = 0;
                    m.bits = Some((0, m.bits.unwrap().1));
                    align = align.max(malign);
                    size = size.max(msize);
                }
                None => {
                    if union {
                        m.offset = 0;
                        size = size.max(msize);
                    } else {
                        let at = (bitpos.div_ceil(8)).div_ceil(malign) * malign;
                        m.offset = at;
                        bitpos = (at + msize) * 8;
                        size = at + msize;
                    }
                    align = align.max(malign);
                }
            }
        }
        let size = size.div_ceil(align) * align;
        let r = &mut self.records[id as usize];
        r.members = Some(members);
        r.size = size;
        r.align = align;
    }

    /// The member `name` of record `t`, looking into anonymous members. Returns
    /// the member and the offset from the start of `t`.
    pub fn find_member(&self, t: CTy, name: Sym) -> Option<(Member, u64)> {
        let r = self.record(t)?;
        for m in r.members.as_ref()? {
            if m.name == Some(name) {
                return Some((m.clone(), m.offset));
            }
            if m.name.is_none() && m.bits.is_none() {
                if let Some((inner, off)) = self.find_member(m.ty, name) {
                    return Some((inner, m.offset + off));
                }
            }
        }
        None
    }
}
