//! Launching a gfx950 kernel of a host program on the emulated MI355X.
//!
//! `epitome-rustc` compiles `#[epitome::target("gfx950")]` functions (whose bodies are
//! `asm!`) into an image (`epitome_codegen::flat`) that the host program carries, and
//! calls `__epitome_launch` where the host calls the kernel. For this machine that call
//! is `epitome_launch_gfx950`, here, in a shared library the program is linked with: it
//! loads the image into an emulated wave's memory, puts the arguments in the kernel
//! argument segment, runs the kernel to its `s_endpgm`, and copies back what the kernel
//! may have written.
//!
//! ## The dispatch
//!
//! A launch has a *grid* of blocks (workgroups) of *threads* (work-items), as in HIP's
//! `kernel<<<grid, block>>>`: `epitome_gpu_set_config` sets the shape of the next launch (the
//! default is one block of 64 threads). The blocks run one after another, each as
//! `ceil(threads / 64)` waves of 64 lanes (the last may be partial: EXEC says), each wave
//! to its `s_endpgm` before the next starts. A wave starts as the hardware's does:
//! `s[4:5]` the kernel argument segment, `s6`, `s7` and `s8` the block's id (x, y, z), and
//! `v0` the work-item's id in the block, packed as gfx90a and later have it: x in bits 0 to
//! 9, y in 10 to 19, z in 20 to 29. The argument segment holds, after the arguments' words,
//! six more: the grid's size in blocks (x, y, z) and the block's size in threads.
//!
//! Not emulated: the waves of a block do not run together, so `s_barrier` and LDS
//! (`ds_*`) are not there; a kernel that needs them stops with an error.
//!
//! ## Device memory
//!
//! The machine's memory lasts from launch to launch (the image is written again, and what was
//! decoded forgotten, only when the image differs): `epitome_gpu_alloc` hands out zeroed buffers from
//! `0x1_0000_0000` up (never freed), `epitome_gpu_write` and `epitome_gpu_read` copy to and from them.
//! A kernel takes a buffer's address as a `u64` parameter. (`epitome_gpu::DeviceBuf` is the program's
//! side of it.) A slice passed to a kernel is still copied in and out on each launch, at `0x1000_0000`.
//!
//! The arguments are the host's, in `u64` words with a kind each: 0 an integer, 1 an
//! `f32`, 2 an `f64`, and 3 and 4 for a `&[T]` and `&mut [T]` of plain numbers, as three
//! words (address, length, element size). The kernel reads its argument segment, which
//! `s[4:5]` points to as in a real dispatch, one 8-byte word for each (and three for a
//! slice, the first the slice's address *in the machine's memory*, where a copy of it
//! was put). The wave has 64 lanes, `v0` holding each lane's number.
//!
//! A kernel gives no value (kind 3); anything that goes wrong (an instruction the
//! emulator does not have, a memory fault, no `s_endpgm` in 100 million instructions) is
//! written to stderr and the host aborts, as the RISC-V launch runtime does.

use std::cell::Cell;
use std::sync::Mutex;

use epitome_codegen::target::Target;
use epitome_emu::{Stop, generated::gfx950, rt::Wave, Gpu};

/// Where the kernel argument segment is, and where the copies of slices start.
const KERNARG: u64 = 0x0800_0000;
const HEAP: u64 = 0x1000_0000;
/// Where device buffers (`epitome_gpu_alloc`) start. They stay from launch to launch.
const DEVICE: u64 = 0x1_0000_0000;

/// The shape of a launch: the grid's size in blocks, a block's in threads, and the bytes of
/// dynamic LDS (not emulated yet, so kept only to be asked for).
#[derive(Clone, Copy)]
struct Config {
    grid: [u32; 3],
    block: [u32; 3],
    shared: u32,
}

const DEFAULT: Config = Config { grid: [1, 1, 1], block: [64, 1, 1], shared: 0 };

thread_local! {
    /// The next launch's shape, set by `epitome_gpu_set_config`, forgotten by the launch.
    static CONFIG: Cell<Config> = const { Cell::new(DEFAULT) };
}

