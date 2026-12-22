#![no_std]
#![no_main]

use core::arch::{asm, global_asm};
use core::panic::PanicInfo;

use limine::{BaseRevision, RequestsEndMarker, RequestsStartMarker};

#[used]
#[link_section = ".requests_start_marker"]
static _START_MARKER: RequestsStartMarker = RequestsStartMarker::new();

#[used]
#[link_section = ".requests"]
static BASE_REVISION: BaseRevision = BaseRevision::new();

#[used]
#[link_section = ".requests_end_marker"]
static _END_MARKER: RequestsEndMarker = RequestsEndMarker::new();

global_asm!(
    ".section .bss",
    ".align 16",
    "stack_bottom:",
    ".skip 65536",
    "stack_top:",

    ".section .text.boot",
    ".global _start",
    "_start:",
    "    mov rsp, stack_top",
    "    xor ebp, ebp",
    "    call kernel_main",
    "1:",
    "    cli",
    "    hlt",
    "    jmp 1b",
);

#[no_mangle]
pub extern "C" fn kernel_main() -> ! {
    assert!(BASE_REVISION.is_supported());

    loop {
        unsafe {
            asm!("hlt", options(nomem, nostack));
        }
    }
}

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {
        unsafe {
            asm!("cli", "hlt", options(nomem, nostack));
        }
    }
}
