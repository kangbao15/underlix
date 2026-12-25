use linked_list_allocator::LockedHeap;
use crate::memory::pmm;

#[global_allocator]
static ALLOCATOR: LockedHeap = LockedHeap::empty();

const HEAP_SIZE: usize = 1024 * 1024;
const HEAP_PAGES: usize = HEAP_SIZE / 4096;

pub fn init() {
    let phys_start = pmm::alloc_contiguous_frames(HEAP_PAGES)
        .expect("khong du vung vat ly lien nhau cho heap");
    let hhdm_offset = *pmm::HHDM_OFFSET.lock();
    let heap_start = (phys_start + hhdm_offset) as usize;

    unsafe {
        ALLOCATOR.lock().init(heap_start as *mut u8, HEAP_SIZE);
    }
}