/// Sets the shape of this thread's next launch.
#[unsafe(no_mangle)]
pub extern "C" fn epitome_gpu_set_config(gx: u32, gy: u32, gz: u32, bx: u32, by: u32, bz: u32, shared: u32) {
    CONFIG.with(|c| c.set(Config { grid: [gx, gy, gz], block: [bx, by, bz], shared }));
}

/// A parsed image: where it loads, its contents, and its symbols.
struct Image<'a> {
    machine: &'a str,
    base: u64,
    bytes: &'a [u8],
    symbols: Vec<(&'a str, u64)>,
}

fn le<const N: usize>(b: &[u8], at: usize) -> Option<[u8; N]> {
    b.get(at..at + N)?.try_into().ok()
}

/// Reads what `FlatImage::encode` wrote.
fn parse(b: &[u8]) -> Result<Image<'_>, String> {
    let bad = || "the image is cut short".to_string();
    if b.get(..4) != Some(b"EPIM") {
        return Err("not an image".into());
    }
    let mlen = u16::from_le_bytes(le(b, 4).ok_or_else(bad)?) as usize;
    let machine = std::str::from_utf8(b.get(6..6 + mlen).ok_or_else(bad)?).map_err(|e| e.to_string())?;
    let mut at = 6 + mlen;
    let base = u64::from_le_bytes(le(b, at).ok_or_else(bad)?);
    let len = u64::from_le_bytes(le(b, at + 8).ok_or_else(bad)?) as usize;
    let n = u32::from_le_bytes(le(b, at + 16).ok_or_else(bad)?) as usize;
    at += 20;
    let mut symbols = Vec::new();
    for _ in 0..n {
        let l = u16::from_le_bytes(le(b, at).ok_or_else(bad)?) as usize;
        let name = std::str::from_utf8(b.get(at + 2..at + 2 + l).ok_or_else(bad)?).map_err(|e| e.to_string())?;
        let addr = u64::from_le_bytes(le(b, at + 2 + l).ok_or_else(bad)?);
        symbols.push((name, addr));
        at += 10 + l;
    }
    Ok(Image { machine, base, bytes: b.get(at..at + len).ok_or_else(bad)?, symbols })
}


/// The machine's state beyond the wave: the image in memory, and the device buffers' next address.
struct Device {
    gpu: Gpu,
    image: Vec<u8>,
    next: u64,
}

static DEVICE_STATE: Mutex<Option<Device>> = Mutex::new(None);

fn with_device<R>(f: impl FnOnce(&mut Device) -> R) -> R {
    let mut guard = DEVICE_STATE.lock().unwrap_or_else(|e| e.into_inner());
    let dev = guard.get_or_insert_with(|| {
        let mut gpu = gfx950::gpu(Target::gfx950());
        gpu.cache_decoding(true);
        Device { gpu, image: Vec::new(), next: DEVICE }
    });
    f(dev)
}

/// Allocates `bytes` of device memory (zeroed, 256-byte aligned) and gives its address, which a kernel
/// takes as an argument and reads and writes. Buffers last for the program (there is no `free` yet).
#[unsafe(no_mangle)]
pub extern "C" fn epitome_gpu_alloc(bytes: u64) -> u64 {
    with_device(|d| {
        let at = d.next;
        d.gpu.mem.map(at, bytes);
        d.next = (at + bytes + 255) & !255;
        at
    })
}

/// Copies `n` bytes from the host's `src` to the device address `dst`.
///
/// # Safety
/// `src` is `n` readable bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn epitome_gpu_write(dst: u64, src: *const u8, n: usize) {
    let data = if n == 0 { &[][..] } else { unsafe { std::slice::from_raw_parts(src, n) } };
    with_device(|d| d.gpu.mem.write_bytes(dst, data));
}

