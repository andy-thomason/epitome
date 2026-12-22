//! A control-byte hash table: one allocation holding the buckets (growing
//! downwards from the control bytes) and one byte of metadata per bucket.
//!
//! Control byte: `0xFF` empty, `0x80` deleted, `0b0hhh_hhhh` full (the top
//! seven bits of the hash). A lookup compares a whole *group* of control bytes
//! against the tag at once, and only touches the keys of the slots that match.
//!
//! Group implementations, chosen once per table when it is created and
//! stored in the table (no CPU test on a lookup):
//! * `Avx512`: 64 bytes at a time, results held in mask registers
//!   (`__mmask64`), AVX512BW, found at run time;
//! * `Sse2`: 16 bytes at a time; SSE2 is part of x86_64, so it needs no test
//!   and no call across a `target_feature` boundary;
//! * `Swar`: 8 bytes at a time in a `u64`, for other architectures.
//!
//! A group at position `p` holds control bytes `p, p+1, ...` wrapping round
//! the table (the control array is periodic with period `buckets`). Tables
//! under [`TAIL_BELOW`] buckets keep [`TAIL`] extra bytes repeating the
//! first ones, so their loads never wrap. Larger tables have no tail: a
//! group that runs off the end is assembled from two *partial* loads (a
//! masked load for AVX512, two shifted `u64` reads for SWAR) that never
//! touch memory outside the control bytes, so nothing is padded or aligned.

use std::alloc::{Layout, alloc, dealloc, handle_alloc_error};
use std::marker::PhantomData;
use std::mem::{align_of, needs_drop, size_of};
use std::ptr::{self, NonNull};

pub(crate) const EMPTY: u8 = 0xFF;
pub(crate) const DELETED: u8 = 0x80;
/// Control bytes repeated after a small table: the widest group.
pub(crate) const TAIL: usize = 64;
/// Tables with fewer buckets than this carry the tail (it keeps a probe near
/// the end of a small table off the slower wrapping load).
pub(crate) const TAIL_BELOW: usize = 512;

/// Padding after every table: enough for a 16-byte (SSE2) or 8-byte group
/// to be loaded at any position without wrapping.
pub(crate) const MIN_TAIL: usize = 16;

/// Control bytes held after the `buckets` real ones.
#[inline(always)]
const fn tail_of(buckets: usize) -> usize {
    if buckets < TAIL_BELOW { TAIL } else { MIN_TAIL }
}
/// Smallest allocated table.
pub(crate) const MIN_BUCKETS: usize = 4;

/// Which group implementation a table uses.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum GroupKind {
    /// 64 control bytes per probe with AVX512BW mask registers.
    #[cfg(target_arch = "x86_64")]
    Avx512,
    /// 16 control bytes per probe with SSE2 (every x86_64 CPU).
    #[cfg(target_arch = "x86_64")]
    Sse2,
    /// 8 control bytes per probe, SIMD-within-a-register on a `u64`.
    Swar,
}

impl GroupKind {
    /// The best implementation this machine supports.
    pub fn detect() -> GroupKind {
        #[cfg(target_arch = "x86_64")]
        if std::arch::is_x86_feature_detected!("avx512bw") {
            return GroupKind::Avx512;
        }
        #[cfg(target_arch = "x86_64")]
        return GroupKind::Sse2;
        #[allow(unreachable_code)]
        GroupKind::Swar
    }

    /// Every implementation this machine can run.
    pub fn supported() -> Vec<GroupKind> {
        let mut v = vec![];
        #[cfg(target_arch = "x86_64")]
        {
            if std::arch::is_x86_feature_detected!("avx512bw") {
                v.push(GroupKind::Avx512);
            }
            v.push(GroupKind::Sse2);
        }
        #[cfg(not(target_arch = "x86_64"))]
        v.push(GroupKind::Swar);
        v
    }

    /// Control bytes examined per probe step.
    pub fn width(self) -> usize {
        match self {
            #[cfg(target_arch = "x86_64")]
            GroupKind::Avx512 => 64,
            #[cfg(target_arch = "x86_64")]
            GroupKind::Sse2 => 16,
            GroupKind::Swar => 8,
        }
    }

    /// log2 of the bits a lane takes in a match mask: a mask register has one
    /// bit per control byte, a SWAR mask one bit per byte of a `u64`.
    fn lane_shift(self) -> u32 {
        match self {
            #[cfg(target_arch = "x86_64")]
            GroupKind::Avx512 => 0,
            #[cfg(target_arch = "x86_64")]
            GroupKind::Sse2 => 0,
            GroupKind::Swar => 3,
        }
    }

    /// The mask selecting the first `n` lanes (all of them if `n >= width`).
    fn valid_lanes(self, n: usize) -> u64 {
        match self {
            #[cfg(target_arch = "x86_64")]
            GroupKind::Avx512 => {
                if n >= 64 { u64::MAX } else { (1u64 << n) - 1 }
            }
            #[cfg(target_arch = "x86_64")]
            GroupKind::Sse2 => {
                if n >= 16 { 0xffff } else { (1u64 << n) - 1 }
            }
            GroupKind::Swar => {
                if n >= 8 { MSB } else { MSB & ((1u64 << (8 * n)) - 1) }
            }
        }
    }
}

// --- groups ----------------------------------------------------------------

