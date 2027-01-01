//! A static's initial bytes, worked out at compile time by running the
//! function lowering made to compute its value (`lower_static_init`) over
//! the IR: memory as bytes (stack slots, and globals as their
//! initialisers give them), with the addresses of globals kept as
//! relocations; integer arithmetic, comparisons, casts and control flow;
//! and calls of functions with bodies, followed through. When it reaches
//! its end, what it stored in the static is the static's initialiser, a
//! constant, and nothing need run at start-up. That is what a
//! `#[thread_local]` static needs: each thread's copy starts as that
//! image. Anything else (floating point, atomics, a call of a function
//! with no body, an instruction budget spent) gives up, and the function
//! runs at start-up as before.

use crate::hash::FastSet;
use epitome_ir::layout::DataLayout;
use epitome_ir::module::{BinOp, CastOp, ConstExpr, ConstId, ConstKind, Constant, FCmpPred, Function, GlobalId, GlobalKind, ICmpPred, Linkage, Module, Op, Value};
use epitome_ir::types::{Type, TypeId};
use std::collections::BTreeMap;

/// What a pointer points into.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Base {
    /// A block of memory of the run (a stack slot, or a global's copy).
    Mem(usize),
    /// A global whose contents the run does not touch (a function).
    Global(GlobalId),
}

#[derive(Clone, Copy, Debug)]
enum V {
    Int(u128),
    /// An address: into `Base` at an offset, or (no base) a plain number
    /// (null is 0).
    Ptr(Option<Base>, i64),
    /// What a `with.overflow` intrinsic gives: the result and whether it
    /// overflowed.
    Checked(u128, bool),
}

/// A block of memory: its bytes, and where it holds addresses.
struct Mem {
    bytes: Vec<u8>,
    ptrs: BTreeMap<u64, (Base, i64)>,
    /// The global it is the copy of, if any.
    global: Option<GlobalId>,
    writable: bool,
    /// Which bytes have been written.
    init: Vec<bool>,
    /// Its alignment, if known (0 if not).
    align: u64,
    /// Made by an `alloca`, and whether its frame has returned.
    stack: bool,
    dead: bool,
    /// Bytes that are part of a pointer cut in two by a copy.
    frags: Vec<u64>,
    /// Where a `TypeId` lies (16 bytes from each): not bytes to read as integers.
    tid: Vec<u64>,
    /// Made by `const_allocate` (1), and once `const_make_global` has been
    /// called on it (2).
    heap: u8,
}

/// What a run leaves: the value, and the memory it points to that is not
/// a global of its own.
pub(crate) struct Image {
    /// The value first.
    pub allocs: Vec<Alloc>,
}

/// A block of an image: its bytes, and at each offset that holds an
/// address, what it is the address of and an addend.
pub(crate) struct Alloc {
    pub bytes: Vec<u8>,
    /// Which bytes were written (empty: all).
    pub init: Vec<bool>,
    /// Its alignment, if known (0 if not).
    pub align: u64,
    pub ptrs: Vec<(u64, Ref, i64)>,
    /// A block of stack memory whose function has returned.
    pub dead: bool,
    /// Where a `TypeId` lies (16 bytes from each).
    pub tid: Vec<u64>,
}

#[derive(Clone)]
pub(crate) enum Ref {
    /// Another block of the image.
    Alloc(usize),
    Global(GlobalId),
    /// A function or static, by name: in an image for another module.
    Named(String),
}

struct Run<'m> {
    m: &'m Module,
    dl: DataLayout,
    mems: Vec<Mem>,
    globals: BTreeMap<GlobalId, usize>,
    target: GlobalId,
    /// Statics whose values are not worked out yet: they cannot be read.
    pending: &'m FastSet<GlobalId>,
    /// The `static mut`s, which a constant may not read.
    mutable: Option<&'m FastSet<GlobalId>>,
    steps: usize,
    depth: usize,
    /// The variable arguments of each call in progress, and the lists `va_start` made of them (by where the `VaList` is).
    va_frames: Vec<Vec<V>>,
    va_lists: Vec<Option<(Vec<V>, usize)>>,
    /// What the run panicked with, if it did.
    panic: Option<String>,
    at: Option<(u64, u32, u32)>,
    /// Where the calls in progress are, by depth.
    sites: Vec<(usize, (u64, u32, u32))>,
}

/// Why a run gave no value.
pub(crate) enum Stop {
    /// It panicked (or overflowed): an error in a constant. With it, if the
    /// panic was told where it was: the file's name hashed, line, column.
    Panic(String, Option<(u64, u32, u32)>),
    /// It does something the evaluator cannot.
    Unsupported,
}

/// The hashes of the types a program names with `TypeId::of`.
pub(crate) static TYPE_IDS: std::sync::LazyLock<std::sync::Mutex<std::collections::HashSet<u128>>> = std::sync::LazyLock::new(Default::default);

const BUDGET: usize = 20_000_000;
/// The largest value or block of memory a run makes.
pub(crate) const LARGEST: u64 = 1 << 26;
const DEPTH: usize = 256;

/// What a run is of.
pub(crate) struct Job<'a> {
    /// A `void()` function storing a value in `target`, of `size` bytes.
    pub init: GlobalId,
    pub target: GlobalId,
    pub size: u64,
    pub pending: &'a FastSet<GlobalId>,
    /// The `static mut`s: reading one is an error in a constant.
    pub mutable: Option<&'a FastSet<GlobalId>>,
    /// For an image to be used in another module: the statics, which are
    /// referred to by name, as functions are; other memory is copied.
    pub portable: Option<&'a FastSet<GlobalId>>,
}

/// Runs `job.init` and gives what it leaves in its target.
pub(crate) fn run(m: &Module, job: Job) -> Result<Image, Stop> {
    if job.size > LARGEST {
        return Err(Stop::Unsupported);
    }
    let dl = DataLayout::parse(&String::from_utf8_lossy(m.data_layout.as_deref().unwrap_or_default())).map_err(|_| Stop::Unsupported)?;
    let mut r = Run { m, dl, mems: Vec::new(), globals: BTreeMap::new(), target: job.target, pending: job.pending, mutable: job.mutable, steps: 0, depth: 0, va_frames: Vec::new(), va_lists: Vec::new(), panic: None, at: None, sites: Vec::new() };
    let t = r.mems.len();
    r.mems.push(Mem { bytes: vec![0; job.size as usize], ptrs: BTreeMap::new(), global: Some(job.target), writable: true, init: vec![false; job.size as usize], align: 0, stack: false, dead: false, frags: Vec::new(), tid: Vec::new(), heap: 0 });
    r.globals.insert(job.target, t);
    if r.call(job.init, Vec::new()).is_none() {
        // An error in what the program's own code calls is where its
        // outermost call is, unless it says where itself, in that file.
        let at = match (r.at, r.sites.first()) {
            (Some(a), Some(s)) if a.0 == s.1.0 => Some(a),
            (_, Some(s)) => Some(s.1),
            (a, None) => a,
        };
        return Err(r.panic.take().map_or(Stop::Unsupported, |why| Stop::Panic(why, at)));
    }
    let img = r.export(t, job.portable).ok_or(Stop::Unsupported)?;
    if let Some(why) = r.heap_leak(t) {
        return Err(Stop::Panic(why, None));
    }
    Ok(img)
}

impl Run<'_> {
    /// Why the heap memory the final value (block `t`) points to is not
    /// allowed there: freed, or never made global.
    fn heap_leak(&self, t: usize) -> Option<String> {
        let mut seen = vec![t];
        let mut k = 0;
        while k < seen.len() {
            for &(b, _) in self.mems[seen[k]].ptrs.values() {
                if let Base::Mem(i) = b
                    && !seen.contains(&i)
                {
                    seen.push(i);
                }
            }
            k += 1;
        }
        seen.iter().find_map(|&i| {
            let m = &self.mems[i];
            (m.heap != 0 && m.dead)
                .then(|| "encountered a dangling reference (use-after-free)".to_string())
                .or_else(|| (m.heap == 1).then(|| "encountered `const_allocate` pointer in final value that was not made global".to_string()))
        })
    }

    /// The image of block `t` and all it points to.
    fn export(&self, t: usize, portable: Option<&FastSet<GlobalId>>) -> Option<Image> {
        let mut blocks = vec![t];
        let mut allocs = Vec::new();
        let name = |g: GlobalId| self.m.global(g).name.clone().map(Ref::Named);
        while allocs.len() < blocks.len() {
            let mem = &self.mems[blocks[allocs.len()]];
            let mut ptrs = Vec::new();
            for (&off, &(b, add)) in &mem.ptrs {
                let add = if add & FROZEN != 0 && add > 0 { add & !FROZEN } else { add };
                let to = match b {
                    Base::Global(g) if g == self.target => Ref::Alloc(0),
                    Base::Global(g) => match portable {
                        Some(_) => name(g)?,
                        None => Ref::Global(g),
                    },
                    Base::Mem(i) => match (self.mems[i].global, portable) {
                        (Some(g), None) if g != self.target => Ref::Global(g),
                        (Some(g), Some(statics)) if g != self.target && statics.contains(&g) => name(g)?,
                        _ => Ref::Alloc(blocks.iter().position(|&x| x == i).unwrap_or_else(|| {
                            blocks.push(i);
                            blocks.len() - 1
                        })),
                    },
                };
                ptrs.push((off, to, add));
            }
            allocs.push(Alloc { bytes: mem.bytes.clone(), init: mem.init.clone(), align: mem.align, ptrs, dead: mem.dead, tid: mem.tid.clone() });
        }
        Some(Image { allocs })
    }
}

