# Underlix development checkpoints

## Completed
- [x] Clone repository
- [x] Inspect Rust toolchain
- [x] Install x86_64-unknown-none target
- [x] Create independent Rust kernel crate
- [x] Configure no_std build
- [x] Add initial Assembly entry point
- [x] Build ELF64 x86-64 successfully
- [x] Inspect ELF headers, sections, segments and symbols

## Next
- [x] Correct boot entry and stack initialization
- [x] Integrate Limine boot protocol
- [x] Configure UEFI boot
- [x] Install QEMU on D:
- [x] Boot test

## Phase 2: Kernel core
- [x] Own GDT + TSS (double-fault IST stack)
- [x] Own IDT with exception handlers
- [x] Verify breakpoint exception caught correctly
- [x] PIC remap + timer interrupt
- [ ] Physical memory manager