/// Match results are masks with one marker bit per control byte, at bit
/// `i << SHIFT` plus `(1 << SHIFT) - 1` for byte `i`: bit `i` for a mask
/// register (`SHIFT` 0), bit `8i + 7` for SWAR (`SHIFT` 3). `m & (m - 1)`
/// drops the first match and `m.trailing_zeros() >> SHIFT` is its index.
pub(crate) trait Group: Copy {
    const WIDTH: usize;
    const SHIFT: u32;
    /// # Safety
    /// `p` must be readable for `WIDTH` bytes.
    unsafe fn load(p: *const u8) -> Self;
    /// The group starting at `ctrl + pos`, wrapping round a table of `n`
    /// control bytes, when fewer than `WIDTH` bytes remain before the end
    /// (`0 < n - pos < WIDTH`, `n >= 64`). Reads only inside `ctrl[..n]`.
    /// # Safety
    /// `ctrl` must be readable for `n` bytes.
    unsafe fn load_wrapped(ctrl: *const u8, pos: usize, n: usize) -> Self;
    /// Lanes whose byte is `b`. May also flag a FULL lane (never an EMPTY or
    /// DELETED one), which the caller's key comparison rejects.
    fn match_byte(self, b: u8) -> u64;
    fn match_empty(self) -> u64;
    fn match_empty_or_deleted(self) -> u64;
    /// Full slots among the lanes selected by `valid` (see `valid_lanes`).
    fn match_full(self, valid: u64) -> u64;
}

#[derive(Clone, Copy)]
pub(crate) struct Swar(u64);

const LSB: u64 = 0x0101_0101_0101_0101;
const MSB: u64 = 0x8080_8080_8080_8080;

impl Group for Swar {
    const WIDTH: usize = 8;
    const SHIFT: u32 = 3;
    #[inline(always)]
    unsafe fn load(p: *const u8) -> Self {
        Swar(u64::from_le(unsafe { ptr::read_unaligned(p as *const u64) }))
    }
    #[inline(always)]
    unsafe fn load_wrapped(ctrl: *const u8, pos: usize, n: usize) -> Self {
        let avail = n - pos; // 1..=7
        // The last `avail` bytes, moved down to lane 0, then the first bytes
        // moved up above them.
        let tail = u64::from_le(unsafe { ptr::read_unaligned(ctrl.add(n - 8) as *const u64) });
        let head = u64::from_le(unsafe { ptr::read_unaligned(ctrl as *const u64) });
        Swar((tail >> (8 * (8 - avail))) | (head << (8 * avail)))
    }
    #[inline(always)]
    fn match_byte(self, b: u8) -> u64 {
        // A byte of `x` is zero exactly where the control byte equals `b`.
        // Subtracting 1 from every byte sets bit 7 of a zero byte (and of
        // bytes above it that borrow); `& !x` keeps bytes that had it clear.
        // A byte is wrongly flagged only if it is 1 above a true match: then
        // the control byte is `b ^ 1`, a FULL slot, never EMPTY or DELETED.
        let x = self.0 ^ (LSB * b as u64);
        x.wrapping_sub(LSB) & !x & MSB
    }
    #[inline(always)]
    fn match_empty(self) -> u64 {
        // EMPTY is 1111_1111 and DELETED 1000_0000: both top bits only for EMPTY.
        self.0 & (self.0 << 1) & MSB
    }
    #[inline(always)]
    fn match_empty_or_deleted(self) -> u64 {
        self.0 & MSB
    }
    #[inline(always)]
    fn match_full(self, valid: u64) -> u64 {
        !self.0 & valid
    }
}

#[cfg(target_arch = "x86_64")]
mod avx512 {
    use super::Group;
    use std::arch::x86_64::*;

    /// 64 control bytes in a zmm register; every result is a `__mmask64`
    /// produced by a compare-into-mask-register instruction.
    #[derive(Clone, Copy)]
    pub(crate) struct Avx512(__m512i);

    // Safety for all methods: only reached from code compiled with
    // `target_feature(enable = "avx512bw")`, after `GroupKind::detect`
    // confirmed the CPU has it. They are `inline(always)` so the intrinsics
    // are compiled inside that caller.
    impl Group for Avx512 {
        const WIDTH: usize = 64;
        const SHIFT: u32 = 0;
        #[inline(always)]
        unsafe fn load(p: *const u8) -> Self {
            Avx512(unsafe { _mm512_loadu_si512(p.cast()) })
        }
        #[inline(always)]
        unsafe fn load_wrapped(ctrl: *const u8, pos: usize, n: usize) -> Self {
            let avail = n - pos; // 1..=63
            let k: __mmask64 = (1u64 << avail) - 1;
            // Masked-off lanes are never read, so neither load can fault.
            unsafe {
                let a = _mm512_maskz_loadu_epi8(k, ctrl.add(pos).cast());
                // Lane i >= avail takes ctrl[i - avail].
                Avx512(_mm512_mask_loadu_epi8(a, !k, ctrl.wrapping_sub(avail).cast()))
            }
        }
        #[inline(always)]
        fn match_byte(self, b: u8) -> u64 {
            unsafe { _mm512_cmpeq_epi8_mask(self.0, _mm512_set1_epi8(b as i8)) }
        }
        #[inline(always)]
        fn match_empty(self) -> u64 {
            unsafe { _mm512_cmpeq_epi8_mask(self.0, _mm512_set1_epi8(-1)) }
        }
        #[inline(always)]
        fn match_empty_or_deleted(self) -> u64 {
            // The sign bit of each byte, straight into a mask register.
            unsafe { _mm512_movepi8_mask(self.0) }
        }
        #[inline(always)]
        fn match_full(self, valid: u64) -> u64 {
            // Zero-masked test: lane set iff `valid` and (byte & 0x80) == 0.
            unsafe { _mm512_mask_testn_epi8_mask(valid, self.0, _mm512_set1_epi8(i8::MIN)) }
        }
    }
}
#[cfg(target_arch = "x86_64")]
use avx512::Avx512;

