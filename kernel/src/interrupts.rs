use core::ptr::addr_of_mut;
use core::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use x86_64::structures::idt::{InterruptDescriptorTable, InterruptStackFrame, PageFaultErrorCode};

use crate::gdt;
use crate::pic::{InterruptIndex, PICS};
use crate::serial_write;

static mut IDT: InterruptDescriptorTable = InterruptDescriptorTable::new();

static TICKS: AtomicU64 = AtomicU64::new(0);
static TIMER_CONFIRMED: AtomicBool = AtomicBool::new(false);

pub fn init() {
    unsafe {
        let idt = &mut *addr_of_mut!(IDT);
        idt.breakpoint.set_handler_fn(breakpoint_handler);
        idt.double_fault
            .set_handler_fn(double_fault_handler)
            .set_stack_index(gdt::DOUBLE_FAULT_IST_INDEX);
        idt.page_fault.set_handler_fn(page_fault_handler);
        idt.general_protection_fault.set_handler_fn(gpf_handler);
        idt[InterruptIndex::Timer.as_u8()].set_handler_fn(timer_interrupt_handler);
        idt.load();
    }
}

extern "x86-interrupt" fn breakpoint_handler(_stack_frame: InterruptStackFrame) {
    unsafe {
        serial_write("UNDERLIX: EXCEPTION BREAKPOINT (handled)\r\n");
    }
}

extern "x86-interrupt" fn double_fault_handler(
    _stack_frame: InterruptStackFrame,
    _error_code: u64,
) -> ! {
    unsafe {
        serial_write("UNDERLIX: EXCEPTION DOUBLE FAULT\r\n");
    }
    loop {
        unsafe {
            core::arch::asm!("cli", "hlt", options(nomem, nostack));
        }
    }
}

extern "x86-interrupt" fn page_fault_handler(
    _stack_frame: InterruptStackFrame,
    _error_code: PageFaultErrorCode,
) {
    unsafe {
        serial_write("UNDERLIX: EXCEPTION PAGE FAULT\r\n");
    }
    loop {
        unsafe {
            core::arch::asm!("cli", "hlt", options(nomem, nostack));
        }
    }
}

extern "x86-interrupt" fn gpf_handler(_stack_frame: InterruptStackFrame, _error_code: u64) {
    unsafe {
        serial_write("UNDERLIX: EXCEPTION GENERAL PROTECTION FAULT\r\n");
    }
    loop {
        unsafe {
            core::arch::asm!("cli", "hlt", options(nomem, nostack));
        }
    }
}

extern "x86-interrupt" fn timer_interrupt_handler(_stack_frame: InterruptStackFrame) {
    let count = TICKS.fetch_add(1, Ordering::Relaxed) + 1;
    if count == 50 && !TIMER_CONFIRMED.swap(true, Ordering::Relaxed) {
        unsafe {
            serial_write("UNDERLIX: TIMER INTERRUPT CONFIRMED (50 ticks @ ~18.2Hz PIT)\r\n");
        }
    }
    unsafe {
        PICS.lock().notify_end_of_interrupt(InterruptIndex::Timer.as_u8());
    }
}