/// Copies `n` bytes from the device address `src` to the host's `dst`; false if some of it was never mapped.
///
/// # Safety
/// `dst` is `n` writable bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn epitome_gpu_read(src: u64, dst: *mut u8, n: usize) -> bool {
    let out = if n == 0 { &mut [][..] } else { unsafe { std::slice::from_raw_parts_mut(dst, n) } };
    with_device(|d| d.gpu.mem.read_bytes(src, out).is_ok())
}

/// What a launch needs of the host's arguments, copied.
enum Arg {
    Word(u64),
    Slice { host: *const u8, len: usize, size: usize, back: bool },
}

fn launch(image: &[u8], kernel: &str, args: &[Arg], ret: u8) -> Result<u64, String> {
    let img = parse(image)?;
    if img.machine != "gfx950" {
        return Err(format!("an image for {}, not gfx950", img.machine));
    }
    if ret != 3 {
        return Err("a gfx950 kernel gives no value".into());
    }
    let entry = img.symbols.iter().find(|(n, _)| *n == kernel).ok_or_else(|| format!("the image has no kernel `{kernel}`"))?.1;

    let mut guard = DEVICE_STATE.lock().unwrap_or_else(|e| e.into_inner());
    let dev = guard.get_or_insert_with(|| {
        let mut gpu = gfx950::gpu(Target::gfx950());
        gpu.cache_decoding(true);
        Device { gpu, image: Vec::new(), next: DEVICE }
    });
    let gpu = &mut dev.gpu;
    gpu.wave = Wave::default();
    gpu.retired = 0;
    // (The image is written, and what was decoded forgotten, only when it is not the one there.)
    if dev.image != image {
        gpu.mem.write_bytes(img.base, img.bytes);
        gpu.flush_decoded();
        dev.image = image.to_vec();
    }

    // The arguments: words in the segment; a slice's contents copied to the heap.
    let mut words: Vec<u64> = Vec::new();
    let mut copies: Vec<(u64, *mut u8, usize)> = Vec::new();
    let mut heap = HEAP;
    for a in args {
        match *a {
            Arg::Word(w) => words.push(w),
            Arg::Slice { host, len, size, back } => {
                let n = len * size;
                // (Safety: the host passes the address and extent of a slice it holds.)
                let data = if n == 0 { &[][..] } else { unsafe { std::slice::from_raw_parts(host, n) } };
                gpu.mem.write_bytes(heap, data);
                words.extend([heap, len as u64, size as u64]);
                if back {
                    copies.push((heap, host as *mut u8, n));
                }
                heap = (heap + n as u64 + 255) & !255;
            }
        }
    }
    for (i, w) in words.iter().enumerate() {
        gpu.mem.write_uint(KERNARG + 8 * i as u64, 8, *w);
    }

    // The shape of the launch, and the hidden words that follow the arguments in the segment.
    let cfg = CONFIG.with(|c| c.replace(DEFAULT));
    if cfg.shared != 0 {
        return Err("dynamic shared memory (LDS) is not emulated yet".into());
    }
    let threads = cfg.block.iter().map(|&d| d as u64).product::<u64>();
    if cfg.grid.contains(&0) || cfg.block.contains(&0) || threads > 1024 || cfg.block.iter().any(|&d| d > 1024) {
        return Err(format!("a launch of grid {:?} of blocks of {:?}: a block has 1 to 1024 threads and a grid at least one block", cfg.grid, cfg.block));
    }
    let hidden = cfg.grid.iter().chain(&cfg.block);
    for (i, w) in hidden.enumerate() {
        gpu.mem.write_uint(KERNARG + 8 * (words.len() + i) as u64, 8, *w as u64);
    }
    let waves = threads.div_ceil(64) as usize;
    let [bx, by, _] = cfg.block.map(|d| d as u64);
    let mut retired = 0;
    for gz in 0..cfg.grid[2] {
        for gy in 0..cfg.grid[1] {
            for gx in 0..cfg.grid[0] {
                for wave in 0..waves {
                    gpu.wave = Wave::default();
                    let lanes = (threads as usize - 64 * wave).min(64);
                    gpu.launch(lanes, KERNARG);
                    // Each lane's work-item id in the block, packed.
                    for lane in 0..lanes {
                        let t = (64 * wave + lane) as u64;
                        let (x, y, z) = (t % bx, (t / bx) % by, t / (bx * by));
                        gpu.wave.vset(0, lane, (x | y << 10 | z << 20) as u32);
                    }
                    gpu.wave.sgpr[6..9].copy_from_slice(&[gx, gy, gz]);
                    gpu.wave.pc = entry;
                    let before = gpu.retired;
                    match gpu.run(None, 100_000_000) {
                        Ok(Stop::Reached) if gpu.wave.halted => {}
                        Ok(_) => return Err(format!("the kernel did not finish: {} instructions (block {gx},{gy},{gz})", gpu.retired - before)),
                        Err(e) => return Err(format!("{e} (block {gx},{gy},{gz}, wave {wave}, pc {:#x}, {} instructions)", gpu.wave.pc, gpu.retired - before)),
                    }
                    retired += gpu.retired - before;
                }
            }
        }
    }
    if std::env::var_os("EPITOME_GPU_TRACE").is_some() {
        eprintln!("epitome launch (gfx950): {kernel}: grid {:?} of blocks of {:?}: {retired} instructions", cfg.grid, cfg.block);
    }
    for (addr, host, n) in copies {
        // (Safety: as above, for a `&mut` slice.)
        let out = unsafe { std::slice::from_raw_parts_mut(host, n) };
        gpu.mem.read_bytes(addr, out).map_err(|e| e.to_string())?;
    }
    Ok(0)
}