#[cfg(target_arch = "x86_64")]
mod sse2 {
    use super::Group;
    use std::arch::x86_64::*;

    /// 16 control bytes in an xmm register, results as 16-bit masks.
    #[derive(Clone, Copy)]
    pub(crate) struct Sse2(__m128i);

    // SSE2 is always present on x86_64, so these are plain calls that inline.
    impl Group for Sse2 {
        const WIDTH: usize = 16;
        const SHIFT: u32 = 0;
        #[inline(always)]
        unsafe fn load(p: *const u8) -> Self {
            Sse2(unsafe { _mm_loadu_si128(p.cast()) })
        }
        #[inline(always)]
        unsafe fn load_wrapped(ctrl: *const u8, pos: usize, n: usize) -> Self {
            let avail = n - pos; // 1..=15
            // Last 16 bytes then first 16, read from the point that puts the
            // wrapped bytes in order.
            let mut buf = [0u8; 32];
            unsafe {
                std::ptr::copy_nonoverlapping(ctrl.add(n - 16), buf.as_mut_ptr(), 16);
                std::ptr::copy_nonoverlapping(ctrl, buf.as_mut_ptr().add(16), 16);
                Sse2(_mm_loadu_si128(buf.as_ptr().add(16 - avail).cast()))
            }
        }
        #[inline(always)]
        fn match_byte(self, b: u8) -> u64 {
            unsafe { _mm_movemask_epi8(_mm_cmpeq_epi8(self.0, _mm_set1_epi8(b as i8))) as u32 as u64 }
        }
        #[inline(always)]
        fn match_empty(self) -> u64 {
            unsafe { _mm_movemask_epi8(_mm_cmpeq_epi8(self.0, _mm_set1_epi8(-1))) as u32 as u64 }
        }
        #[inline(always)]
        fn match_empty_or_deleted(self) -> u64 {
            unsafe { _mm_movemask_epi8(self.0) as u32 as u64 }
        }
        #[inline(always)]
        fn match_full(self, valid: u64) -> u64 {
            unsafe { !(_mm_movemask_epi8(self.0) as u32 as u64) & valid }
        }
    }
}
#[cfg(target_arch = "x86_64")]
use sse2::Sse2;

// --- the table -------------------------------------------------------------

#[repr(C, align(64))]
struct EmptyGroup([u8; 2 * TAIL]);
/// What an unallocated table points at: all `EMPTY`, never written.
static EMPTY_GROUP: EmptyGroup = EmptyGroup([EMPTY; 2 * TAIL]);

pub(crate) struct RawTable<T> {
    /// Control bytes. Bucket `i` is the `T` just below `ctrl`, `i + 1` places down.
    ctrl: NonNull<u8>,
    /// `buckets - 1`; zero for the unallocated table.
    mask: usize,
    growth_left: usize,
    items: usize,
    /// Control bytes that can be read in place: `buckets` plus the tail (all
    /// of `EMPTY_GROUP` when unallocated). A group that would run past this
    /// is loaded with `load_wrapped`.
    ctrl_len: usize,
    /// Last position whose group can be loaded in place (`ctrl_len - width`).
    plain_max: usize,
    kind: GroupKind,
    _marker: PhantomData<T>,
}

// The table owns its `T`s like a `Vec<T>`.
unsafe impl<T: Send> Send for RawTable<T> {}
unsafe impl<T: Sync> Sync for RawTable<T> {}

/// Entries a table of `buckets` holds before it must grow (7/8 load).
pub(crate) fn capacity_of(buckets: usize) -> usize {
    if buckets < 8 { buckets.saturating_sub(1) } else { buckets / 8 * 7 }
}

/// Fewest buckets (a power of two) that hold `cap` entries.
pub(crate) fn buckets_for(cap: usize) -> usize {
    if cap == 0 {
        0
    } else if cap < 4 {
        MIN_BUCKETS
    } else if cap < 8 {
        8
    } else {
        cap.checked_mul(8).expect("capacity overflow").div_ceil(7).next_power_of_two()
    }
}

impl<T> RawTable<T> {
    /// An unallocated table.
    pub fn new(kind: GroupKind) -> Self {
        RawTable {
            ctrl: NonNull::from(&EMPTY_GROUP).cast(),
            mask: 0,
            growth_left: 0,
            items: 0,
            ctrl_len: 2 * TAIL,
            plain_max: 2 * TAIL - kind.width(),
            kind,
            _marker: PhantomData,
        }
    }

    /// Bytes an allocated table of `buckets` occupies.
    pub const fn bytes_for(buckets: usize) -> usize {
        if buckets == 0 {
            0
        } else {
            buckets.saturating_mul(size_of::<T>()).saturating_add(buckets).saturating_add(tail_of(buckets))
        }
    }