/// The image's value as a constant, making a global named after `name` for
/// each other block of it: `None` if it names something `m` lacks.
pub(crate) fn constant(m: &mut Module, img: &Image, name: &str) -> Option<ConstId> {
    let i8t = m.types.int(8);
    let mut globals = Vec::new();
    for (i, a) in img.allocs.iter().enumerate().skip(1) {
        let ty = m.types.array(a.bytes.len() as u64, i8t);
        let zero = m.const_zero(ty);
        globals.push(epitome_ir::module::Global::builder(&format!("{name}.alloc{i}")).init(zero).align(16).linkage(Linkage::Internal).build(m));
    }
    // (The value itself has no global: one pointing at itself gives up.)
    for (i, a) in img.allocs.iter().enumerate().skip(1) {
        let c = block(m, a, &globals)?;
        let ty = m.consts.get(c).ty;
        if let GlobalKind::Variable(v) = &mut m.globals[globals[i - 1].index()].kind {
            v.ty = ty;
            v.init = Some(c);
        }
    }
    block(m, img.allocs.first()?, &globals)
}

/// A block as a constant: a packed struct of its bytes and addresses (or
/// just its bytes), long runs of zeros as `zeroinitializer` (all zeros, a
/// static goes in `.bss`).
fn block(m: &mut Module, img: &Alloc, globals: &[GlobalId]) -> Option<ConstId> {
    let mut fields = Vec::new();
    let mut at = 0u64;
    for (off, to, add) in &img.ptrs {
        let (off, add) = (*off, *add);
        let g = match to {
            Ref::Alloc(i) => *globals.get(i.checked_sub(1)?)?,
            Ref::Global(g) => *g,
            Ref::Named(n) => m.find_global(n)?,
        };
        bytes(m, &img.bytes[at as usize..off as usize], &mut fields);
        let ptr = m.types.ptr(0);
        let i8t = m.types.int(8);
        let base = m.consts.intern(Constant { ty: ptr, kind: ConstKind::Global(g) });
        let c = if add == 0 {
            base
        } else {
            let i64t = m.types.int(64);
            let k = m.consts.intern(Constant::int(&m.types, i64t, add));
            m.consts.intern(Constant {
                ty: ptr,
                kind: ConstKind::Expr(ConstExpr::Gep { flags: Default::default(), inrange: None, source_ty: i8t, ptr: base, indices: vec![k].into() }),
            })
        };
        fields.push(c);
        at = off + 8;
    }
    bytes(m, &img.bytes[(at as usize).min(img.bytes.len())..], &mut fields);
    if fields.is_empty() {
        let i8t = m.types.int(8);
        let ty = m.types.array(0, i8t);
        return Some(m.consts.intern(Constant { ty, kind: ConstKind::Bytes(Vec::new()) }));
    }
    if fields.len() == 1 {
        return Some(fields[0]);
    }
    let tys: Vec<TypeId> = fields.iter().map(|&c| m.consts.get(c).ty).collect();
    let ty = m.types.intern(Type::Struct { packed: true, fields: tys.into() });
    Some(m.consts.intern(Constant { ty, kind: ConstKind::Struct(fields) }))
}

/// Runs of zeros at least this long are `zeroinitializer`.
const ZEROS: usize = 64;

/// `b` as constants pushed on `out`: `[N x i8]` arrays, of its bytes or
/// (for a long run of zeros) `zeroinitializer`.
fn bytes(m: &mut Module, b: &[u8], out: &mut Vec<ConstId>) {
    let i8t = m.types.int(8);
    let mut piece = |m: &mut Module, b: &[u8], zero: bool| {
        let ty = m.types.array(b.len() as u64, i8t);
        let kind = if zero { ConstKind::Zero } else { ConstKind::Bytes(b.to_vec()) };
        out.push(m.consts.intern(Constant { ty, kind }));
    };
    let mut start = 0;
    let mut i = 0;
    while i < b.len() {
        if b[i] != 0 {
            i += 1;
            continue;
        }
        let end = b[i..].iter().position(|&x| x != 0).map_or(b.len(), |n| i + n);
        // A long run, or all there is: its own piece.
        if end - i >= ZEROS || (i == start && end == b.len()) {
            if i > start {
                piece(m, &b[start..i], false);
            }
            piece(m, &b[i..end], true);
            start = end;
        }
        i = end;
    }
    if start < b.len() {
        piece(m, &b[start..], false);
    }
}

fn mask(v: u128, bits: u32) -> u128 {
    if bits >= 128 { v } else { v & ((1u128 << bits) - 1) }
}

fn sext(v: u128, bits: u32) -> i128 {
    if bits >= 128 {
        return v as i128;
    }
    let s = 128 - bits;
    ((v << s) as i128) >> s
}

impl<'m> Run<'m> {
    fn ty(&self, t: TypeId) -> &Type {
        self.m.types.get(t)
    }

    fn bits(&self, t: TypeId) -> Option<u32> {
        match self.ty(t) {
            Type::Int(n) => Some(*n),
            Type::Ptr(_) => Some(64),
            _ => None,
        }
    }

    fn size(&self, t: TypeId) -> Option<u64> {
        self.dl.alloc_size(&self.m.types, t)
    }

    fn store_size(&self, t: TypeId) -> Option<u64> {
        self.dl.store_size(&self.m.types, t)
    }

    /// The block of memory a global's contents are in, made the first time
    /// from its initialiser (only `target` may be written).
    fn global_mem(&mut self, g: GlobalId) -> Option<Base> {
        if let Some(&i) = self.globals.get(&g) {
            return Some(Base::Mem(i));
        }
        if self.pending.contains(&g) && g != self.target {
            return None;
        }
        let GlobalKind::Variable(v) = &self.m.global(g).kind else { return Some(Base::Global(g)) };
        let size = self.size(v.ty).filter(|&s| s <= LARGEST)? as usize;
        let mut mem = Mem { bytes: vec![0; size], ptrs: BTreeMap::new(), global: Some(g), writable: false, init: vec![true; size], align: v.align.unwrap_or(0), stack: false, dead: false, frags: Vec::new(), tid: Vec::new(), heap: 0 };
        if let Some(c) = v.init {
            self.serialize(c, &mut mem, 0)?;
        } else {
            return Some(Base::Global(g));
        }
        let i = self.mems.len();
        self.mems.push(mem);
        self.globals.insert(g, i);
        Some(Base::Mem(i))
    }

    /// Writes constant `c` into `mem` at `off`.
    fn serialize(&mut self, c: ConstId, mem: &mut Mem, off: u64) -> Option<()> {
        let k = self.m.consts.get(c).clone();
        match &k.kind {
            ConstKind::Undef | ConstKind::Poison => {
                let n = self.size(k.ty).unwrap_or(0) as usize;
                for i in off as usize..(off as usize + n).min(mem.init.len()) {
                    mem.init[i] = false;
                }
                Some(())
            }
            ConstKind::Zero | ConstKind::Null => Some(()),
            ConstKind::Int(a) => {
                let n = self.store_size(k.ty)? as usize;
                let mut v: u128 = 0;
                for (i, w) in a.words().iter().take(2).enumerate() {
                    v |= (*w as u128) << (64 * i);
                }
                for i in 0..n.min(16) {
                    mem.bytes[off as usize + i] = (v >> (8 * i)) as u8;
                }
                Some(())
            }
            ConstKind::Float(bits) => {
                let n = self.store_size(k.ty)? as usize;
                for i in 0..n.min(16) {
                    mem.bytes[off as usize + i] = (bits >> (8 * i)) as u8;
                }
                Some(())
            }
            ConstKind::Bytes(b) => {
                mem.bytes[off as usize..off as usize + b.len()].copy_from_slice(b);
                Some(())
            }
            ConstKind::Array(es) => {
                let Type::Array { elem, .. } = *self.ty(k.ty) else { return None };
                let stride = self.size(elem)?;
                for (i, &e) in es.iter().enumerate() {
                    self.serialize(e, mem, off + i as u64 * stride)?;
                }
                Some(())
            }
            ConstKind::Struct(es) => {
                let Type::Struct { packed, fields } = self.ty(k.ty).clone() else { return None };
                let sl = self.dl.struct_layout(&self.m.types, &fields, packed)?;
                for (i, &e) in es.iter().enumerate() {
                    self.serialize(e, mem, off + sl.offsets[i])?;
                }
                Some(())
            }
            ConstKind::Global(_) | ConstKind::Expr(_) => match self.constant(c)? {
                V::Ptr(Some(b), a) => {
                    mem.ptrs.insert(off, (b, a));
                    Some(())
                }
                V::Ptr(None, a) => {
                    for i in 0..8 {
                        mem.bytes[off as usize + i] = (a >> (8 * i)) as u8;
                    }
                    Some(())
                }
                V::Int(_) | V::Checked(..) => None,
            },
            _ => None,
        }
    }

