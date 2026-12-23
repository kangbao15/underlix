use core::arch::asm;
use core::ptr::addr_of_mut;
use x86_64::VirtAddr;
use x86_64::instructions::segmentation::{Segment, CS};
use x86_64::instructions::tables::load_tss;
use x86_64::structures::gdt::{Descriptor, GlobalDescriptorTable, SegmentSelector};
use x86_64::structures::tss::TaskStateSegment;

pub const DOUBLE_FAULT_IST_INDEX: u16 = 0;

const STACK_SIZE: usize = 4096 * 5;
static mut DOUBLE_FAULT_STACK: [u8; STACK_SIZE] = [0; STACK_SIZE];

static mut TSS: TaskStateSegment = TaskStateSegment::new();
static mut GDT: GlobalDescriptorTable = GlobalDescriptorTable::new();
static mut SELECTORS: Option<Selectors> = None;

struct Selectors {
    code_selector: SegmentSelector,
    tss_selector: SegmentSelector,
}

pub fn init() {
    unsafe {
        let stack_start = VirtAddr::from_ptr(addr_of_mut!(DOUBLE_FAULT_STACK) as *const u8);
        let stack_end = stack_start + STACK_SIZE as u64;
        (*addr_of_mut!(TSS)).interrupt_stack_table[DOUBLE_FAULT_IST_INDEX as usize] = stack_end;

        let code_selector = (*addr_of_mut!(GDT)).append(Descriptor::kernel_code_segment());
        let tss_selector = (*addr_of_mut!(GDT)).append(Descriptor::tss_segment(&*addr_of_mut!(TSS)));

        SELECTORS = Some(Selectors { code_selector, tss_selector });

        (*addr_of_mut!(GDT)).load();

        let selectors = (*addr_of_mut!(SELECTORS)).as_ref().unwrap();
        CS::set_reg(selectors.code_selector);
        load_tss(selectors.tss_selector);

        // Limine's own GDT left stale selectors in SS/DS/ES/FS/GS; our new
        // GDT doesn't have matching entries, so reload them to the null
        // selector before anything (like iretq) tries to use them.
        asm!(
            "mov ax, 0",
            "mov ss, ax",
            "mov ds, ax",
            "mov es, ax",
            "mov fs, ax",
            "mov gs, ax",
            out("ax") _,
        );
    }
}
