//! Interned spellings: tokens carry a small integer, not a string.
//!
//! A `Sym` is the index of a spelling in a table that is per thread. It is a
//! `u32` and `Copy`, and copying, comparing or hashing it allocates nothing.
//! The table is per thread, so `Sym` is not `Send`: a preprocessor and its
//! tokens stay on one thread.

use std::cell::RefCell;
use std::collections::HashMap;
use std::hash::{BuildHasherDefault, Hasher};
use std::marker::PhantomData;

/// A fast hasher for short keys (FxHash).
#[derive(Default, Clone, Copy)]
pub struct Fx(u64);

impl Hasher for Fx {
    fn write(&mut self, bytes: &[u8]) {
        for chunk in bytes.chunks(8) {
            let mut w = [0u8; 8];
            w[..chunk.len()].copy_from_slice(chunk);
            self.write_u64(u64::from_le_bytes(w));
        }
    }

    fn write_u32(&mut self, i: u32) {
        self.write_u64(i as u64);
    }

    fn write_u64(&mut self, i: u64) {
        self.0 = (self.0.rotate_left(5) ^ i).wrapping_mul(0x517c_c1b7_2722_0a95);
    }

    fn finish(&self) -> u64 {
        self.0
    }
}

pub type FxMap<K, V> = HashMap<K, V, BuildHasherDefault<Fx>>;

/// An interned spelling.
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Debug)]
pub struct Sym(u32, PhantomData<*const ()>);

struct Interner {
    strs: Vec<&'static str>,
    map: FxMap<&'static str, u32>,
}

thread_local! {
    static INTERNER: RefCell<Interner> = RefCell::new(Interner { strs: vec![""], map: FxMap::default() });
}

impl Sym {
    /// The empty spelling.
    pub const EMPTY: Sym = Sym(0, PhantomData);

    pub fn new(s: &str) -> Sym {
        INTERNER.with(|i| {
            let mut i = i.borrow_mut();
            if s.is_empty() {
                return Sym::EMPTY;
            }
            if let Some(&id) = i.map.get(s) {
                return Sym(id, PhantomData);
            }
            // One allocation per distinct spelling, kept for the life of the process.
            let leaked: &'static str = Box::leak(s.to_owned().into_boxed_str());
            let id = i.strs.len() as u32;
            i.strs.push(leaked);
            i.map.insert(leaked, id);
            Sym(id, PhantomData)
        })
    }

    pub fn as_str(self) -> &'static str {
        INTERNER.with(|i| i.borrow().strs[self.0 as usize])
    }

    /// A dense index, for tables keyed by spelling.
    pub fn index(self) -> usize {
        self.0 as usize
    }
}