    fn layout(buckets: usize) -> Layout {
        Layout::from_size_align(Self::bytes_for(buckets), align_of::<T>()).expect("capacity overflow")
    }

    /// A table of `buckets` (a power of two, at least `MIN_BUCKETS`), all empty.
    pub fn with_buckets(kind: GroupKind, buckets: usize) -> Self {
        debug_assert!(buckets.is_power_of_two() && buckets >= MIN_BUCKETS);
        let layout = Self::layout(buckets);
        unsafe {
            let base = alloc(layout);
            if base.is_null() {
                handle_alloc_error(layout);
            }
            let ctrl = base.add(buckets * size_of::<T>());
            ptr::write_bytes(ctrl, EMPTY, buckets + tail_of(buckets));
            RawTable {
                ctrl: NonNull::new_unchecked(ctrl),
                mask: buckets - 1,
                growth_left: capacity_of(buckets),
                items: 0,
                ctrl_len: buckets + tail_of(buckets),
                plain_max: buckets + tail_of(buckets) - kind.width(),
                kind,
                _marker: PhantomData,
            }
        }
    }

    pub fn kind(&self) -> GroupKind {
        self.kind
    }
    /// Allocated buckets (zero when unallocated).
    pub fn buckets(&self) -> usize {
        if self.mask == 0 { 0 } else { self.mask + 1 }
    }
    /// Bytes allocated, which is what the budget is charged.
    pub fn bytes(&self) -> usize {
        Self::bytes_for(self.buckets())
    }
    pub fn len(&self) -> usize {
        self.items
    }
    pub fn growth_left(&self) -> usize {
        self.growth_left
    }
    /// Entries held plus entries that fit before the next resize.
    pub fn capacity(&self) -> usize {
        self.items + self.growth_left
    }

    /// Mark all entries gone (their memory is not touched).
    fn reset(&mut self) {
        if self.mask != 0 {
            unsafe { ptr::write_bytes(self.ctrl.as_ptr(), EMPTY, self.ctrl_len) };
            self.growth_left = capacity_of(self.mask + 1);
        }
        self.items = 0;
    }

    #[inline(always)]
    pub fn bucket(&self, index: usize) -> *mut T {
        debug_assert!(index <= self.mask);
        unsafe { (self.ctrl.as_ptr() as *mut T).sub(index + 1) }
    }

    #[inline(always)]
    fn probe_start(&self, hash: u64) -> usize {
        // The low bits pick the bucket; the top seven bits are the tag.
        (hash as usize) & self.mask
    }

    #[inline(always)]
    fn tag(hash: u64) -> u8 {
        (hash >> 57) as u8
    }

    /// Write a control byte and its periodic copies.
    #[inline(always)]
    fn set_ctrl(&mut self, index: usize, c: u8) {
        let n = self.mask + 1;
        unsafe {
            *self.ctrl.as_ptr().add(index) = c;
            let t = tail_of(n);
            if n >= t {
                if index < t {
                    *self.ctrl.as_ptr().add(index + n) = c;
                }
            } else {
                let mut j = index + n;
                while j < n + t {
                    *self.ctrl.as_ptr().add(j) = c;
                    j += n;
                }
            }
        }
    }

    // --- group operations, one generic body each, dispatched on `kind` ----

    /// Does one group of `G` cover every bucket? Only worth testing for a
    /// 64-wide group (tables up to 64 buckets); for narrower groups the extra
    /// branch costs the large tables more than it saves the tiny ones. Also
    /// true for an unallocated table, when tested.
    #[inline(always)]
    fn is_one_group<G: Group>(&self) -> bool {
        let one = G::WIDTH >= 64 && self.mask < G::WIDTH;
        if one {
            // Keep the big-table path the straight-line one.
            std::hint::cold_path();
        }
        one
    }

    /// The group at `pos` (`pos <= mask`).
    #[inline(always)]
    fn group<G: Group>(&self, pos: usize) -> G {
        unsafe {
            // A group no wider than the padding never needs to wrap.
            if G::WIDTH <= MIN_TAIL || pos <= self.plain_max {
                G::load(self.ctrl.as_ptr().add(pos))
            } else {
                G::load_wrapped(self.ctrl.as_ptr(), pos, self.mask + 1)
            }
        }
    }

    #[inline(always)]
    fn find_impl<G: Group, F: FnMut(&T) -> bool>(&self, hash: u64, mut eq: F) -> *mut T {
        let tag = Self::tag(hash);
        if self.is_one_group::<G>() {
            // The whole table is one group, so no start offset and no probe
            // sequence: test every control byte at once. Lanes past the end
            // repeat the table (the padding), hence `& mask`.
            let mut m = unsafe { G::load(self.ctrl.as_ptr()) }.match_byte(tag);
            while m != 0 {
                let tz = m.trailing_zeros();
                let b = self.bucket((tz >> G::SHIFT) as usize & self.mask);
                if eq(unsafe { &*b }) {
                    return b;
                }
                std::hint::cold_path();
                m &= !(1u64 << tz);
            }
            return ptr::null_mut();
        }
        let mut pos = self.probe_start(hash);
        let mut stride = 0;
        loop {
            let g = self.group::<G>(pos);
            let mut m = g.match_byte(tag);
            while m != 0 {
                let tz = m.trailing_zeros();
                let idx = (pos + (tz >> G::SHIFT) as usize) & self.mask;
                let b = self.bucket(idx);
                if eq(unsafe { &*b }) {
                    return b;
                }
                // A false tag match is the unusual case: keep the hit as the
                // straight-line path. Clear the bit just found (`btr`).
                std::hint::cold_path();
                m &= !(1u64 << tz);
            }
            if g.match_empty() != 0 {
                return ptr::null_mut();
            }
            stride += G::WIDTH;
            pos = (pos + stride) & self.mask;
        }
    }