    /// A constant's value.
    fn constant(&mut self, c: ConstId) -> Option<V> {
        let k = self.m.consts.get(c).clone();
        Some(match &k.kind {
            ConstKind::Int(a) => {
                let mut v: u128 = 0;
                for (i, w) in a.words().iter().take(2).enumerate() {
                    v |= (*w as u128) << (64 * i);
                }
                V::Int(v)
            }
            ConstKind::Float(bits) => V::Int(*bits),
            ConstKind::Null => V::Ptr(None, 0),
            ConstKind::Zero | ConstKind::Undef | ConstKind::Poison => match self.ty(k.ty) {
                Type::Ptr(_) => V::Ptr(None, 0),
                Type::Int(_) | Type::Half | Type::Float | Type::Double | Type::Fp128 => V::Int(0),
                _ => return None,
            },
            ConstKind::Global(g) => {
                // A global the run reads or writes has its block; any
                // other (a function) is a relocation as it is.
                let b = if *g == self.target { Base::Mem(self.globals[g]) } else { self.global_mem_or_self(*g) };
                V::Ptr(Some(b), 0)
            }
            ConstKind::Expr(ConstExpr::Gep { source_ty, ptr, indices, .. }) => {
                let base = self.constant(*ptr)?;
                let idx: Vec<V> = indices.iter().map(|&i| self.constant(i)).collect::<Option<_>>()?;
                self.gep(base, *source_ty, &idx)?
            }
            ConstKind::Expr(ConstExpr::Cast { op: CastOp::BitCast | CastOp::AddrSpaceCast, value }) => self.constant(*value)?,
            _ => return None,
        })
    }

    /// A global's address as the run sees it: its block if it is a
    /// variable with an initialiser (whose contents may be read), else the
    /// global itself.
    fn global_mem_or_self(&mut self, g: GlobalId) -> Base {
        match &self.m.global(g).kind {
            GlobalKind::Variable(v) if v.init.is_some() => self.global_mem(g).unwrap_or(Base::Global(g)),
            _ => Base::Global(g),
        }
    }

    fn gep(&self, base: V, source_ty: TypeId, idx: &[V]) -> Option<V> {
        let V::Ptr(b, mut off) = base else { return None };
        let int = |v: &V| match v {
            V::Int(x) => Some(*x as i64),
            _ => None,
        };
        let first = int(idx.first()?)?;
        off = off.wrapping_add(first.wrapping_mul(self.size(source_ty)? as i64));
        let mut t = source_ty;
        for i in &idx[1..] {
            let i = int(i)?;
            match self.ty(t).clone() {
                Type::Array { elem, .. } | Type::Vector { elem, .. } => {
                    off = off.wrapping_add(i.wrapping_mul(self.size(elem)? as i64));
                    t = elem;
                }
                Type::Struct { packed, fields } => {
                    let sl = self.dl.struct_layout(&self.m.types, &fields, packed)?;
                    off = off.wrapping_add(*sl.offsets.get(i as usize)? as i64);
                    t = fields[i as usize];
                }
                _ => return None,
            }
        }
        Some(V::Ptr(b, off))
    }

    /// Why a pointer intrinsic (`offset`, `offset_from`) on `args` is
    /// undefined behaviour, if it is.
    fn ptr_check(&self, op: &str, args: &[V]) -> Option<String> {
        let len = |b: Base| match b {
            Base::Mem(i) => Some(self.mems[i].bytes.len() as i128),
            Base::Global(_) => None,
        };
        if op == "site" {
            return None;
        }
        // Whether `n` bytes at `p` can be accessed (and, `init`, read as integers).
        let access = |p: &V, n: u128, init: bool| -> Option<String> {
            if n == 0 {
                return None;
            }
            match *p {
                V::Ptr(None, a) => Some(if a == 0 {
                    format!("memory access failed: attempting to access {n} bytes, but got null pointer")
                } else {
                    format!("memory access failed: attempting to access {n} bytes, but got {a:#x}[noalloc] which is a dangling pointer (it has no provenance)")
                }),
                V::Ptr(Some(Base::Mem(i)), off) => {
                    let mem = &self.mems[i];
                    if off < 0 || off as u128 + n > mem.bytes.len() as u128 {
                        return Some(format!("memory access failed: attempting to access {n} bytes, but got a pointer which is beyond the end of the allocation of size {} bytes", mem.bytes.len()));
                    }
                    let (a, b) = (off as usize, off as usize + n as usize);
                    if init {
                        if mem.init[a..b].iter().any(|&x| !x) {
                            return Some(format!("reading memory at ALLOC[{a:#x}..{b:#x}], but memory is uninitialized at [{a:#x}..{b:#x}], and this operation requires initialized memory"));
                        }
                        if mem.ptrs.range(a.saturating_sub(7) as u64..b as u64).next().is_some() {
                            return Some("unable to turn pointer into integer".into());
                        }
                    }
                    None
                }
                _ => None,
            }
        };
        if op == "typeid" {
            // A `TypeId` compared must hold the hash of some type.
            for p in &args[..2.min(args.len())] {
                if let Some(why) = access(p, 16, true) {
                    return Some(if why.contains("turn pointer") { "invalid `TypeId` value: not all bytes carry type id metadata".into() } else { why });
                }
                if let V::Ptr(Some(Base::Mem(i)), off) = *p {
                    let b = &self.mems[i].bytes[off as usize..off as usize + 16];
                    let h = u128::from_le_bytes(b.try_into().ok()?);
                    if !TYPE_IDS.lock().unwrap().contains(&h) {
                        return Some("invalid `TypeId` value: pointer must point to some allocation".into());
                    }
                }
            }
            return None;
        }
        if let Some(name) = op.strip_prefix("copy.").or_else(|| op.strip_prefix("write.")) {
            let (dst, src, V::Int(count), V::Int(size)) = (args.first()?, args.get(1)?, args.get(2)?, args.get(3)?) else { return None };
            let total = count.checked_mul(*size).filter(|&t| t <= i64::MAX as u128);
            let Some(total) = total else {
                return Some(format!("overflow computing total size of `{name}`"));
            };
            let write = op.starts_with("write.");
            return access(dst, total, false).or_else(|| if write { None } else { access(src, total, false) });
        }
        if op == "compare" {
            let (a, b, V::Int(n)) = (args.first()?, args.get(1)?, args.get(2)?) else { return None };
            return access(a, *n, true).or_else(|| access(b, *n, true));
        }
        if let Some(msg) = op.strip_prefix("fail.") {
            return Some(format!("evaluation panicked: {}", msg.replace('_', " ")));
        }
        match (op, args) {
            ("assume", [V::Int(0)]) => Some("`assume` called with `false`".into()),
            ("offset", [V::Ptr(b, off), V::Int(n), V::Int(size), ..]) => {
                let n = *n as i64 as i128;
                let total = n * *size as i128;
                if total > i64::MAX as i128 || total < i64::MIN as i128 {
                    return Some("overflowing pointer arithmetic: the total offset in bytes does not fit in an `isize`".into());
                }
                if total == 0 {
                    return None;
                }
                let Some(b) = b else {
                    return Some(format!("in-bounds pointer arithmetic failed: attempting to offset pointer by {total} bytes, but got {off:#x}[noalloc] which is a dangling pointer (it has no provenance)"));
                };
                let len = len(*b)?;
                let new = *off as i128 + total;
                if new < 0 {
                    Some("in-bounds pointer arithmetic failed: pointer points to before the beginning of the allocation".into())
                } else if new > len {
                    Some(format!("in-bounds pointer arithmetic failed: pointer is beyond the end of the allocation of size {len} bytes"))
                } else {
                    None
                }
            }
            (_, [V::Ptr(ab, ao), V::Ptr(bb, bo), V::Int(size), ..]) => {
                if ab == bb && ao == bo {
                    return None;
                }
                let same = ab == bb && ab.is_some();
                if !same {
                    return Some(format!("`{op}` called on two different pointers that are not both derived from the same allocation"));
                }
                if let Some(b) = ab {
                    let len = len(*b)?;
                    if !(0..=len).contains(&(*ao as i128)) || !(0..=len).contains(&(*bo as i128)) {
                        return Some(format!("`{op}` called on two different pointers where the memory range between them is not in-bounds of an allocation"));
                    }
                }
                let d = *ao as i128 - *bo as i128;
                if op.ends_with("unsigned") && d < 0 {
                    return Some(format!("`{op}` called when first pointer has smaller offset than second: {ao} < {bo}"));
                }
                (*size != 0 && d % *size as i128 != 0).then(|| format!("exact_div: {d}_isize cannot be divided by {size}_isize without remainder"))
            }
            _ => None,
        }
    }

    /// Why reading a `t` at `p` reads memory that was never written, if
    /// it does (of an integer: a pointer or a float may be copied about).
    /// Why reading a scalar `t` at `p` takes part of a pointer.
    fn partial_pointer(&self, p: V, t: TypeId) -> Option<String> {
        let (i, off) = self.mem_at(p)?;
        if matches!(self.ty(t), Type::Ptr(_)) && self.mems.get(i)?.frags.iter().any(|b| (off..off + 8).contains(b)) && !self.mems[i].ptrs.contains_key(&off) {
            return Some("unable to read parts of a pointer".to_string());
        }
        let Type::Int(bits) = *self.ty(t) else { return None };
        if bits > 64 {
            return None;
        }
        let n = self.store_size(t)?;
        let mem = self.mems.get(i)?;
        if n == 8 && mem.ptrs.contains_key(&off) {
            return None;
        }
        let (&at, _) = mem.ptrs.range(off.saturating_sub(7)..off + n).next()?;
        Some(if at == off && n == 8 { "unable to turn pointer into integer".to_string() } else { "unable to read parts of a pointer".to_string() })
    }

