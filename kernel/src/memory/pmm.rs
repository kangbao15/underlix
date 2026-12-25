use limine::request::{MemmapRequest, HhdmRequest};
use limine::memmap;
use spin::Mutex;

#[used]
#[link_section = ".requests"]
static MEMMAP_REQUEST: MemmapRequest = MemmapRequest::new();

#[used]
#[link_section = ".requests"]
static HHDM_REQUEST: HhdmRequest = HhdmRequest::new();

pub static HHDM_OFFSET: Mutex<u64> = Mutex::new(0);

const PAGE_SIZE: usize = 4096;

pub struct BitmapFrameAllocator {
    bitmap: &'static mut [u8],
    total_frames: usize,
}

static FRAME_ALLOCATOR: Mutex<Option<BitmapFrameAllocator>> = Mutex::new(None);

pub fn init() {
    unsafe { crate::serial_write("PMM: init start\r\n"); }
    let hhdm_response = HHDM_REQUEST.response().expect("no HHDM response");
    *HHDM_OFFSET.lock() = hhdm_response.offset;
    unsafe { crate::serial_write("PMM: hhdm ok\r\n"); }

    let memmap_response = MEMMAP_REQUEST.response().expect("no memmap response");
    let entries = memmap_response.entries();
    unsafe { crate::serial_write("PMM: memmap ok\r\n"); }

    let highest_addr = entries.iter()
        .filter(|e| e.type_ == memmap::MEMMAP_USABLE)
        .map(|e| e.base + e.length)
        .max()
        .unwrap_or(0);

    let total_frames = (highest_addr as usize) / PAGE_SIZE;
    let bitmap_size = (total_frames + 7) / 8;

    unsafe {
        crate::serial_write("PMM: highest_addr=0x");
        print_hex(highest_addr);
        crate::serial_write(" total_frames=0x");
        print_hex(total_frames as u64);
        crate::serial_write(" bitmap_size=0x");
        print_hex(bitmap_size as u64);
        crate::serial_write("\r\n");
    }

    let bitmap_entry = entries.iter()
        .find(|e| e.type_ == memmap::MEMMAP_USABLE && (e.length as usize) >= bitmap_size)
        .expect("khong du vung usable cho bitmap");

    let bitmap_phys = bitmap_entry.base;
    let hhdm_offset = *HHDM_OFFSET.lock();
    let bitmap_ptr = (bitmap_phys + hhdm_offset) as *mut u8;
    let bitmap = unsafe { core::slice::from_raw_parts_mut(bitmap_ptr, bitmap_size) };

    bitmap.fill(0xFF);
    for entry in entries.iter().filter(|e| e.type_ == memmap::MEMMAP_USABLE) {
        let start_frame = (entry.base as usize) / PAGE_SIZE;
        let frame_count = (entry.length as usize) / PAGE_SIZE;
        for i in 0..frame_count {
            clear_bit(bitmap, start_frame + i);
        }
    }

    let bitmap_start_frame = (bitmap_phys as usize) / PAGE_SIZE;
    let bitmap_frame_count = (bitmap_size + PAGE_SIZE - 1) / PAGE_SIZE;
    for i in 0..bitmap_frame_count {
        set_bit(bitmap, bitmap_start_frame + i);
    }

    unsafe { crate::serial_write("PMM: bitmap built, about to store\r\n"); }
    *FRAME_ALLOCATOR.lock() = Some(BitmapFrameAllocator { bitmap, total_frames });
    unsafe { crate::serial_write("PMM: init done\r\n"); }
}

unsafe fn print_hex(val: u64) {
    const HEX_CHARS: [u8; 16] = [48, 49, 50, 51, 52, 53, 54, 55, 56, 57, 65, 66, 67, 68, 69, 70];
    let mut buf = [0u8; 16];
    let mut v = val;
    for i in (0..16).rev() {
        let nibble = (v & 0xF) as usize;
        buf[i] = HEX_CHARS[nibble];
        v >>= 4;
    }
    let s = core::str::from_utf8_unchecked(&buf);
    crate::serial_write(s);
}

fn set_bit(bitmap: &mut [u8], idx: usize) {
    bitmap[idx / 8] |= 1 << (idx % 8);
}
fn clear_bit(bitmap: &mut [u8], idx: usize) {
    bitmap[idx / 8] &= !(1 << (idx % 8));
}
fn test_bit(bitmap: &[u8], idx: usize) -> bool {
    bitmap[idx / 8] & (1 << (idx % 8)) != 0
}

pub fn alloc_frame() -> Option<u64> {
    let mut guard = FRAME_ALLOCATOR.lock();
    let alloc = guard.as_mut()?;
    for i in 0..alloc.total_frames {
        if !test_bit(alloc.bitmap, i) {
            set_bit(alloc.bitmap, i);
            return Some((i * PAGE_SIZE) as u64);
        }
    }
    None
}

pub fn alloc_contiguous_frames(count: usize) -> Option<u64> {
    let mut guard = FRAME_ALLOCATOR.lock();
    let alloc = guard.as_mut()?;
    let mut run_start = 0usize;
    let mut run_len = 0usize;
    for i in 0..alloc.total_frames {
        if !test_bit(alloc.bitmap, i) {
            if run_len == 0 {
                run_start = i;
            }
            run_len += 1;
            if run_len == count {
                for j in run_start..(run_start + count) {
                    set_bit(alloc.bitmap, j);
                }
                return Some((run_start * PAGE_SIZE) as u64);
            }
        } else {
            run_len = 0;
        }
    }
    None
}

pub fn free_frame(addr: u64) {
    let mut guard = FRAME_ALLOCATOR.lock();
    if let Some(alloc) = guard.as_mut() {
        clear_bit(alloc.bitmap, (addr as usize) / PAGE_SIZE);
    }
}
