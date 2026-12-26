use core::ptr::{read_volatile, write_volatile};
use spin::Mutex;
use crate::memory::pmm;
use crate::memory::vmm;
use x86_64::{
    PhysAddr, VirtAddr,
    structures::paging::{Mapper, OffsetPageTable, Page, PageTableFlags, PhysFrame, Size4KiB},
};

fn map_abar(mapper: &mut OffsetPageTable<'static>, abar_phys: u64) -> usize {
    const MMIO_VIRT_BASE: u64 = 0x6666_6666_0000;
    const PAGE_COUNT: u64 = 8;

    let mut frame_allocator = vmm::GlobalFrameAllocator;
    let flags = PageTableFlags::PRESENT | PageTableFlags::WRITABLE | PageTableFlags::NO_CACHE;
    let phys_base = abar_phys & !0xFFFu64;

    for i in 0..PAGE_COUNT {
        let frame = PhysFrame::<Size4KiB>::containing_address(PhysAddr::new(phys_base + i * 4096));
        let page = Page::<Size4KiB>::containing_address(VirtAddr::new(MMIO_VIRT_BASE + i * 4096));
        unsafe {
            if let Ok(flush) = mapper.map_to(page, frame, flags, &mut frame_allocator) {
                flush.flush();
            }
        }
    }

    (MMIO_VIRT_BASE + (abar_phys - phys_base)) as usize
}

const SATA_SIG_ATA: u32 = 0x00000101;
const HBA_PORT_DET_PRESENT: u32 = 3;
const HBA_PORT_IPM_ACTIVE: u32 = 1;

unsafe fn outl(port: u16, value: u32) {
    core::arch::asm!("out dx, eax", in("dx") port, in("eax") value);
}

unsafe fn inl(port: u16) -> u32 {
    let value: u32;
    core::arch::asm!("in eax, dx", in("dx") port, out("eax") value);
    value
}

unsafe fn pci_config_addr(bus: u8, slot: u8, func: u8, offset: u8) -> u32 {
    (1u32 << 31)
        | ((bus as u32) << 16)
        | ((slot as u32) << 11)
        | ((func as u32) << 8)
        | ((offset as u32) & 0xFC)
}

unsafe fn pci_read32(bus: u8, slot: u8, func: u8, offset: u8) -> u32 {
    outl(0xCF8, pci_config_addr(bus, slot, func, offset));
    inl(0xCFC)
}

unsafe fn pci_write32(bus: u8, slot: u8, func: u8, offset: u8, value: u32) {
    outl(0xCF8, pci_config_addr(bus, slot, func, offset));
    outl(0xCFC, value);
}

fn find_ahci_bdf() -> Option<(u8, u8, u8)> {
    // thu truoc vi tri chuan cua ICH9 AHCI tren QEMU q35 (bus 0, dev 31, func 2)
    // (xac nhan tu serial.log cu: PciRoot(0x0)/Pci(0x1F,0x2)/Sata)
    unsafe {
        let vendor = pci_read32(0, 31, 2, 0x00) & 0xFFFF;
        let class_reg = pci_read32(0, 31, 2, 0x08);
        let class = ((class_reg >> 24) & 0xFF) as u8;
        let subclass = ((class_reg >> 16) & 0xFF) as u8;
        let progif = ((class_reg >> 8) & 0xFF) as u8;
        if vendor != 0xFFFF && class == 0x01 && subclass == 0x06 && progif == 0x01 {
            return Some((0, 31, 2));
        }
    }

    for bus in 0u16..=255 {
        for slot in 0u8..32 {
            for func in 0u8..8 {
                unsafe {
                    let vendor = pci_read32(bus as u8, slot, func, 0x00) & 0xFFFF;
                    if vendor == 0xFFFF {
                        continue;
                    }
                    let class_reg = pci_read32(bus as u8, slot, func, 0x08);
                    let class = ((class_reg >> 24) & 0xFF) as u8;
                    let subclass = ((class_reg >> 16) & 0xFF) as u8;
                    let progif = ((class_reg >> 8) & 0xFF) as u8;
                    if class == 0x01 && subclass == 0x06 && progif == 0x01 {
                        return Some((bus as u8, slot, func));
                    }
                }
            }
        }
    }
    None
}

struct Mmio(usize);

impl Mmio {
    unsafe fn read32(&self, offset: usize) -> u32 {
        unsafe { read_volatile((self.0 + offset) as *const u32) }
    }
    unsafe fn write32(&self, offset: usize, value: u32) {
        unsafe { write_volatile((self.0 + offset) as *mut u32, value) };
    }
}

const HBA_GHC: usize = 0x04;
const HBA_PI: usize = 0x0C;