    #[inline(always)]
    fn insert_slot_impl<G: Group>(&self, hash: u64) -> usize {
        if self.is_one_group::<G>() {
            let m = unsafe { G::load(self.ctrl.as_ptr()) }.match_empty_or_deleted();
            debug_assert!(m != 0);
            return (m.trailing_zeros() >> G::SHIFT) as usize & self.mask;
        }
        let mut pos = self.probe_start(hash);
        let mut stride = 0;
        loop {
            let g = self.group::<G>(pos);
            let m = g.match_empty_or_deleted();
            if m != 0 {
                return (pos + (m.trailing_zeros() >> G::SHIFT) as usize) & self.mask;
            }
            stride += G::WIDTH;
            pos = (pos + stride) & self.mask;
        }
    }

    /// Can slot `index` go back to EMPTY, or must it stay DELETED? It must
    /// stay DELETED if some probe window covering it has no EMPTY slot, since
    /// a lookup that went past this slot must keep going.
    #[inline(always)]
    fn erase_byte_impl<G: Group>(&self, index: usize) -> u8 {
        if self.is_one_group::<G>() {
            // Every lookup sees the whole table, so a tombstone is never needed.
            return EMPTY;
        }
        let before = index.wrapping_sub(G::WIDTH) & self.mask;
        let (eb, ea) = (self.group::<G>(before).match_empty(), self.group::<G>(index).match_empty());
        // Non-EMPTY bytes just before `index` and from `index` on. A mask
        // register holds exactly `WIDTH` bits, a SWAR mask `WIDTH` bytes.
        let lead = (eb.leading_zeros() >> G::SHIFT) as usize;
        let trail = (ea.trailing_zeros() >> G::SHIFT) as usize;
        if lead + trail >= G::WIDTH { DELETED } else { EMPTY }
    }

    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx512bw")]
    fn find_avx512<F: FnMut(&T) -> bool>(&self, hash: u64, eq: F) -> *mut T {
        self.find_impl::<Avx512, F>(hash, eq)
    }
    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx512bw")]
    fn insert_slot_avx512(&self, hash: u64) -> usize {
        self.insert_slot_impl::<Avx512>(hash)
    }
    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx512bw")]
    fn erase_byte_avx512(&self, index: usize) -> u8 {
        self.erase_byte_impl::<Avx512>(index)
    }
    /// Index of the bucket whose element satisfies `eq`, among those whose
    /// hash is `hash`.
    #[inline]
    pub fn find<F: FnMut(&T) -> bool>(&self, hash: u64, eq: F) -> Option<usize> {
        let b = self.find_bucket(hash, eq);
        if b.is_null() { None } else { Some(unsafe { (self.ctrl.as_ptr() as *mut T).offset_from(b) } as usize - 1) }
    }

    /// The bucket whose element satisfies `eq` among those hashing to `hash`,
    /// or null. Cheaper than `find` when the index is not needed.
    #[inline]
    pub fn find_bucket<F: FnMut(&T) -> bool>(&self, hash: u64, eq: F) -> *mut T {
        match self.kind {
            // Safety: `Avx512` tables are only made when the CPU has AVX512BW.
            #[cfg(all(target_arch = "x86_64", target_feature = "avx512bw"))]
            GroupKind::Avx512 => self.find_impl::<Avx512, F>(hash, eq),
            #[cfg(all(target_arch = "x86_64", not(target_feature = "avx512bw")))]
            GroupKind::Avx512 => unsafe { self.find_avx512(hash, eq) },
            #[cfg(target_arch = "x86_64")]
            GroupKind::Sse2 => self.find_impl::<Sse2, F>(hash, eq),
            GroupKind::Swar => self.find_impl::<Swar, F>(hash, eq),
        }
    }

    #[inline]
    fn insert_slot(&self, hash: u64) -> usize {
        match self.kind {
            #[cfg(all(target_arch = "x86_64", target_feature = "avx512bw"))]
            GroupKind::Avx512 => self.insert_slot_impl::<Avx512>(hash),
            #[cfg(all(target_arch = "x86_64", not(target_feature = "avx512bw")))]
            GroupKind::Avx512 => unsafe { self.insert_slot_avx512(hash) },
            #[cfg(target_arch = "x86_64")]
            GroupKind::Sse2 => self.insert_slot_impl::<Sse2>(hash),
            GroupKind::Swar => self.insert_slot_impl::<Swar>(hash),
        }
    }

    #[inline]
    fn erase_byte(&self, index: usize) -> u8 {
        match self.kind {
            #[cfg(all(target_arch = "x86_64", target_feature = "avx512bw"))]
            GroupKind::Avx512 => self.erase_byte_impl::<Avx512>(index),
            #[cfg(all(target_arch = "x86_64", not(target_feature = "avx512bw")))]
            GroupKind::Avx512 => unsafe { self.erase_byte_avx512(index) },
            #[cfg(target_arch = "x86_64")]
            GroupKind::Sse2 => self.erase_byte_impl::<Sse2>(index),
            GroupKind::Swar => self.erase_byte_impl::<Swar>(index),
        }
    }

