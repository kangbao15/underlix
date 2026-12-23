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
    "    lea rsp, [rip + stack_top]",
    "    xor ebp, ebp",
    "    call kernel_main",
    "1:",
    "    cli",
    "    hlt",
    "    jmp 1b",
);

unsafe fn serial_init() {
    unsafe {
        for (port, value) in [
            (0x3F9u16, 0x00u8),
            (0x3FB, 0x80),
            (0x3F8, 0x01),
            (0x3F9, 0x00),
            (0x3FB, 0x03),
            (0x3FA, 0xC7),
            (0x3FC, 0x0B),
        ] {
            asm!("out dx, al", in("dx") port, in("al") value);
        }
    }
}

unsafe fn serial_write(text: &str) {
    for byte in text.bytes() {
        loop {
            let status: u8;
            unsafe {
                asm!("in al, dx", in("dx") 0x3FDu16, out("al") status);
            }
            if status & 0x20 != 0 {
                break;
            }
        }

        unsafe {
            asm!("out dx, al", in("dx") 0x3F8u16, in("al") byte);
        }
    }
}
#[no_mangle]
pub extern "C" fn kernel_main() -> ! {
    unsafe { serial_init(); serial_write("UNDERLIX: KERNEL MAIN ENTERED\r\n"); }
    unsafe {
        match BASE_REVISION.actual_revision() {
            Some(0) => serial_write("UNDERLIX: ACTUAL REVISION 0\r\n"),
            Some(1) => serial_write("UNDERLIX: ACTUAL REVISION 1\r\n"),
            Some(2) => serial_write("UNDERLIX: ACTUAL REVISION 2\r\n"),
            Some(3) => serial_write("UNDERLIX: ACTUAL REVISION 3\r\n"),
            Some(4) => serial_write("UNDERLIX: ACTUAL REVISION 4\r\n"),
            Some(5) => serial_write("UNDERLIX: ACTUAL REVISION 5\r\n"),
            Some(6) => serial_write("UNDERLIX: ACTUAL REVISION 6\r\n"),
            Some(_) => serial_write("UNDERLIX: OTHER REVISION\r\n"),
            None => serial_write("UNDERLIX: REVISION NOT REPORTED\r\n"),
        }
    }
    unsafe { serial_write("UNDERLIX: BASE REVISION OK\r\n"); }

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