const PORT_CLB: usize = 0x00;
const PORT_CLBU: usize = 0x04;
const PORT_FB: usize = 0x08;
const PORT_FBU: usize = 0x0C;
const PORT_CMD: usize = 0x18;
const PORT_TFD: usize = 0x20;
const PORT_SIG: usize = 0x24;
const PORT_SSTS: usize = 0x28;
const PORT_SERR: usize = 0x30;
const PORT_CI: usize = 0x38;

const CMD_ST: u32 = 1 << 0;
const CMD_FRE: u32 = 1 << 4;
const CMD_FR: u32 = 1 << 14;
const CMD_CR: u32 = 1 << 15;

const TFD_BSY: u32 = 1 << 7;
const TFD_DRQ: u32 = 1 << 3;

#[repr(C)]
struct CmdHeader {
    flags: u16,
    prdtl: u16,
    prdbc: u32,
    ctba: u32,
    ctbau: u32,
    rsv1: [u32; 4],
}

#[repr(C)]
struct PrdtEntry {
    dba: u32,
    dbau: u32,
    rsv0: u32,
    dbc: u32,
}

#[repr(C)]
struct CmdTable {
    cfis: [u8; 64],
    acmd: [u8; 16],
    rsv: [u8; 48],
    prdt: [PrdtEntry; 1],
}

struct AhciState {
    abar_virt: usize,
    port_num: usize,
    cmd_table_phys: u64,
    data_buf_phys: u64,
}

static AHCI_STATE: Mutex<Option<AhciState>> = Mutex::new(None);

pub fn init(mapper: &mut OffsetPageTable<'static>) -> bool {
    unsafe { crate::serial_write("AHCI: looking for controller\r\n"); }

    let (bus, slot, func) = match find_ahci_bdf() {
        Some(bdf) => bdf,
        None => {
            unsafe { crate::serial_write("AHCI: controller not found\r\n"); }
            return false;
        }
    };
    unsafe { crate::serial_write("AHCI: controller found\r\n"); }

    unsafe {
        let cmd_reg = pci_read32(bus, slot, func, 0x04);
        pci_write32(bus, slot, func, 0x04, cmd_reg | 0x06);
    }

    let bar5 = unsafe { pci_read32(bus, slot, func, 0x24) };
    let abar_phys = (bar5 & 0xFFFF_FFF0) as u64;
    let hhdm_offset = *pmm::HHDM_OFFSET.lock();
    let abar_virt = map_abar(mapper, abar_phys);
    let hba = Mmio(abar_virt);

    unsafe {
        let ghc = hba.read32(HBA_GHC);
        hba.write32(HBA_GHC, ghc | (1 << 31));
    }
    unsafe { crate::serial_write("AHCI: AE enabled, scanning ports\r\n"); }

    let pi = unsafe { hba.read32(HBA_PI) };
    let mut found_port: Option<usize> = None;
    for i in 0..32usize {
        if (pi & (1 << i)) == 0 {
            continue;
        }
        let port_base = 0x100 + i * 0x80;
        let port = Mmio(abar_virt + port_base);
        let ssts = unsafe { port.read32(PORT_SSTS) };
        let det = ssts & 0xF;
        let ipm = (ssts >> 8) & 0xF;
        if det != HBA_PORT_DET_PRESENT || ipm != HBA_PORT_IPM_ACTIVE {
            continue;
        }
        let sig = unsafe { port.read32(PORT_SIG) };
        if sig == SATA_SIG_ATA {
            found_port = Some(i);
            break;
        }
    }

    let port_num = match found_port {
        Some(p) => p,
        None => {
            unsafe { crate::serial_write("AHCI: no SATA drive found\r\n"); }
            return false;
        }
    };
    unsafe { crate::serial_write("AHCI: SATA port found\r\n"); }

    let port_base = 0x100 + port_num * 0x80;
    let port = Mmio(abar_virt + port_base);

    unsafe {
        let mut cmd = port.read32(PORT_CMD);
        cmd &= !CMD_ST;
        cmd &= !CMD_FRE;
        port.write32(PORT_CMD, cmd);

        let mut spin = 0u32;
        loop {
            let cmd_now = port.read32(PORT_CMD);
            if (cmd_now & CMD_CR) == 0 && (cmd_now & CMD_FR) == 0 {
                break;
            }
            spin += 1;
            if spin > 5_000_000 {
                crate::serial_write("AHCI: timeout stopping command engine\r\n");
                return false;
            }
        }
    }
    unsafe { crate::serial_write("AHCI: command engine stopped\r\n"); }

    let cmd_list_phys = match pmm::alloc_frame() {
        Some(f) => f,
        None => { unsafe { crate::serial_write("AHCI: out of frames (cmd list)\r\n"); } return false; }
    };
    let fis_phys = match pmm::alloc_frame() {
        Some(f) => f,
        None => { unsafe { crate::serial_write("AHCI: out of frames (fis)\r\n"); } return false; }
    };
    let cmd_table_phys = match pmm::alloc_frame() {
        Some(f) => f,
        None => { unsafe { crate::serial_write("AHCI: out of frames (cmd table)\r\n"); } return false; }
    };
    let data_buf_phys = match pmm::alloc_frame() {
        Some(f) => f,
        None => { unsafe { crate::serial_write("AHCI: out of frames (data buf)\r\n"); } return false; }
    };

    unsafe {
        port.write32(PORT_CLB, (cmd_list_phys & 0xFFFF_FFFF) as u32);
        port.write32(PORT_CLBU, (cmd_list_phys >> 32) as u32);
        port.write32(PORT_FB, (fis_phys & 0xFFFF_FFFF) as u32);
        port.write32(PORT_FBU, (fis_phys >> 32) as u32);
        port.write32(PORT_SERR, 0xFFFF_FFFF);
    }

    unsafe {
        let mut cmd = port.read32(PORT_CMD);
        cmd |= CMD_FRE;
        port.write32(PORT_CMD, cmd);
        cmd |= CMD_ST;
        port.write32(PORT_CMD, cmd);
    }
    unsafe { crate::serial_write("AHCI: command engine restarted\r\n"); }

    let cmd_hdr_virt = (cmd_list_phys + hhdm_offset) as *mut CmdHeader;
    unsafe {
        (*cmd_hdr_virt).flags = 5;
        (*cmd_hdr_virt).prdtl = 1;
        (*cmd_hdr_virt).prdbc = 0;
        (*cmd_hdr_virt).ctba = (cmd_table_phys & 0xFFFF_FFFF) as u32;
        (*cmd_hdr_virt).ctbau = (cmd_table_phys >> 32) as u32;
    }

    *AHCI_STATE.lock() = Some(AhciState {
        abar_virt,
        port_num,
        cmd_table_phys,
        data_buf_phys,
    });

    unsafe { crate::serial_write("AHCI: init done\r\n"); }
    true
}