    // --- batches: many lookups inside one `target_feature` region --------------

    #[inline(always)]
    fn find_batch_impl<G, I, H, E, O>(&self, items: I, mut hash: H, mut eq: E, mut out: O)
    where
        G: Group,
        I: Iterator,
        H: FnMut(&I::Item) -> u64,
        E: FnMut(&I::Item, &T) -> bool,
        O: FnMut(I::Item, *mut T),
    {
        for item in items {
            let h = hash(&item);
            let b = self.find_impl::<G, _>(h, |t| eq(&item, t));
            out(item, b);
        }
    }

    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx512bw")]
    fn find_batch_avx512<I, H, E, O>(&self, items: I, hash: H, eq: E, out: O)
    where
        I: Iterator,
        H: FnMut(&I::Item) -> u64,
        E: FnMut(&I::Item, &T) -> bool,
        O: FnMut(I::Item, *mut T),
    {
        self.find_batch_impl::<Avx512, _, _, _, _>(items, hash, eq, out)
    }

    /// Look up every item: `out(item, bucket)` gets the bucket whose element
    /// satisfies `eq` among those hashing to `hash(&item)`, or null. The
    /// table is dispatched once for the whole batch, so a wide-SIMD probe
    /// pays its call and `vzeroupper` once, not per lookup.
    pub fn find_batch<I, H, E, O>(&self, items: I, hash: H, eq: E, out: O)
    where
        I: Iterator,
        H: FnMut(&I::Item) -> u64,
        E: FnMut(&I::Item, &T) -> bool,
        O: FnMut(I::Item, *mut T),
    {
        match self.kind {
            #[cfg(all(target_arch = "x86_64", target_feature = "avx512bw"))]
            GroupKind::Avx512 => self.find_batch_impl::<Avx512, _, _, _, _>(items, hash, eq, out),
            #[cfg(all(target_arch = "x86_64", not(target_feature = "avx512bw")))]
            GroupKind::Avx512 => unsafe { self.find_batch_avx512(items, hash, eq, out) },
            #[cfg(target_arch = "x86_64")]
            GroupKind::Sse2 => self.find_batch_impl::<Sse2, _, _, _, _>(items, hash, eq, out),
            GroupKind::Swar => self.find_batch_impl::<Swar, _, _, _, _>(items, hash, eq, out),
        }
    }

    // --- updates --------------------------------------------------------------

    /// Store `value` for `hash`. The table must have room (`growth_left > 0`)
    /// and the key must not be present. Returns the bucket index.
    #[inline]
    pub fn insert_no_grow(&mut self, hash: u64, value: T) -> usize {
        assert!(self.growth_left > 0, "RawTable::insert_no_grow without room");
        let index = self.insert_slot(hash);
        self.record(index, hash);
        unsafe { ptr::write(self.bucket(index), value) };
        index
    }

    #[inline(always)]
    fn record(&mut self, index: usize, hash: u64) {
        let old = unsafe { *self.ctrl.as_ptr().add(index) };
        self.growth_left -= (old == EMPTY) as usize;
        self.set_ctrl(index, Self::tag(hash));
        self.items += 1;
    }

    /// Take the element out of bucket `index` (which must be full).
    pub fn remove(&mut self, index: usize) -> T {
        let c = self.erase_byte(index);
        self.set_ctrl(index, c);
        self.growth_left += (c == EMPTY) as usize;
        self.items -= 1;
        unsafe { ptr::read(self.bucket(index)) }
    }

    /// Drop every element, keeping the allocation.
    pub fn clear(&mut self) {
        if needs_drop::<T>() && self.items != 0 {
            // Mark each slot free before dropping it, in case a drop panics.
            let mut it = self.iter();
            while let Some(i) = it.next() {
                self.set_ctrl(i, EMPTY);
                self.items -= 1;
                unsafe { ptr::drop_in_place(self.bucket(i)) };
            }
        }
        self.reset();
    }

    /// Forget every element without dropping it (they have been moved out).
    pub fn clear_no_drop(&mut self) {
        self.reset();
    }

    /// Elements are gone (moved out); only the allocation is left to free.
    pub fn forget_items(&mut self) {
        self.items = 0;
    }