    /// The compile-time heap: `const_allocate`, `const_deallocate` and
    /// `const_make_global`.
    fn heap_op(&mut self, op: &str, args: &[V]) -> Result<Option<V>, String> {
        let int = |i: usize| match args.get(i) {
            Some(&V::Int(x)) => Ok(x),
            _ => Err("unsupported".to_string()),
        };
        let pow2 = |a: u128, what: &str| if a.is_power_of_two() { Ok(()) } else { Err(format!("invalid align passed to `{what}`: {a} is not a power of 2")) };
        match op {
            "const_allocate" => {
                let (size, align) = (int(0)?, int(1)?);
                if align != 0 {
                    pow2(align, "const_allocate")?;
                }
                if size > LARGEST as u128 {
                    return Err("unsupported".into());
                }
                let i = self.mems.len();
                self.mems.push(Mem { bytes: vec![0; size as usize], ptrs: BTreeMap::new(), global: None, writable: true, init: vec![false; size as usize], align: align.max(1) as u64, stack: false, dead: false, frags: Vec::new(), tid: Vec::new(), heap: 1 });
                Ok(Some(V::Ptr(Some(Base::Mem(i)), 0)))
            }
            "const_deallocate" => {
                let (size, align) = (int(1)?, int(2)?);
                if align != 0 {
                    pow2(align, "const_deallocate")?;
                }
                let align = align.max(1);
                let Some(&V::Ptr(b, off)) = args.first() else { return Err("unsupported".into()) };
                // (Memory that is not this run's heap is left alone.)
                let Some(Base::Mem(i)) = b else { return Ok(None) };
                let mem = &mut self.mems[i];
                if mem.heap == 0 || mem.heap == 2 {
                    return Ok(None);
                }
                if mem.dead {
                    return Err("memory access failed: attempting to access 1 bytes, but got a pointer to memory that has been freed, so this pointer is dangling".into());
                }
                if off != 0 {
                    return Err(format!("deallocating ALLOC with a pointer that is not at its start (offset {off})"));
                }
                if mem.bytes.len() as u128 != size || mem.align as u128 != align {
                    return Err(format!("incorrect layout on deallocation: ALLOC has size {} and alignment {}, but gave size {size} and alignment {align}", mem.bytes.len(), mem.align));
                }
                mem.dead = true;
                Ok(None)
            }
            _ => {
                let Some(&p) = args.first() else { return Err("unsupported".into()) };
                let V::Ptr(Some(Base::Mem(i)), _) = p else { return Err("pointer passed to `const_make_global` does not point to a heap allocation".into()) };
                let mem = &mut self.mems[i];
                if mem.heap == 0 {
                    return Err("pointer passed to `const_make_global` does not point to a heap allocation: ALLOC".into());
                }
                if mem.dead {
                    return Err("memory access failed: attempting to access 1 bytes, but got a pointer to memory that has been freed, so this pointer is dangling".into());
                }
                if mem.heap == 2 {
                    return Err("attempting to call `const_make_global` twice on the same allocation ALLOC".into());
                }
                mem.heap = 2;
                mem.writable = false;
                Ok(Some(p))
            }
        }
    }

    /// Why an access at `p` is through a dangling pointer.
    fn dangling(&self, p: V) -> Option<String> {
        match p {
            V::Ptr(None, a) => Some(if a == 0 {
                "memory access failed: attempting to access 1 bytes, but got null pointer".to_string()
            } else {
                format!("memory access failed: attempting to access 1 bytes, but got {a:#x}[noalloc] which is a dangling pointer (it has no provenance)")
            }),
            V::Ptr(Some(Base::Mem(i)), _) if self.mems[i].dead && self.mems[i].heap != 0 => Some("memory access failed: attempting to access 1 bytes, but got a pointer to memory that has been freed, so this pointer is dangling".to_string()),
            V::Ptr(Some(Base::Mem(i)), _) if self.mems[i].dead => Some("memory access failed: pointer to a stack allocation that was already freed, so this pointer is dangling".to_string()),
            _ => None,
        }
    }

    /// Why an access at `p` is to a static the run may not touch: an extern
    /// static, or (for a write) another static's initial value.
    fn forbidden_static(&self, p: V, write: bool) -> Option<String> {
        match p {
            V::Ptr(Some(Base::Global(g)), _) if g != self.target => match &self.m.global(g).kind {
                GlobalKind::Variable(v) if v.init.is_none() => Some("cannot access extern static".to_string()),
                _ => None,
            },
            V::Ptr(Some(Base::Mem(i)), _) if !write && self.mems[i].global.is_some_and(|g| g != self.target && self.mutable.is_some_and(|s| s.contains(&g))) => Some("constant accesses mutable global memory".to_string()),
            V::Ptr(Some(Base::Mem(i)), _) if write && self.mems[i].heap == 2 => Some("writing to ALLOC which is read-only".to_string()),
            V::Ptr(Some(Base::Mem(i)), _) if write => {
                let mem = &self.mems[i];
                match mem.global {
                    Some(g) if g != self.target && !mem.stack => Some("modifying a static's initial value from another static's initializer".to_string()),
                    _ => None,
                }
            }
            _ => None,
        }
    }

    /// Why an access at `p` needing `need`-byte alignment is undefined.
    fn misaligned(&self, p: V, need: u64) -> Option<String> {
        if need <= 1 {
            return None;
        }
        let have = match p {
            V::Ptr(Some(Base::Mem(i)), off) => {
                // (An alignment of 1 is as likely a byte array that lays out
                // something of its own as it is a real one.)
                let a = self.mems[i].align;
                if a <= 1 {
                    return None;
                }
                if off == 0 { a } else { a.min(1u64 << off.trailing_zeros().min(32)) }
            }
            V::Ptr(None, a) if a != 0 => 1u64 << a.trailing_zeros().min(32),
            _ => return None,
        };
        (have < need).then(|| format!("accessing memory based on pointer with alignment {have}, but alignment {need} is required"))
    }

    /// A read of `t` at `p` that runs past the end of its allocation.
    fn out_of_bounds(&self, p: V, t: TypeId) -> Option<String> {
        let V::Ptr(Some(Base::Mem(i)), off) = p else { return None };
        let n = self.store_size(t)?;
        let len = self.mems[i].bytes.len() as u64;
        (n > 0 && (off < 0 || off as u64 + n > len)).then(|| format!("memory access failed: attempting to access {n} bytes, but got a pointer at or beyond the end of the allocation (size {len})"))
    }

    fn uninit_read(&self, p: V, t: TypeId) -> Option<String> {
        let (i, off) = self.mem_at(p)?;
        if !matches!(self.ty(t), Type::Int(n) if *n <= 128) {
            return None;
        }
        let n = self.store_size(t)? as usize;
        let mem = &self.mems[i];
        let flags = mem.init.get(off as usize..off as usize + n)?;
        flags.iter().any(|&b| !b).then(|| format!("reading memory at ALLOC[{off:#x}..{:#x}], but memory is uninitialized at [{off:#x}..{:#x}], and this operation requires initialized memory", off as usize + n, off as usize + n))
    }

    fn mem_at(&self, p: V) -> Option<(usize, u64)> {
        match p {
            V::Ptr(Some(Base::Mem(i)), off) if off >= 0 => Some((i, off as u64)),
            _ => None,
        }
    }

    fn load(&self, p: V, t: TypeId) -> Option<V> {
        let (i, off) = self.mem_at(p)?;
        let n = self.store_size(t)?;
        let mem = &self.mems[i];
        if off + n > mem.bytes.len() as u64 {
            return None;
        }
        if matches!(self.ty(t), Type::Ptr(_)) {
            if let Some(&(b, a)) = mem.ptrs.get(&off) {
                return Some(V::Ptr(Some(b), a));
            }
        }
        // A pointer read as an integer of its size stays a pointer.
        if n == 8 && matches!(self.ty(t), Type::Int(64)) {
            if let Some(&(b, a)) = mem.ptrs.get(&off) {
                return Some(V::Ptr(Some(b), a));
            }
        }
        if mem.ptrs.range(off.saturating_sub(7)..off + n).next().is_some() {
            return None;
        }
        let mut v: u128 = 0;
        for k in 0..n.min(16) {
            v |= (mem.bytes[(off + k) as usize] as u128) << (8 * k);
        }
        Some(match self.ty(t) {
            Type::Ptr(_) => V::Ptr(None, v as i64),
            _ => V::Int(v),
        })
    }

    fn store(&mut self, p: V, t: TypeId, v: V) -> Option<()> {
        let (i, off) = self.mem_at(p)?;
        let n = self.store_size(t)?;
        if !self.mems[i].writable || off + n > self.mems[i].bytes.len() as u64 {
            return None;
        }
        let is_id = n == 16 && matches!(v, V::Int(x) if TYPE_IDS.lock().unwrap().contains(&x));
        let mem = &mut self.mems[i];
        mem.tid.retain(|&o| o + 16 <= off || off + n <= o);
        if is_id {
            mem.tid.push(off);
        }
        let stale: Vec<u64> = mem.ptrs.range(off.saturating_sub(7)..off + n).map(|x| *x.0).collect();
        for s in stale {
            mem.ptrs.remove(&s);
        }
        mem.init[off as usize..(off + n) as usize].fill(true);
        match v {
            V::Checked(..) => return None,
            V::Ptr(Some(b), a) => {
                mem.ptrs.insert(off, (b, a));
                for k in 0..n {
                    mem.bytes[(off + k) as usize] = 0;
                }
            }
            V::Ptr(None, a) => {
                for k in 0..n.min(8) {
                    mem.bytes[(off + k) as usize] = (a >> (8 * k)) as u8;
                }
            }
            V::Int(x) => {
                for k in 0..n.min(16) {
                    mem.bytes[(off + k) as usize] = (x >> (8 * k)) as u8;
                }
            }
        }
        Some(())
    }

