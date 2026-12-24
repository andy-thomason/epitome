//! Hello, world on a GPU: lane `i` of the workgroup stores byte `i` of the
//! message into the output buffer.

#![no_std]
#![feature(abi_gpu_kernel, stdarch_amdgpu)]

use core::arch::amdgpu::workitem_id_x;

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    loop {}
}

static MESSAGE: [u8; 14] = *b"Hello, world!\n";

#[unsafe(no_mangle)]
pub extern "gpu-kernel" fn hello(out: *mut u8) {
    let i = workitem_id_x() as usize;
    if i < MESSAGE.len() {
        unsafe { *out.add(i) = MESSAGE[i] };
    }
}