    /// Move every element into a fresh table of `buckets`, rehashing with
    /// `hash`. If `hash` panics, the elements already moved are dropped with
    /// the new table and the rest stay here: memory-safe, but entries are lost.
    pub fn resize(&mut self, buckets: usize, hash: impl Fn(&T) -> u64) {
        debug_assert!(capacity_of(buckets) >= self.items);
        let mut new = RawTable::<T>::with_buckets(self.kind, buckets);
        struct Guard<'a, T> {
            old: &'a mut RawTable<T>,
            moved: usize,
            done: bool,
        }
        impl<T> Drop for Guard<'_, T> {
            fn drop(&mut self) {
                if !self.done {
                    let mut it = self.old.iter();
                    for _ in 0..self.moved {
                        let i = it.next().unwrap();
                        self.old.set_ctrl(i, EMPTY);
                        self.old.items -= 1;
                    }
                }
            }
        }
        {
            let mut g = Guard { old: &mut *self, moved: 0, done: false };
            let mut it = g.old.iter();
            while let Some(i) = it.next() {
                let src = g.old.bucket(i);
                let h = hash(unsafe { &*src });
                let slot = new.insert_slot(h);
                new.record(slot, h);
                unsafe { ptr::copy_nonoverlapping(src, new.bucket(slot), 1) };
                g.moved += 1;
            }
            g.done = true;
        }
        self.items = 0;
        std::mem::swap(self, &mut new);
        // `new` is now the old table with nothing left in it; dropping it frees it.
    }

    /// Copy the table, bucket for bucket (tombstones included, so every
    /// probe sequence stays valid).
    pub fn clone_table(&self) -> RawTable<T>
    where
        T: Clone,
    {
        if self.mask == 0 {
            return RawTable::new(self.kind);
        }
        let mut new = RawTable::<T>::with_buckets(self.kind, self.mask + 1);
        let mut it = self.iter();
        while let Some(i) = it.next() {
            let c = unsafe { (*self.bucket(i)).clone() };
            unsafe { ptr::write(new.bucket(i), c) };
            new.set_ctrl(i, unsafe { *self.ctrl.as_ptr().add(i) });
            new.items += 1;
        }
        unsafe { ptr::copy_nonoverlapping(self.ctrl.as_ptr(), new.ctrl.as_ptr(), self.ctrl_len) };
        new.growth_left = self.growth_left;
        new
    }

    pub fn iter(&self) -> RawIter {
        RawIter::new(self)
    }
}

impl<T> Drop for RawTable<T> {
    fn drop(&mut self) {
        if self.mask == 0 {
            return;
        }
        if needs_drop::<T>() && self.items != 0 {
            let mut it = self.iter();
            while let Some(i) = it.next() {
                unsafe { ptr::drop_in_place(self.bucket(i)) };
            }
        }
        let buckets = self.mask + 1;
        unsafe {
            let base = self.ctrl.as_ptr().sub(buckets * size_of::<T>());
            dealloc(base, Self::layout(buckets));
        }
    }
}

/// Full lanes among `valid` in the group at `ctrl`.
#[inline]
fn full_mask(kind: GroupKind, ctrl: *const u8, valid: u64) -> u64 {
    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx512bw")]
    unsafe fn avx512(ctrl: *const u8, valid: u64) -> u64 {
        unsafe { Avx512::load(ctrl) }.match_full(valid)
    }
    match kind {
        #[cfg(target_arch = "x86_64")]
        GroupKind::Avx512 => unsafe { avx512(ctrl, valid) },
        #[cfg(target_arch = "x86_64")]
        GroupKind::Sse2 => unsafe { Sse2::load(ctrl) }.match_full(valid),
        GroupKind::Swar => unsafe { Swar::load(ctrl) }.match_full(valid),
    }
}

/// Walks the full buckets of a table, yielding indices. It holds no borrow:
/// the owner must keep the table alive and its control bytes unchanged,
/// except for the slot just yielded.
pub(crate) struct RawIter {
    ctrl: *const u8,
    buckets: usize,
    base: usize,
    cur: u64,
    left: usize,
    kind: GroupKind,
}

unsafe impl Send for RawIter {}
unsafe impl Sync for RawIter {}

impl Clone for RawIter {
    fn clone(&self) -> Self {
        RawIter { ..*self }
    }
}

impl RawIter {
    fn new<T>(t: &RawTable<T>) -> RawIter {
        let mut it = RawIter {
            ctrl: t.ctrl.as_ptr(),
            buckets: t.mask + 1,
            base: 0,
            cur: 0,
            left: t.items,
            kind: t.kind,
        };
        if t.items != 0 {
            it.cur = it.load();
        }
        it
    }

    fn load(&self) -> u64 {
        // Lanes past the end of a table smaller than a group are copies.
        let valid = self.kind.valid_lanes(self.buckets - self.base);
        full_mask(self.kind, unsafe { self.ctrl.add(self.base) }, valid)
    }

    pub fn remaining(&self) -> usize {
        self.left
    }
}