    fn fill(&mut self, dst: V, b: u8, n: u64) -> Option<()> {
        let (i, off) = self.mem_at(dst)?;
        let mem = &mut self.mems[i];
        if !mem.writable || off + n > mem.bytes.len() as u64 {
            return None;
        }
        let stale: Vec<u64> = mem.ptrs.range(off.saturating_sub(7)..off + n).map(|x| *x.0).collect();
        for s in stale {
            mem.ptrs.remove(&s);
        }
        mem.bytes[off as usize..(off + n) as usize].fill(b);
        mem.init[off as usize..(off + n) as usize].fill(true);
        Some(())
    }

    fn copy(&mut self, dst: V, src: V, n: u64) -> Option<()> {
        let (di, doff) = self.mem_at(dst)?;
        let (si, soff) = self.mem_at(src)?;
        if !self.mems[di].writable || doff + n > self.mems[di].bytes.len() as u64 || soff + n > self.mems[si].bytes.len() as u64 {
            return None;
        }
        let bytes = self.mems[si].bytes[soff as usize..(soff + n) as usize].to_vec();
        let flags = self.mems[si].init[soff as usize..(soff + n) as usize].to_vec();
        let whole = |o: u64| o >= soff && o + 8 <= soff + n;
        let ptrs: Vec<(u64, (Base, i64))> = self.mems[si].ptrs.range(soff..soff + n).filter(|x| whole(*x.0)).map(|(&o, &p)| (o - soff, p)).collect();
        // Bytes of pointers this copy takes only part of.
        let mut frags: Vec<u64> = self.mems[si].frags.iter().copied().filter(|b| (soff..soff + n).contains(b)).map(|b| b - soff).collect();
        for (&o, _) in self.mems[si].ptrs.range(soff.saturating_sub(7)..soff + n) {
            if !whole(o) {
                frags.extend((o.max(soff)..(o + 8).min(soff + n)).map(|b| b - soff));
            }
        }
        let ids: Vec<u64> = self.mems[si].tid.iter().copied().filter(|&o| o >= soff && o + 16 <= soff + n).map(|o| o - soff + doff).collect();
        let mem = &mut self.mems[di];
        mem.tid.retain(|&o| o + 16 <= doff || doff + n <= o);
        mem.tid.extend(ids);
        let stale: Vec<u64> = mem.ptrs.range(doff.saturating_sub(7)..doff + n).map(|x| *x.0).collect();
        for s in stale {
            // What is left of a pointer written over in part is a fragment.
            if s < doff || s + 8 > doff + n {
                mem.frags.extend((s..s + 8).filter(|b| !(doff..doff + n).contains(b)));
            }
            mem.ptrs.remove(&s);
        }
        mem.frags.retain(|b| !(doff..doff + n).contains(b));
        mem.frags.extend(frags.into_iter().map(|b| b + doff));
        mem.bytes[doff as usize..(doff + n) as usize].copy_from_slice(&bytes);
        mem.init[doff as usize..(doff + n) as usize].copy_from_slice(&flags);
        for (o, p) in ptrs {
            mem.ptrs.insert(doff + o, p);
        }
        Some(())
    }

    fn type_of(&self, f: &Function, v: Value) -> Option<TypeId> {
        Some(match v {
            Value::Local(l) => f.locals[l.index()].ty,
            Value::Const(c) => self.m.consts.get(c).ty,
            Value::Metadata(_) => return None,
        })
    }

    /// The value of `f32` or `f64` bits.
    fn float(&self, t: TypeId, bits: u128) -> Option<f64> {
        Some(match self.ty(t) {
            Type::Float => f32::from_bits(bits as u32) as f64,
            Type::Double => f64::from_bits(bits as u64),
            _ => return None,
        })
    }

    fn float_bits(&self, t: TypeId, v: f64) -> Option<u128> {
        Some(match self.ty(t) {
            Type::Float => (v as f32).to_bits() as u128,
            Type::Double => v.to_bits() as u128,
            _ => return None,
        })
    }

    /// The LLVM intrinsic `name` of `args` (the first of type `t`), giving
    /// a value of type `rt`.
    fn intrinsic(&mut self, name: &str, t: TypeId, rt: TypeId, args: &[V]) -> Option<V> {
        let int = |i: usize| match args.get(i) {
            Some(&V::Int(x)) => Some(x),
            _ => None,
        };
        let op = name.strip_prefix("llvm.")?;
        if matches!(self.ty(t), Type::Float | Type::Double) {
            let x = self.float(t, int(0)?)?;
            let kind = op.split('.').next()?;
            if kind == "fptosi" || kind == "fptoui" {
                return Some(V::Int(saturate(x, kind == "fptosi", self.bits(rt)?)));
            }
            let y = int(1).and_then(|b| self.float(t, b));
            let r = match kind {
                "fabs" => x.abs(),
                "sqrt" => x.sqrt(),
                "floor" => x.floor(),
                "ceil" => x.ceil(),
                "trunc" => x.trunc(),
                "round" => x.round(),
                "roundeven" | "rint" => x.round_ties_even(),
                "copysign" => x.copysign(y?),
                "fma" | "fmuladd" if matches!(self.ty(t), Type::Double) => x.mul_add(y?, self.float(t, int(2)?)?),
                "fma" | "fmuladd" => (x as f32).mul_add(y? as f32, self.float(t, int(2)?)? as f32) as f64,
                "minnum" | "minimumnum" => x.min(y?),
                "maxnum" | "maximumnum" => x.max(y?),
                _ => return None,
            };
            return Some(V::Int(self.float_bits(t, r)?));
        }
        let bits = self.bits(t)?;
        let a = mask(int(0)?, bits);
        let sa = sext(a, bits);
        let kind = op.rsplit_once('.')?.0;
        if let Some(kind) = kind.strip_suffix(".with.overflow") {
            let b = mask(int(1)?, bits);
            let (signed, kind) = kind.split_at(1);
            let over = overflows(&format!("{signed}{kind}"), bits, a, b).is_some();
            let r = match kind {
                "add" => a.wrapping_add(b),
                "sub" => a.wrapping_sub(b),
                _ => a.wrapping_mul(b),
            };
            return Some(V::Checked(mask(r, bits), over));
        }
        let top = if bits >= 128 { u128::MAX } else { (1 << bits) - 1 };
        let (min, max) = (sext(1 << (bits - 1), bits), (top >> 1) as i128);
        let r = match kind {
            "ctpop" => a.count_ones() as u128,
            "ctlz" => (a.leading_zeros() - (128 - bits)) as u128,
            "cttz" => a.trailing_zeros().min(bits) as u128,
            "bswap" => a.swap_bytes() >> (128 - bits),
            "bitreverse" => a.reverse_bits() >> (128 - bits),
            "abs" => sa.wrapping_abs() as u128,
            "umin" => a.min(mask(int(1)?, bits)),
            "umax" => a.max(mask(int(1)?, bits)),
            "smin" => sa.min(sext(int(1)?, bits)) as u128,
            "smax" => sa.max(sext(int(1)?, bits)) as u128,
            "uadd.sat" => a.saturating_add(mask(int(1)?, bits)).min(top),
            "usub.sat" => a.saturating_sub(mask(int(1)?, bits)),
            "sadd.sat" => sa.saturating_add(sext(int(1)?, bits)).clamp(min, max) as u128,
            "ssub.sat" => sa.saturating_sub(sext(int(1)?, bits)).clamp(min, max) as u128,
            "fshl" | "fshr" => {
                let b = mask(int(1)?, bits);
                let s = (mask(int(2)?, bits) % bits as u128) as u32;
                match (kind, s) {
                    ("fshl", 0) => a,
                    ("fshr", 0) => b,
                    ("fshl", s) => a << s | b >> (bits - s),
                    (_, s) => a << (bits - s) | b >> s,
                }
            }
            _ => return None,
        };
        Some(V::Int(mask(r, bits)))
    }

    /// What a call of the panic function `name` says.
    fn panic_message(&mut self, name: &str, args: &[V]) -> String {
        if name == UNREACHABLE {
            return "entering unreachable code".to_string();
        }
        let consts = [
            ("add_overflow", "attempt to add with overflow"),
            ("div_by_zero", "attempt to divide by zero"),
            ("rem_by_zero", "attempt to calculate the remainder with a divisor of zero"),
            ("div_overflow", "attempt to divide with overflow"),
            ("rem_overflow", "attempt to calculate the remainder with overflow"),
        ];
        if let Some(c) = consts.iter().find(|c| name.contains(c.0)) {
            return c.1.to_string();
        }
        if name.contains("panic_bounds_check")
            && let (Some(V::Int(i)), Some(V::Int(n))) = (args.first(), args.get(1))
        {
            return format!("index out of bounds: the length is {n} but the index is {i}");
        }
        // `panic(msg: &str)`, `expect_failed(msg)`: the text, if it is one.
        // `panic_fmt` of a plain string has it as its pointer, then its
        // length times two, plus one.
        if let (Some(&p), Some(&V::Int(n))) = (args.first(), args.get(1))
            && let Some(n) = if name.contains("panic_fmt") { (n & 1 == 1).then_some(n >> 1) } else { Some(n) }
            && n < 4096
            && let Some(text) = self.read(p, n as usize)
            && let Ok(text) = String::from_utf8(text)
        {
            return format!("evaluation panicked: {text}");
        }
        "evaluation panicked".to_string()
    }

