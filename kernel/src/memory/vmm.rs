use x86_64::{
    PhysAddr, VirtAddr,
    registers::control::Cr3,
    structures::paging::{
        FrameAllocator, Mapper, OffsetPageTable, Page, PageTable, PageTableFlags, PhysFrame,
        Size4KiB,
    },
};
use crate::memory::pmm;

pub struct GlobalFrameAllocator;

unsafe impl FrameAllocator<Size4KiB> for GlobalFrameAllocator {
    fn allocate_frame(&mut self) -> Option<PhysFrame<Size4KiB>> {
        let addr = pmm::alloc_frame()?;
        Some(PhysFrame::containing_address(PhysAddr::new(addr)))
    }
}

pub unsafe fn init_mapper() -> OffsetPageTable<'static> {
    let hhdm_offset = *pmm::HHDM_OFFSET.lock();
    let (level_4_frame, _flags) = Cr3::read();
    let phys = level_4_frame.start_address().as_u64();
    let virt = phys + hhdm_offset;
    let page_table_ptr: *mut PageTable = virt as *mut PageTable;
    let level_4_table: &'static mut PageTable = unsafe { &mut *page_table_ptr };
    unsafe { OffsetPageTable::new(level_4_table, VirtAddr::new(hhdm_offset)) }
}

pub fn run_test(mapper: &mut OffsetPageTable<'static>) -> bool {
    let mut frame_allocator = GlobalFrameAllocator;

    let test_virt_addr = VirtAddr::new(0x4444_4444_0000);
    let page: Page<Size4KiB> = Page::containing_address(test_virt_addr);

    let frame = match frame_allocator.allocate_frame() {
        Some(f) => f,
        None => return false,
    };

    let flags = PageTableFlags::PRESENT | PageTableFlags::WRITABLE;

    let map_result = unsafe { mapper.map_to(page, frame, flags, &mut frame_allocator) };
    match map_result {
        Ok(flush) => flush.flush(),
        Err(_) => return false,
    }

    let ptr = test_virt_addr.as_u64() as *mut u64;
    unsafe {
        *ptr = 0xDEAD_BEEF_u64;
        *ptr == 0xDEAD_BEEF_u64
    }
}