/// `__epitome_launch` for gfx950: see the module's comment. `image` is the image's
/// bytes (its own header says how long it is), `kernel` the kernel's symbol.
///
/// # Safety
/// The pointers are what `epitome-rustc`'s generated call passes: `args` has a word for
/// each argument (three for a slice), `kinds` one byte each, and a slice's address and
/// length are those of a slice the host holds.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn epitome_launch_gfx950(
    image: *const u8,
    kernel: *const u8,
    kernel_len: usize,
    args: *const u64,
    kinds: *const u8,
    nargs: usize,
    ret: u8,
) -> u64 {
    // The image's own header gives its length: read it in two steps.
    let header = unsafe { std::slice::from_raw_parts(image, 6) };
    let mlen = u16::from_le_bytes([header[4], header[5]]) as usize;
    let fixed = unsafe { std::slice::from_raw_parts(image, 6 + mlen + 20) };
    let len = u64::from_le_bytes(fixed[6 + mlen + 8..6 + mlen + 16].try_into().unwrap()) as usize;
    let nsyms = u32::from_le_bytes(fixed[6 + mlen + 16..6 + mlen + 20].try_into().unwrap()) as usize;
    // (The symbols' extent: walk them.)
    let mut extent = 6 + mlen + 20;
    for _ in 0..nsyms {
        let l = u16::from_le_bytes(unsafe { [*image.add(extent), *image.add(extent + 1)] }) as usize;
        extent += 10 + l;
    }
    let image = unsafe { std::slice::from_raw_parts(image, extent + len) };
    let kernel = unsafe { std::slice::from_raw_parts(kernel, kernel_len) };
    let kinds = if nargs == 0 { &[][..] } else { unsafe { std::slice::from_raw_parts(kinds, nargs) } };
    let mut at = 0;
    let mut list = Vec::new();
    for &k in kinds {
        match k {
            3 | 4 => {
                let w = |i: usize| unsafe { *args.add(at + i) };
                list.push(Arg::Slice { host: w(0) as *const u8, len: w(1) as usize, size: w(2) as usize, back: k == 4 });
                at += 3;
            }
            _ => {
                list.push(Arg::Word(unsafe { *args.add(at) }));
                at += 1;
            }
        }
    }
    let name = String::from_utf8_lossy(kernel).into_owned();
    match launch(image, &name, &list, ret) {
        Ok(v) => v,
        Err(e) => {
            eprintln!("epitome launch (gfx950): {name}: {e}");
            std::process::abort();
        }
    }
}