    /// Where `p` says, if it points at a `Location`: its global's name
    /// (`location.<file>.<line>.<column>`) tells.
    fn location(&self, p: V) -> Option<(u64, u32, u32)> {
        let g = match p {
            V::Ptr(Some(Base::Mem(i)), 0) => self.mems[i].global?,
            _ => return None,
        };
        let name = self.m.global(g).name.clone()?;
        let name: &str = name.as_ref();
        let mut parts = name.strip_prefix("location.")?.split('.');
        let file = u64::from_str_radix(parts.next()?, 16).ok()?;
        Some((file, parts.next()?.parse().ok()?, parts.next()?.parse().ok()?))
    }

    /// `n` bytes at `p`.
    fn read(&mut self, p: V, n: usize) -> Option<Vec<u8>> {
        let V::Ptr(Some(Base::Mem(i)), o) = p else { return None };
        let o = usize::try_from(o).ok()?;
        Some(self.mems[i].bytes.get(o..o.checked_add(n)?)?.to_vec())
    }

    /// Calls function `g` with `args`: its result, if it gives one.
    /// A `VaList` in memory holds the number of the list it is (from 1), where `va_start` wrote it:
    /// a copy of the bytes is a copy of the handle.
    fn va_write(&mut self, p: V, id: u64) -> Option<()> {
        let (i, off) = self.mem_at(p)?;
        let mem = self.mems.get_mut(i)?;
        if !mem.writable || off + 8 > mem.bytes.len() as u64 {
            return None;
        }
        mem.bytes[off as usize..off as usize + 8].copy_from_slice(&id.to_le_bytes());
        mem.init[off as usize..off as usize + 8].fill(true);
        Some(())
    }

    fn va_read(&self, p: V) -> Option<u64> {
        let (i, off) = self.mem_at(p)?;
        let mem = self.mems.get(i)?;
        if off + 8 > mem.bytes.len() as u64 || !mem.init[off as usize..off as usize + 8].iter().all(|&b| b) {
            return None;
        }
        let id = u64::from_le_bytes(mem.bytes[off as usize..off as usize + 8].try_into().ok()?);
        (id != 0).then_some(id)
    }

    fn call(&mut self, g: GlobalId, args: Vec<V>) -> Option<Option<V>> {
        let GlobalKind::Function(f) = &self.m.global(g).kind else { return None };
        if !f.has_body {
            return None;
        }
        if self.depth >= DEPTH {
            self.panic.get_or_insert_with(|| "reached the configured maximum number of stack frames".to_string());
            return None;
        }
        self.depth += 1;
        let first = self.mems.len();
        self.va_frames.push(args.get(f.params.len()..).map(|x| x.to_vec()).unwrap_or_default());
        let r = self.body(f, args);
        self.va_frames.pop();
        self.depth -= 1;
        for m in &mut self.mems[first..] {
            if m.stack {
                m.dead = true;
            }
        }
        r
    }