impl Iterator for RawIter {
    type Item = usize;
    #[inline]
    fn next(&mut self) -> Option<usize> {
        loop {
            if self.cur != 0 {
                let bit = (self.cur.trailing_zeros() >> self.kind.lane_shift()) as usize;
                self.cur &= self.cur - 1;
                self.left -= 1;
                return Some(self.base + bit);
            }
            if self.left == 0 {
                return None;
            }
            self.base += self.kind.width();
            self.cur = self.load();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn xorshift(s: &mut u64) -> u64 {
        *s ^= *s << 13;
        *s ^= *s >> 7;
        *s ^= *s << 17;
        *s
    }

    /// Control bytes drawn from {EMPTY, DELETED, a few tags} so every kind of
    /// byte, and matches and near-misses, occur in the same group.
    fn random_ctrl(s: &mut u64, n: usize) -> Vec<u8> {
        (0..n)
            .map(|_| match xorshift(s) % 6 {
                0 => EMPTY,
                1 => DELETED,
                2 => 0x01,
                3 => 0x00,
                4 => 0x7f,
                _ => (xorshift(s) % 128) as u8,
            })
            .collect()
    }

    /// Lane `i`'s marker bit in a mask.
    fn bit<G: Group>(i: usize) -> u64 {
        1u64 << ((i << G::SHIFT) + (1 << G::SHIFT) - 1)
    }

    fn lanes<G: Group>(mask: u64) -> u64 {
        (0..G::WIDTH).filter(|&i| mask & bit::<G>(i) != 0).fold(0, |m, i| m | 1 << i)
    }

    fn check<G: Group>(s: &mut u64, kind_valid: impl Fn(usize) -> u64) {
        for _ in 0..20_000 {
            let c = random_ctrl(s, 64);
            let tag = [0x01, 0x00, 0x7f, (xorshift(s) % 128) as u8][(xorshift(s) % 4) as usize];
            let n = (xorshift(s) % (G::WIDTH as u64 + 3)) as usize;
            let g = unsafe { G::load(c.as_ptr()) };
            let lane = |f: &dyn Fn(u8) -> bool| (0..G::WIDTH).filter(|&i| f(c[i])).fold(0u64, |m, i| m | 1 << i);
            let ctx = format!("ctrl {:02x?} tag {tag:#x} n {n}", &c[..G::WIDTH]);
            // Tag matches: all true matches, plus at most FULL lanes.
            let (got, want) = (lanes::<G>(g.match_byte(tag)), lane(&|b| b == tag));
            assert_eq!(got & want, want, "missed a match: {ctx}");
            assert!(lane(&|b| b & 0x80 == 0) & got == got, "flagged an EMPTY or DELETED lane: {ctx}");
            assert_eq!(lanes::<G>(g.match_empty()), lane(&|b| b == EMPTY), "{ctx}");
            assert_eq!(lanes::<G>(g.match_empty_or_deleted()), lane(&|b| b & 0x80 != 0), "{ctx}");
            let valid = kind_valid(n);
            let full = g.match_full(valid);
            let first_n = if n >= G::WIDTH { u64::MAX >> (64 - G::WIDTH) } else { (1u64 << n) - 1 };
            assert_eq!(lanes::<G>(full), lane(&|b| b & 0x80 == 0) & first_n, "{ctx}");
            // Only marker bits are ever set: `m & (m - 1)` walks the matches.
            for m in [g.match_byte(tag), g.match_empty(), full] {
                let mut m = m;
                let mut count = 0;
                while m != 0 {
                    assert!(((m.trailing_zeros() >> G::SHIFT) as usize) < G::WIDTH);
                    m &= m - 1;
                    count += 1;
                }
                assert!(count <= G::WIDTH);
            }
        }
    }

    #[test]
    fn swar_group_matches_the_scalar_reference() {
        check::<Swar>(&mut 0x1234_5678_9abc_def1, |n| GroupKind::Swar.valid_lanes(n));
    }

    #[cfg(target_arch = "x86_64")]
    #[test]
    fn sse2_group_matches_the_scalar_reference() {
        check::<Sse2>(&mut 0x0bad_cafe_f00d_1234, |n| GroupKind::Sse2.valid_lanes(n));
    }

    #[cfg(target_arch = "x86_64")]
    #[test]
    fn sse2_wrapped_load_rotates() {
        check_wrapped::<Sse2>(&mut 0x3141_5926_5358_9793);
    }

    #[cfg(target_arch = "x86_64")]
    #[test]
    fn avx512_group_matches_the_scalar_reference() {
        if !std::arch::is_x86_feature_detected!("avx512bw") {
            eprintln!("no AVX512BW here; skipped");
            return;
        }
        #[target_feature(enable = "avx512bw")]
        fn run() {
            check::<Avx512>(&mut 0x0fed_cba9_8765_4321, |n| GroupKind::Avx512.valid_lanes(n));
        }
        unsafe { run() }
    }

    /// `load_wrapped` against a scalar rotation of the control bytes, for
    /// every position that wraps, in tables with no tail.
    fn check_wrapped<G: Group>(s: &mut u64) {
        for n in [64usize, 128, 512, 4096] {
            let c = random_ctrl(s, n);
            for pos in n - G::WIDTH + 1..n {
                let g = unsafe { G::load_wrapped(c.as_ptr(), pos, n) };
                let want = |f: &dyn Fn(u8) -> bool| {
                    (0..G::WIDTH).filter(|&i| f(c[(pos + i) % n])).fold(0u64, |m, i| m | 1 << i)
                };
                assert_eq!(lanes::<G>(g.match_empty()), want(&|b| b == EMPTY), "n {n} pos {pos}");
                assert_eq!(lanes::<G>(g.match_empty_or_deleted()), want(&|b| b & 0x80 != 0), "n {n} pos {pos}");
            }
        }
    }

    #[test]
    fn swar_wrapped_load_rotates() {
        check_wrapped::<Swar>(&mut 0x2468_ace0_1357_9bdf);
    }

    #[cfg(target_arch = "x86_64")]
    #[test]
    fn avx512_wrapped_load_rotates() {
        if !std::arch::is_x86_feature_detected!("avx512bw") {
            return;
        }
        #[target_feature(enable = "avx512bw")]
        fn run() {
            check_wrapped::<Avx512>(&mut 0x1357_9bdf_2468_ace1);
        }
        unsafe { run() }
    }

    #[test]
    fn capacity_and_buckets_agree() {
        for cap in 1..5000usize {
            let b = buckets_for(cap);
            assert!(b.is_power_of_two() && b >= MIN_BUCKETS);
            assert!(capacity_of(b) >= cap, "cap {cap} buckets {b}");
            if b > MIN_BUCKETS {
                assert!(capacity_of(b / 2) < cap, "cap {cap} buckets {b} is not the smallest");
            }
        }
    }
}