pub fn read_sector(lba: u64, out: &mut [u8; 512]) -> bool {
    let hhdm_offset = *pmm::HHDM_OFFSET.lock();
    let (abar_virt, port_num, cmd_table_phys, data_buf_phys) = {
        let guard = AHCI_STATE.lock();
        match guard.as_ref() {
            Some(s) => (s.abar_virt, s.port_num, s.cmd_table_phys, s.data_buf_phys),
            None => return false,
        }
    };

    let port_base = 0x100 + port_num * 0x80;
    let port = Mmio(abar_virt + port_base);

    unsafe {
        let mut spin = 0u32;
        loop {
            let tfd = port.read32(PORT_TFD);
            if (tfd & (TFD_BSY | TFD_DRQ)) == 0 {
                break;
            }
            spin += 1;
            if spin > 5_000_000 {
                crate::serial_write("AHCI: timeout waiting for port idle\r\n");
                return false;
            }
        }
    }

    let cmd_table_virt = (cmd_table_phys + hhdm_offset) as *mut CmdTable;
    unsafe {
        core::ptr::write_bytes(cmd_table_virt as *mut u8, 0, core::mem::size_of::<CmdTable>());

        (*cmd_table_virt).prdt[0].dba = (data_buf_phys & 0xFFFF_FFFF) as u32;
        (*cmd_table_virt).prdt[0].dbau = (data_buf_phys >> 32) as u32;
        (*cmd_table_virt).prdt[0].dbc = 511;

        let cfis = (*cmd_table_virt).cfis.as_mut_ptr();
        *cfis.add(0) = 0x27;
        *cfis.add(1) = 0x80;
        *cfis.add(2) = 0x25;
        *cfis.add(3) = 0;
        *cfis.add(4) = (lba & 0xFF) as u8;
        *cfis.add(5) = ((lba >> 8) & 0xFF) as u8;
        *cfis.add(6) = ((lba >> 16) & 0xFF) as u8;
        *cfis.add(7) = 0x40;
        *cfis.add(8) = ((lba >> 24) & 0xFF) as u8;
        *cfis.add(9) = ((lba >> 32) & 0xFF) as u8;
        *cfis.add(10) = ((lba >> 40) & 0xFF) as u8;
        *cfis.add(11) = 0;
        *cfis.add(12) = 1;
        *cfis.add(13) = 0;
    }

    unsafe {
        port.write32(PORT_CI, 1);

        let mut spin = 0u32;
        loop {
            let ci = port.read32(PORT_CI);
            if (ci & 1) == 0 {
                break;
            }
            let tfd = port.read32(PORT_TFD);
            if (tfd & 0x01) != 0 {
                crate::serial_write("AHCI: task file error\r\n");
                return false;
            }
            spin += 1;
            if spin > 10_000_000 {
                crate::serial_write("AHCI: timeout waiting for read completion\r\n");
                return false;
            }
        }
    }

    let data_virt = (data_buf_phys + hhdm_offset) as *const u8;
    unsafe {
        core::ptr::copy_nonoverlapping(data_virt, out.as_mut_ptr(), 512);
    }

    true
}