    fn body(&mut self, f: &'m Function, args: Vec<V>) -> Option<Option<V>> {
        let mut locals: Vec<Option<V>> = vec![None; f.locals.len()];
        for (i, p) in f.params.iter().enumerate() {
            locals[p.local.index()] = Some(*args.get(i)?);
        }
        let mut block = *f.layout.first()?;
        let mut prev = block;
        loop {
            let mut next = None;
            for &ii in &f.blocks[block.index()].insts {
                self.steps += 1;
                if self.steps > BUDGET {
                    return None;
                }
                let inst = &f.insts[ii.index()];
                let val = |run: &mut Self, locals: &[Option<V>], v: Value| -> Option<V> {
                    match v {
                        Value::Local(l) => locals[l.index()],
                        Value::Const(c) => run.constant(c),
                        Value::Metadata(_) => None,
                    }
                };
                let rty = inst.result.map(|r| f.locals[r.index()].ty);
                let out: Option<V> = match &inst.op {
                    Op::Ret(v) => {
                        return Some(match v {
                            Some(v) => Some(val(self, &locals, *v)?),
                            None => None,
                        });
                    }
                    Op::Br(b) => {
                        next = Some(*b);
                        None
                    }
                    Op::CondBr { cond, then_dest, else_dest } => {
                        let V::Int(c) = val(self, &locals, *cond)? else { return None };
                        next = Some(if c & 1 != 0 { *then_dest } else { *else_dest });
                        None
                    }
                    Op::Switch { value, default, cases } => {
                        let V::Int(x) = val(self, &locals, *value)? else { return None };
                        let mut to = *default;
                        for &(c, b) in cases.iter() {
                            if let V::Int(k) = self.constant(c)?
                                && k == x
                            {
                                to = b;
                            }
                        }
                        next = Some(to);
                        None
                    }
                    Op::Alloca { ty, count, align, .. } => {
                        let n = match count {
                            Some(c) => match val(self, &locals, *c)? {
                                V::Int(n) => n as u64,
                                _ => return None,
                            },
                            None => 1,
                        };
                        let size = self.size(*ty)?.checked_mul(n).filter(|&s| s <= LARGEST)?;
                        let i = self.mems.len();
                        self.mems.push(Mem { bytes: vec![0; size as usize], ptrs: BTreeMap::new(), global: None, writable: true, init: vec![false; size as usize], align: align.map_or(0, |a| a.bytes()), stack: true, dead: false, frags: Vec::new(), tid: Vec::new(), heap: 0 });
                        Some(V::Ptr(Some(Base::Mem(i)), 0))
                    }
                    Op::Load { ptr, atomic: None, align, .. } => {
                        let p = un(val(self, &locals, *ptr)?);
                        if let Some(why) = self.forbidden_static(p, false).or_else(|| self.dangling(p)).or_else(|| self.out_of_bounds(p, rty?)).or_else(|| self.misaligned(p, align.map_or(1, |a| a.bytes()))) {
                            self.panic = Some(why);
                            return None;
                        }
                        if let Some((i, off)) = self.mem_at(p) {
                            let n = self.store_size(rty?)?;
                            if self.mems[i].tid.iter().any(|&o| off < o + 16 && o < off + n && !(off == o && n == 16)) {
                                self.panic = Some("unable to turn pointer into integer".to_string());
                                return None;
                            }
                        }
                        if let Some(why) = self.partial_pointer(p, rty?) {
                            self.panic = Some(why);
                            return None;
                        }
                        if let Some(why) = self.uninit_read(p, rty?) {
                            self.panic = Some(why);
                            return None;
                        }
                        Some(self.load(p, rty?)?)
                    }
                    Op::Store { value, ptr, atomic: None, align, .. } => {
                        let p = val(self, &locals, *ptr)?;
                        if tagged(p) {
                            self.panic = Some("writing through a pointer derived from a shared reference: the memory is immutable".to_string());
                            return None;
                        }
                        if let Some(why) = self.forbidden_static(p, true).or_else(|| self.dangling(p)).or_else(|| self.misaligned(p, align.map_or(1, |a| a.bytes()))) {
                            self.panic = Some(why);
                            return None;
                        }
                        let v = val(self, &locals, *value)?;
                        let t = match *value {
                            Value::Local(l) => f.locals[l.index()].ty,
                            Value::Const(c) => self.m.consts.get(c).ty,
                            Value::Metadata(_) => return None,
                        };
                        self.store(p, t, v)?;
                        None
                    }
                    Op::Gep { source_ty, ptr, indices, .. } => {
                        let p = val(self, &locals, *ptr)?;
                        let idx: Vec<V> = indices.iter().map(|&i| val(self, &locals, i)).collect::<Option<_>>()?;
                        Some(self.gep(p, *source_ty, &idx)?)
                    }
                    Op::Binary { op, lhs, rhs, .. } if matches!(op, BinOp::FAdd | BinOp::FSub | BinOp::FMul | BinOp::FDiv | BinOp::FRem) => {
                        let (V::Int(a), V::Int(b)) = (val(self, &locals, *lhs)?, val(self, &locals, *rhs)?) else { return None };
                        let t = rty?;
                        let (a, b) = (self.float(t, a)?, self.float(t, b)?);
                        // (Rounding once more from `f64` gives `f32`'s
                        // results for these.)
                        let r = match op {
                            BinOp::FAdd => a + b,
                            BinOp::FSub => a - b,
                            BinOp::FMul => a * b,
                            BinOp::FDiv => a / b,
                            _ => a % b,
                        };
                        // A NaN made from numbers is the positive quiet one, as
                        // rustc's evaluator gives (the host's is negative).
                        if r.is_nan() && !a.is_nan() && !b.is_nan() {
                            let nan = match self.ty(t) {
                                Type::Float => 0x7fc0_0000u128,
                                _ => 0x7ff8_0000_0000_0000u128,
                            };
                            Some(V::Int(nan))
                        } else {
                            Some(V::Int(self.float_bits(t, r)?))
                        }
                    }
                    Op::Binary { op, lhs, rhs, .. } => {
                        let bits = self.bits(rty?)?;
                        let (V::Int(a), V::Int(b)) = (val(self, &locals, *lhs)?, val(self, &locals, *rhs)?) else { return None };
                        let (a, b) = (mask(a, bits), mask(b, bits));
                        let r = match op {
                            BinOp::Add => a.wrapping_add(b),
                            BinOp::Sub => a.wrapping_sub(b),
                            BinOp::Mul => a.wrapping_mul(b),
                            BinOp::UDiv if b != 0 => a / b,
                            BinOp::URem if b != 0 => a % b,
                            BinOp::SDiv if b != 0 => sext(a, bits).wrapping_div(sext(b, bits)) as u128,
                            BinOp::SRem if b != 0 => sext(a, bits).wrapping_rem(sext(b, bits)) as u128,
                            BinOp::Shl if b < bits as u128 => a << b,
                            BinOp::LShr if b < bits as u128 => a >> b,
                            BinOp::AShr if b < bits as u128 => (sext(a, bits) >> b) as u128,
                            BinOp::And => a & b,
                            BinOp::Or => a | b,
                            BinOp::Xor => a ^ b,
                            _ => return None,
                        };
                        Some(V::Int(mask(r, bits)))
                    }
                    Op::ICmp { pred, lhs, rhs, .. } => {
                        let (a, b) = (val(self, &locals, *lhs)?, val(self, &locals, *rhs)?);
                        let t = match *lhs {
                            Value::Local(l) => f.locals[l.index()].ty,
                            Value::Const(c) => self.m.consts.get(c).ty,
                            Value::Metadata(_) => return None,
                        };
                        let (a, b) = (un(a), un(b));
                        let r = match (a, b) {
                            (V::Int(a), V::Int(b)) => {
                                let bits = self.bits(t)?;
                                let (ua, ub) = (mask(a, bits), mask(b, bits));
                                let (sa, sb) = (sext(a, bits), sext(b, bits));
                                match pred {
                                    ICmpPred::Eq => ua == ub,
                                    ICmpPred::Ne => ua != ub,
                                    ICmpPred::Ult => ua < ub,
                                    ICmpPred::Ule => ua <= ub,
                                    ICmpPred::Ugt => ua > ub,
                                    ICmpPred::Uge => ua >= ub,
                                    ICmpPred::Slt => sa < sb,
                                    ICmpPred::Sle => sa <= sb,
                                    ICmpPred::Sgt => sa > sb,
                                    ICmpPred::Sge => sa >= sb,
                                }
                            }
                            (V::Ptr(ba, oa), V::Ptr(bb, ob)) if ba == bb => match pred {
                                ICmpPred::Eq => oa == ob,
                                ICmpPred::Ne => oa != ob,
                                _ => return None,
                            },
                            // An address of something against null.
                            (V::Ptr(Some(_), _), V::Ptr(None, 0)) | (V::Ptr(None, 0), V::Ptr(Some(_), _)) => match pred {
                                ICmpPred::Eq => false,
                                ICmpPred::Ne => true,
                                _ => return None,
                            },
                            _ => return None,
                        };
                        Some(V::Int(r as u128))
                    }
                    Op::Select { cond, then_value, else_value, .. } => {
                        let V::Int(c) = val(self, &locals, *cond)? else { return None };
                        Some(if c & 1 != 0 { val(self, &locals, *then_value)? } else { val(self, &locals, *else_value)? })
                    }
                    Op::Phi { incoming, .. } => {
                        let &(v, _) = incoming.iter().find(|x| x.1 == prev)?;
                        Some(val(self, &locals, v)?)
                    }
                    Op::Freeze(v) => Some(val(self, &locals, *v)?),
                    Op::ExtractValue { aggregate, indices } => {
                        let V::Checked(r, o) = val(self, &locals, *aggregate)? else { return None };
                        Some(V::Int(if indices.first() == Some(&0) { r } else { o as u128 }))
                    }
                    Op::FNeg { value, .. } => {
                        let V::Int(x) = val(self, &locals, *value)? else { return None };
                        let t = rty?;
                        Some(V::Int(self.float_bits(t, -self.float(t, x)?)?))
                    }
                    Op::FCmp { pred, lhs, rhs, .. } => {
                        let (V::Int(a), V::Int(b)) = (val(self, &locals, *lhs)?, val(self, &locals, *rhs)?) else { return None };
                        let t = self.type_of(f, *lhs)?;
                        let (a, b) = (self.float(t, a)?, self.float(t, b)?);
                        let un = a.is_nan() || b.is_nan();
                        use FCmpPred::*;
                        let r = match pred {
                            False => false,
                            True => true,
                            Ord => !un,
                            Uno => un,
                            Oeq => a == b,
                            Ogt => a > b,
                            Oge => a >= b,
                            Olt => a < b,
                            Ole => a <= b,
                            One => !un && a != b,
                            Ueq => un || a == b,
                            Ugt => un || a > b,
                            Uge => un || a >= b,
                            Ult => un || a < b,
                            Ule => un || a <= b,
                            Une => a != b,
                        };
                        Some(V::Int(r as u128))
                    }
                    Op::Cast { op, value, .. } => {
                        let v = val(self, &locals, *value)?;
                        // (A shared borrow's mark is kept by what only passes it on.)
                        let v = if matches!(op, CastOp::BitCast | CastOp::AddrSpaceCast) { v } else { un(v) };
                        let from = match *value {
                            Value::Local(l) => f.locals[l.index()].ty,
                            Value::Const(c) => self.m.consts.get(c).ty,
                            Value::Metadata(_) => return None,
                        };
                        let to = rty?;
                        Some(match (op, v) {
                            (CastOp::ZExt | CastOp::Trunc, V::Int(x)) => V::Int(mask(mask(x, self.bits(from)?), self.bits(to)?)),
                            (CastOp::SExt, V::Int(x)) => V::Int(mask(sext(x, self.bits(from)?) as u128, self.bits(to)?)),
                            (CastOp::BitCast | CastOp::AddrSpaceCast, v) => v,
                            (CastOp::FPExt | CastOp::FPTrunc, V::Int(x)) => V::Int(self.float_bits(to, self.float(from, x)?)?),
                            // (To `f32` directly: through `f64` would round twice.)
                            (CastOp::SIToFP, V::Int(x)) => {
                                let x = sext(x, self.bits(from)?);
                                V::Int(match self.ty(to) {
                                    Type::Float => (x as f32).to_bits() as u128,
                                    Type::Double => (x as f64).to_bits() as u128,
                                    _ => return None,
                                })
                            }
                            (CastOp::UIToFP, V::Int(x)) => {
                                let x = mask(x, self.bits(from)?);
                                V::Int(match self.ty(to) {
                                    Type::Float => (x as f32).to_bits() as u128,
                                    Type::Double => (x as f64).to_bits() as u128,
                                    _ => return None,
                                })
                            }
                            (CastOp::FPToSI | CastOp::FPToUI, V::Int(x)) => V::Int(saturate(self.float(from, x)?, matches!(op, CastOp::FPToSI), self.bits(to)?)),
                            (CastOp::PtrToInt | CastOp::PtrToAddr, V::Ptr(None, a)) => V::Int(mask(a as u128, self.bits(to)?)),
                            (CastOp::IntToPtr, V::Int(x)) => V::Ptr(None, x as i64),
                            (CastOp::PtrToInt | CastOp::PtrToAddr | CastOp::IntToPtr, p @ V::Ptr(Some(_), _)) if self.bits(to) == Some(64) => p,
                            _ => return None,
                        })
                    }
                    Op::Call(call) => {
                        let Value::Const(c) = call.callee else { return None };
                        let ConstKind::Global(g) = self.m.consts.get(c).kind else { return None };
                        let name = self.m.global(g).name.clone().unwrap_or_default();
                        let user_args: Vec<V> = call.args.iter().map(|a| val(self, &locals, a.value)).collect::<Option<_>>()?;
                        if name == FREEZE {
                            let V::Ptr(b, off) = *user_args.first()? else { return None };
                            let v = if off >= 0 && off < FROZEN { V::Ptr(b, off | FROZEN) } else { V::Ptr(b, off) };
                            if let (Some(r), true) = (inst.result, true) {
                                locals[r.index()] = Some(v);
                            }
                            continue;
                        }
                        if (name.starts_with("llvm.memcpy") || name.starts_with("llvm.memmove") || name.starts_with("llvm.memset")) && user_args.first().is_some_and(|&p| tagged(p)) {
                            self.panic = Some("writing through a pointer derived from a shared reference: the memory is immutable".to_string());
                            return None;
                        }
                        let args: Vec<V> = user_args.iter().map(|&a| un(a)).collect();
                        if let Some(op) = name.strip_prefix(super::body::OVERFLOW) {
                            let (V::Int(a), V::Int(b)) = (*args.first()?, *args.get(1)?) else { return None };
                            let t = match call.args[0].value {
                                Value::Local(l) => f.locals[l.index()].ty,
                                Value::Const(c) => self.m.consts.get(c).ty,
                                Value::Metadata(_) => return None,
                            };
                            let bits = self.bits(t)?;
                            if let Some(why) = overflows(op, bits, a, b) {
                                self.panic = Some(why);
                                return None;
                            }
                            None
                        } else if let Some(op) = name.strip_prefix(super::body::PTRCHECK).filter(|o| o.starts_with("heap.")) {
                            match self.heap_op(&op[5..], &args) {
                                Ok(v) => v,
                                Err(why) => {
                                    self.at = args.last().and_then(|&a| self.location(a));
                                    self.panic = Some(why);
                                    return None;
                                }
                            }
                        } else if let Some(op) = name.strip_prefix(super::body::PTRCHECK) {
                            let mut cmp_ret = None;
                            if op == "site" {
                                if let Some(loc) = args.first().and_then(|&a| self.location(a)) {
                                    let d = self.depth;
                                    self.sites.retain(|s| s.0 < d);
                                    self.sites.push((d, loc));
                                }
                            } else if op == "bool" {
                                if let Some((i, off)) = args.first().and_then(|&p| self.mem_at(p))
                                    && let mem = &self.mems[i]
                                    && let Some(&b) = mem.bytes.get(off as usize)
                                    && mem.init.get(off as usize).copied().unwrap_or(true)
                                    && !mem.ptrs.contains_key(&off)
                                    && b > 1
                                {
                                    self.at = args.last().and_then(|&a| self.location(a));
                                    self.panic = Some(format!("interpreting an invalid 8-bit value as a bool: {b:#04x}"));
                                    return None;
                                }
                            } else if op == "cmp" {
                                // `ptr_guaranteed_cmp`: an address in an allocation against null.
                                let null = |v: V| matches!(v, V::Ptr(None, 0) | V::Int(0));
                                let unknown = match (args.first().copied(), args.get(1).copied()) {
                                    (Some(V::Ptr(Some(Base::Mem(i)), off)), Some(n)) | (Some(n), Some(V::Ptr(Some(Base::Mem(i)), off))) if null(n) => {
                                        let mem = &self.mems[i];
                                        let align = mem.align.max(1) as i64;
                                        Some(!(0..=mem.bytes.len() as i64).contains(&off) && off % align == 0)
                                    }
                                    (Some(V::Ptr(None, _) | V::Int(_)), Some(V::Ptr(None, _) | V::Int(_))) => Some(false),
                                    _ => None,
                                };
                                match unknown {
                                    None => return None,
                                    Some(u) => cmp_ret = Some(V::Int(u as u128)),
                                }
                            } else if let Some(why) = self.ptr_check(op, &args) {
                                self.at = args.last().and_then(|&a| self.location(a));
                                self.panic = Some(why);
                                return None;
                            }
                            cmp_ret
                        } else if is_panic(name.as_ref()) {
                            self.at = args.iter().find_map(|&a| self.location(a));
                            self.panic = Some(self.panic_message(&name, &args));
                            return None;
                        } else if name.starts_with("llvm.memcpy") || name.starts_with("llvm.memmove") {
                            let V::Int(n) = *args.get(2)? else { return None };
                            if n != 0 {
                                self.copy(args[0], args[1], n as u64)?;
                            }
                            None
                        } else if name.starts_with("llvm.memset") {
                            let (V::Int(b), V::Int(n)) = (*args.get(1)?, *args.get(2)?) else { return None };
                            if n != 0 {
                                self.fill(args[0], b as u8, n as u64)?;
                            }
                            None
                        } else if name.starts_with("llvm.threadlocal.address") {
                            Some(args[0])
                        } else if name.starts_with("llvm.assume") && matches!(args.first(), Some(V::Int(0))) {
                            self.panic = Some("`assume` called with `false`".to_string());
                            return None;
                        } else if name.starts_with("llvm.lifetime") || name.starts_with("llvm.assume") || name.starts_with("llvm.dbg") {
                            None
                        } else if name == "llvm.va_start" || name.starts_with("llvm.va_start.") {
                            let list = self.va_frames.last().cloned().unwrap_or_default();
                            self.va_lists.push(Some((list, 0)));
                            let id = self.va_lists.len() as u64;
                            self.va_write(*args.first()?, id)?;
                            None
                        } else if name.starts_with(VA_ARG) || name == VA_END || name == VA_COPY {
                            let not_a_list = |at: V| format!("using {} as variable argument list pointer but it does not point to a variable argument list", if matches!(at, V::Ptr(None, _)) { "a null pointer" } else { "ALLOC$ID" });
                            // (`va_copy(dst, src)` names the list it copies second.)
                            let of = if name == VA_COPY { *args.get(1)? } else { *args.first()? };
                            let id = match self.va_read(of) {
                                Some(id) if self.va_lists.get(id as usize - 1).is_some_and(|l| l.is_some()) => id as usize - 1,
                                _ => {
                                    self.panic = Some(not_a_list(of));
                                    return None;
                                }
                            };
                            if name.starts_with(VA_ARG) {
                                let (list, pos) = self.va_lists[id].as_mut()?;
                                match list.get(*pos).copied() {
                                    Some(v) => {
                                        *pos += 1;
                                        Some(v)
                                    }
                                    None => {
                                        self.panic = Some("more C-variadic arguments read than were passed".to_string());
                                        return None;
                                    }
                                }
                            } else if name == VA_END {
                                self.va_lists[id] = None;
                                None
                            } else {
                                let copy = self.va_lists[id].clone();
                                self.va_lists.push(copy);
                                let new = self.va_lists.len() as u64;
                                self.va_write(*args.first()?, new)?;
                                None
                            }
                        } else if name.starts_with("llvm.") {
                            let t = self.type_of(f, call.args.first()?.value)?;
                            Some(self.intrinsic(&name, t, rty?, &args)?)
                        } else {
                            self.call(g, user_args)?
                        }
                    }
                    _ => return None,
                };
                if let (Some(r), Some(v)) = (inst.result, out) {
                    locals[r.index()] = Some(v);
                }
                if next.is_some() {
                    break;
                }
            }
            let n = next?;
            prev = block;
            block = n;
        }
    }
}

