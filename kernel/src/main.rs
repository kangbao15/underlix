#![no_std]
#![no_main]
#![feature(abi_x86_interrupt)]

extern crate alloc;

use core::arch::{asm, global_asm};
use core::panic::PanicInfo;

use limine::{BaseRevision, RequestsEndMarker, RequestsStartMarker};

mod gdt;
mod interrupts;
mod pic;
mod memory;
mod drivers;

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

pub(crate) unsafe fn serial_init() {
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

pub(crate) unsafe fn serial_write(text: &str) {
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
    unsafe {
        serial_init();
        serial_write("UNDERLIX: KERNEL MAIN ENTERED\r\n");
    }

    unsafe {
        match BASE_REVISION.actual_revision() {
            Some(rev) if rev <= 6 => serial_write("UNDERLIX: BASE REVISION OK\r\n"),
            _ => serial_write("UNDERLIX: BASE REVISION UNSUPPORTED\r\n"),
        }
    }

    gdt::init();
    unsafe {
        serial_write("UNDERLIX: GDT + TSS LOADED\r\n");
    }

    interrupts::init();
    unsafe {
        serial_write("UNDERLIX: IDT LOADED\r\n");
    }

    x86_64::instructions::interrupts::int3();
    unsafe {
        serial_write("UNDERLIX: RESUMED AFTER BREAKPOINT - CONTROL FLOW INTACT\r\n");
    }

    pic::init();
    unsafe {
        serial_write("UNDERLIX: PIC REMAPPED (IRQ -> vectors 32-47)\r\n");
    }

    memory::pmm::init();
    unsafe {
        serial_write("UNDERLIX: PMM INITIALIZED\r\n");
    }

    memory::heap::init();
    unsafe {
        serial_write("UNDERLIX: HEAP INITIALIZED\r\n");
    }

    {
        let mut v = alloc::vec::Vec::new();
        v.push(1u32);
        v.push(2u32);
        v.push(3u32);
        let sum: u32 = v.iter().sum();
        if sum == 6 {
            unsafe { serial_write("UNDERLIX: HEAP TEST OK (vec sum = 6)\r\n"); }
        } else {
            unsafe { serial_write("UNDERLIX: HEAP TEST FAILED\r\n"); }
        }
    }
    let mut vmm_mapper = unsafe { memory::vmm::init_mapper() };
    if memory::vmm::run_test(&mut vmm_mapper) {
        unsafe { serial_write("UNDERLIX: VMM TEST OK (mapped page, wrote/read 0xDEADBEEF)\r\n"); }
    } else {
        unsafe { serial_write("UNDERLIX: VMM TEST FAILED\r\n"); }
    }

    if drivers::ahci::init(&mut vmm_mapper) {
        let mut sector = [0u8; 512];
        if drivers::ahci::read_sector(0, &mut sector) && sector[510] == 0x55 && sector[511] == 0xAA {
            unsafe { serial_write("UNDERLIX: AHCI TEST OK (read sector 0, boot signature 0x55AA found)\r\n"); }
        } else {
            unsafe { serial_write("UNDERLIX: AHCI TEST FAILED (bad sector or signature)\r\n"); }
        }
    } else {
        unsafe { serial_write("UNDERLIX: AHCI INIT FAILED\r\n"); }
    }


    x86_64::instructions::interrupts::enable();
    unsafe {
        serial_write("UNDERLIX: INTERRUPTS ENABLED\r\n");
    }

    loop {
        unsafe {
            asm!("hlt", options(nomem, nostack));
        }
    }
}

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    unsafe {
        serial_write("UNDERLIX: PANIC\r\n");
    }
    loop {
        unsafe {
            asm!("cli", "hlt", options(nomem, nostack));
        }
    }
}
