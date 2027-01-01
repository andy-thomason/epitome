//! `epitome_gpu`: what a program with `#[epitome::target("gfx950")]` kernels uses to
//! launch them, and the launch runtime behind it. The emulator is native code, in
//! `libepitome_emu_launch` (the `epitome-emu-launch` crate, a shared library the driver
//! links the program with); this forwards to it.
//!
//! ```ignore
//! use epitome_gpu::launch;
//!
//! #[epitome::target("gfx950")]
//! fn kernel(out: &mut [u32], n: u32) { unsafe { asm!(..) } }
//!
//! // 4 blocks of 96 threads (two waves each, the second half full):
//! launch!(kernel(&mut out, n), grid = 4, block = 96);
//! kernel(&mut out, n);          // the same as grid = 1, block = 64
//! ```
//!
//! A shape is a number, or two or three (`(4, 4)`, `[4, 4, 1]`): the grid's size in
//! blocks, a block's in threads, as in HIP's `<<<grid, block>>>`. The launch is
//! synchronous: the call returns when every wave has run. A program can give its own
//! `__epitome_launch` instead (`--launch-runtime none`).
#![no_std]
#![allow(clippy::all)]

#[link(name = "epitome_emu_launch")]
unsafe extern "C" {
    fn epitome_launch_gfx950(image: *const u8, kernel: *const u8, kernel_len: usize, args: *const u64, kinds: *const u8, nargs: usize, ret: u8) -> u64;
    fn epitome_gpu_set_config(gx: u32, gy: u32, gz: u32, bx: u32, by: u32, bz: u32, shared: u32);
    fn epitome_gpu_alloc(bytes: u64) -> u64;
    fn epitome_gpu_write(dst: u64, src: *const u8, n: usize);
    fn epitome_gpu_read(src: u64, dst: *mut u8, n: usize) -> bool;
}

/// A buffer in the device's memory, which stays there from one launch to the next. A kernel takes
/// its address (`buf.addr()`, a `u64`) and reads and writes it with `in(sgpr64)` of that parameter:
///
/// ```ignore
/// let w = epitome_gpu::DeviceBuf::from_slice(&weights);          // uploaded once
/// let mut y = epitome_gpu::DeviceBuf::<f32>::new(n);             // zeroed
/// epitome_gpu::launch!(kernel(w.addr(), y.addr()), grid = 4, block = 64);
/// y.download(&mut out);
/// ```
///
/// Device buffers are never freed (the device's memory lasts as long as the program).
pub struct DeviceBuf<T> {
    addr: u64,
    len: usize,
    _marker: core::marker::PhantomData<T>,
}

impl<T: Copy> DeviceBuf<T> {
    /// `len` elements, zeroed.
    pub fn new(len: usize) -> DeviceBuf<T> {
        let addr = unsafe { epitome_gpu_alloc((len * core::mem::size_of::<T>()) as u64) };
        DeviceBuf { addr, len, _marker: core::marker::PhantomData }
    }

    /// A buffer holding a copy of `data`.
    pub fn from_slice(data: &[T]) -> DeviceBuf<T> {
        let b = DeviceBuf::new(data.len());
        b.upload(data);
        b
    }

    /// The device address, to give a kernel.
    pub fn addr(&self) -> u64 {
        self.addr
    }

    pub fn len(&self) -> usize {
        self.len
    }

    /// Copies `data` (at most `len` elements) to the start of the buffer.
    pub fn upload(&self, data: &[T]) {
        assert!(data.len() <= self.len, "upload of more than the buffer holds");
        unsafe { epitome_gpu_write(self.addr, data.as_ptr() as *const u8, data.len() * core::mem::size_of::<T>()) }
    }

    /// Copies the start of the buffer to `out` (at most `len` elements).
    pub fn download(&self, out: &mut [T]) {
        assert!(out.len() <= self.len, "download of more than the buffer holds");
        let ok = unsafe { epitome_gpu_read(self.addr, out.as_mut_ptr() as *mut u8, out.len() * core::mem::size_of::<T>()) };
        assert!(ok, "download of device memory that is not there");
    }
}

/// Called where the host calls a kernel: see `epitome-emu-launch` for the arguments.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __epitome_launch(image: *const u8, kernel: *const u8, kernel_len: usize, args: *const u64, kinds: *const u8, nargs: usize, ret: u8) -> u64 {
    unsafe { epitome_launch_gfx950(image, kernel, kernel_len, args, kinds, nargs, ret) }
}

/// A launch's grid or block size, from a number or a tuple or array of two or three.
pub trait IntoDim3 {
    fn dim3(self) -> [u32; 3];
}

impl IntoDim3 for u32 {
    fn dim3(self) -> [u32; 3] {
        [self, 1, 1]
    }
}

impl IntoDim3 for (u32, u32) {
    fn dim3(self) -> [u32; 3] {
        [self.0, self.1, 1]
    }
}

impl IntoDim3 for (u32, u32, u32) {
    fn dim3(self) -> [u32; 3] {
        [self.0, self.1, self.2]
    }
}

impl IntoDim3 for [u32; 3] {
    fn dim3(self) -> [u32; 3] {
        self
    }
}

/// Sets the shape of this thread's next kernel call (the call forgets it).
pub fn set_config(grid: [u32; 3], block: [u32; 3], shared: u32) {
    unsafe { epitome_gpu_set_config(grid[0], grid[1], grid[2], block[0], block[1], block[2], shared) }
}

/// `launch!(kernel(args..), grid = G, block = B)` calls `kernel(args..)` with a grid of `G`
/// blocks of `B` threads (and `shared = bytes` of dynamic LDS, which is not emulated yet).
#[macro_export]
macro_rules! launch {
    ($($kernel:ident)::+ ( $($arg:expr),* $(,)? ), grid = $grid:expr, block = $block:expr $(, shared = $shared:expr)? $(,)?) => {{
        $crate::set_config($crate::IntoDim3::dim3($grid), $crate::IntoDim3::dim3($block), 0 $(+ $shared)?);
        $($kernel)::+($($arg),*)
    }};
}