/// What `intrinsics::unreachable` calls, for the evaluator to see.
pub(crate) const UNREACHABLE: &str = "epitome.const.unreachable";
/// What `va_arg`, `va_end` and `va_copy` call in a constant, for the evaluator to see.
/// What a shared borrow of something with no interior mutability calls in a constant: the pointer it
/// gives is marked (by a bit of its offset, which every use strips) as not to be written through.
pub(crate) const FREEZE: &str = "epitome.const.freeze";
const FROZEN: i64 = 1 << 40;

/// `p` without the mark of a shared borrow.
fn un(p: V) -> V {
    match p {
        V::Ptr(b, off) if off & FROZEN != 0 && off > 0 => V::Ptr(b, off & !FROZEN),
        p => p,
    }
}

fn tagged(p: V) -> bool {
    matches!(p, V::Ptr(Some(_), off) if off & FROZEN != 0 && off > 0)
}
pub(crate) const VA_ARG: &str = "epitome.const.va_arg";
pub(crate) const VA_END: &str = "epitome.const.va_end";
pub(crate) const VA_COPY: &str = "epitome.const.va_copy";

/// Whether `name` is a function that only panics.
fn is_panic(name: &str) -> bool {
    name == UNREACHABLE || ["_Rcore.panicking.", "_Rcore.option.unwrap_failed", "_Rcore.option.expect_failed", "_Rcore.result.unwrap_failed", "_Rstd.panicking.begin_panic"]
        .iter()
        .any(|p| name.starts_with(p))
        && !name.starts_with("_Rcore.panicking.panic_cannot")
}

/// Why `op` (`sadd`, `ushift`) of `a` and `b`, `bits` wide, overflows, if
/// it does.
fn overflows(op: &str, bits: u32, a: u128, b: u128) -> Option<String> {
    let signed = op.starts_with('s');
    let kind = op[1..].split('.').next()?;
    if kind == "shift" {
        return (mask(b, bits) >= bits as u128).then(|| "attempt to shift with overflow".to_string());
    }
    // `unchecked_div`, `unchecked_rem`: a zero divisor, or `MIN / -1`.
    if kind == "div" || kind == "rem" {
        if mask(b, bits) == 0 {
            return Some(if kind == "div" { "dividing by zero" } else { "calculating the remainder with a divisor of zero" }.to_string());
        }
        let min = 1u128 << (bits - 1);
        if signed && mask(a, bits) == min && mask(b, bits) == mask(u128::MAX, bits) {
            return Some(format!("overflow in signed {}", if kind == "div" { "division" } else { "remainder" }));
        }
        return None;
    }
    // `ctlz_nonzero`, `cttz_nonzero` of 0.
    if kind == "ctlz" || kind == "cttz" {
        return (mask(a, bits) == 0).then(|| format!("`{kind}_nonzero` called on 0"));
    }
    let over = if signed {
        let (a, b) = (sext(a, bits), sext(b, bits));
        let r = match kind {
            "add" => a.checked_add(b),
            "sub" => a.checked_sub(b),
            _ => a.checked_mul(b),
        };
        r.is_none_or(|r| sext(r as u128, bits) != r)
    } else {
        let (a, b) = (mask(a, bits), mask(b, bits));
        let r = match kind {
            "add" => a.checked_add(b),
            "sub" => a.checked_sub(b),
            _ => a.checked_mul(b),
        };
        r.is_none_or(|r| mask(r, bits) != r)
    };
    let verb = match kind {
        "add" => "add",
        "sub" => "subtract",
        _ => "multiply",
    };
    over.then(|| format!("attempt to {verb} with overflow"))
}

/// `x` as an integer of `bits` bits, as Rust's `as` has it: saturating,
/// NaN being 0.
fn saturate(x: f64, signed: bool, bits: u32) -> u128 {
    if signed {
        let v = x as i128;
        let top = if bits >= 128 { i128::MAX } else { (1i128 << (bits - 1)) - 1 };
        mask(v.clamp(-top - 1, top) as u128, bits)
    } else {
        let v = x as u128;
        mask(v.min(if bits >= 128 { u128::MAX } else { (1 << bits) - 1 }), bits)
    }
}
