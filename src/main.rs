#![no_std]
#![no_main]

extern crate alloc;

/// Alocador global
#[global_allocator]
static ALLOCATOR: redpowder::mem::heap::SyscallAllocator = redpowder::mem::heap::SyscallAllocator;

#[no_mangle]
#[link_section = ".text._start"]
pub extern "C" fn _start() -> ! {
    redpowder::window::starter::run("Slate", "/apps/system/slate/assets/slate.argb")
}

#[panic_handler]
fn panic(info: &core::panic::PanicInfo) -> ! {
    redpowder::println!("[Slate] PANIC: {:?}", info);
    redpowder::process::exit(1)
}
