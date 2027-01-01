//! Byte-addressed little-endian memory, in pages made as they are written.

use std::collections::HashMap;

use crate::error::Error;

const PAGE: u64 = 4096;

/// A hasher for page numbers: a multiply, since they are small integers and the table is hit
/// on every load and store.
#[derive(Default, Clone, Copy)]
pub struct PageHasher(u64);

impl std::hash::Hasher for PageHasher {
    fn finish(&self) -> u64 {
        self.0
    }
    fn write(&mut self, bytes: &[u8]) {
        for &b in bytes {
            self.0 = (self.0 ^ b as u64).wrapping_mul(0x100_0000_01b3);
        }
    }
    fn write_u64(&mut self, n: u64) {
        self.0 = n.wrapping_mul(0x9e37_79b9_7f4a_7c15);
        self.0 ^= self.0 >> 29;
    }
}

type Pages = HashMap<u64, Box<[u8; PAGE as usize]>, std::hash::BuildHasherDefault<PageHasher>>;

#[derive(Clone, Default)]
pub struct Memory {
    pages: Pages,
}

impl Memory {
    pub fn new() -> Memory {
        Memory::default()
    }

    pub fn write_bytes(&mut self, addr: u64, bytes: &[u8]) {
        let mut done = 0usize;
        while done < bytes.len() {
            let a = addr.wrapping_add(done as u64);
            let off = (a % PAGE) as usize;
            let n = (PAGE as usize - off).min(bytes.len() - done);
            let page = self.pages.entry(a / PAGE).or_insert_with(|| Box::new([0; PAGE as usize]));
            page[off..off + n].copy_from_slice(&bytes[done..done + n]);
            done += n;
        }
    }

    /// Maps the pages of `len` bytes from `addr` (zeroed where they are new), so that they can be read
    /// before anything is written to them.
    pub fn map(&mut self, addr: u64, len: u64) {
        if len == 0 {
            return;
        }
        for page in addr / PAGE..=(addr + len - 1) / PAGE {
            self.pages.entry(page).or_insert_with(|| Box::new([0; PAGE as usize]));
        }
    }

    pub fn read_bytes(&self, addr: u64, out: &mut [u8]) -> Result<(), Error> {
        let mut done = 0usize;
        while done < out.len() {
            let a = addr.wrapping_add(done as u64);
            let off = (a % PAGE) as usize;
            let n = (PAGE as usize - off).min(out.len() - done);
            let page = self.pages.get(&(a / PAGE)).ok_or(Error::Fault { addr: a })?;
            out[done..done + n].copy_from_slice(&page[off..off + n]);
            done += n;
        }
        Ok(())
    }

    /// As many bytes as are mapped from `addr`, up to `out.len()`: the
    /// instruction fetch, which may be shorter than the longest instruction
    /// at the end of the code.
    pub fn read_some(&self, addr: u64, out: &mut [u8]) -> usize {
        let mut n = 0;
        while n < out.len() {
            let a = addr.wrapping_add(n as u64);
            match self.pages.get(&(a / PAGE)) {
                Some(p) => out[n] = p[(a % PAGE) as usize],
                None => break,
            }
            n += 1;
        }
        n
    }

    /// A `bytes`-byte (1 to 8) little-endian value.
    pub fn read_uint(&self, addr: u64, bytes: usize) -> Result<u64, Error> {
        let mut b = [0u8; 8];
        self.read_bytes(addr, &mut b[..bytes])?;
        Ok(u64::from_le_bytes(b))
    }

    /// The low `bytes` bytes (1 to 8) of `v`, little-endian.
    pub fn write_uint(&mut self, addr: u64, bytes: usize, v: u64) {
        self.write_bytes(addr, &v.to_le_bytes()[..bytes]);
    }
}
