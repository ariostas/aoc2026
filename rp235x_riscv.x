/* Linker script for RP2350 (Raspberry Pi Pico 2) Hazard3 RISC-V cores.
 *
 * Adapted from riscv-rt's link.x with RP2350-specific boot metadata sections:
 *   - .init (_start) is placed at ORIGIN(FLASH) = 0x10000000 so the RP2350
 *     Boot ROM's default RISC-V entry point jumps directly to _start.
 *   - .start_block (IMAGE_DEF) is placed immediately after .init.rust so it
 *     is guaranteed to lie within the first 4 KiB of FLASH.
 */

ENTRY(_start)

MEMORY
{
    /* Raspberry Pi Pico 2 has 4 MiB of QSPI flash */
    FLASH : ORIGIN = 0x10000000, LENGTH = 4096K

    /* 512 KiB of striped SRAM (SRAM0..SRAM7) */
    RAM   : ORIGIN = 0x20000000, LENGTH = 512K

    /* 8 KiB of direct-mapped SRAM (SRAM8..SRAM9) */
    SRAM8 : ORIGIN = 0x20080000, LENGTH = 4K
    SRAM9 : ORIGIN = 0x20081000, LENGTH = 4K
}

REGION_ALIAS("REGION_TEXT", FLASH);
REGION_ALIAS("REGION_RODATA", FLASH);
REGION_ALIAS("REGION_DATA", RAM);
REGION_ALIAS("REGION_BSS", RAM);
REGION_ALIAS("REGION_HEAP", RAM);
REGION_ALIAS("REGION_STACK", RAM);

PROVIDE(_stext = ORIGIN(REGION_TEXT));
PROVIDE(_stack_start = ORIGIN(REGION_STACK) + LENGTH(REGION_STACK));
PROVIDE(_max_hart_id = 0);
PROVIDE(_hart_stack_size = 16K);
PROVIDE(_heap_size = 0);

PROVIDE(InstructionMisaligned = ExceptionHandler);
PROVIDE(InstructionFault = ExceptionHandler);
PROVIDE(IllegalInstruction = ExceptionHandler);
PROVIDE(Breakpoint = ExceptionHandler);
PROVIDE(LoadMisaligned = ExceptionHandler);
PROVIDE(LoadFault = ExceptionHandler);
PROVIDE(StoreMisaligned = ExceptionHandler);
PROVIDE(StoreFault = ExceptionHandler);
PROVIDE(UserEnvCall = ExceptionHandler);
PROVIDE(SupervisorEnvCall = ExceptionHandler);
PROVIDE(MachineEnvCall = ExceptionHandler);
PROVIDE(InstructionPageFault = ExceptionHandler);
PROVIDE(LoadPageFault = ExceptionHandler);
PROVIDE(StorePageFault = ExceptionHandler);

PROVIDE(SupervisorSoft = DefaultHandler);
PROVIDE(MachineSoft = DefaultHandler);
PROVIDE(SupervisorTimer = DefaultHandler);
PROVIDE(MachineTimer = DefaultHandler);
PROVIDE(SupervisorExternal = DefaultHandler);
PROVIDE(MachineExternal = DefaultHandler);

PROVIDE(DefaultHandler = DefaultInterruptHandler);
PROVIDE(ExceptionHandler = DefaultExceptionHandler);

INCLUDE device.x;

PROVIDE(__pre_init = default_pre_init);
PROVIDE(_setup_interrupts = default_setup_interrupts);
PROVIDE(_mp_hook = default_mp_hook);
PROVIDE(_start_trap = default_start_trap);

SECTIONS
{
    .text _stext :
    {
        /* _start must be at 0x10000000 (RP2350 Boot ROM default RISC-V entry) */
        KEEP(*(.init));
        KEEP(*(.init.rust));
        . = ALIGN(4);

        /* RP2350 Boot ROM IMAGE_DEF block (must be in the first 4 KiB of FLASH) */
        __start_block_addr = .;
        KEEP(*(.start_block));
        KEEP(*(.boot_info));
        __start_block_end = .;
        . = ALIGN(4);

        *(.trap);
        *(.trap.rust);
        *(.text.abort);
        *(.text .text.*);
    } > REGION_TEXT

    .rodata : ALIGN(4)
    {
        *(.srodata .srodata.*);
        *(.rodata .rodata.*);
        . = ALIGN(4);
    } > REGION_RODATA

    .bi_entries : ALIGN(4)
    {
        __bi_entries_start = .;
        KEEP(*(.bi_entries));
        . = ALIGN(4);
        __bi_entries_end = .;
    } > REGION_RODATA

    .data : ALIGN(4)
    {
        _sidata = LOADADDR(.data);
        __sidata = _sidata;
        _sdata = .;
        __sdata = _sdata;
        PROVIDE(__global_pointer$ = . + 0x800);
        *(.sdata .sdata.* .sdata2 .sdata2.*);
        *(.data .data.*);
        . = ALIGN(4);
        _edata = .;
        __edata = _edata;
    } > REGION_DATA AT > REGION_RODATA

    .end_block : ALIGN(4)
    {
        __end_block_addr = .;
        KEEP(*(.end_block));
    } > REGION_RODATA

    .bss (NOLOAD) : ALIGN(4)
    {
        _sbss = .;
        *(.sbss .sbss.* .bss .bss.*);
        . = ALIGN(4);
        _ebss = .;
    } > REGION_BSS

    .heap (NOLOAD) :
    {
        _sheap = .;
        . += _heap_size;
        . = ALIGN(4);
        _eheap = .;
    } > REGION_HEAP

    .stack (NOLOAD) :
    {
        _estack = .;
        . = ABSOLUTE(_stack_start);
        _sstack = .;
    } > REGION_STACK

    .got (INFO) :
    {
        KEEP(*(.got .got.*));
    }

    .eh_frame (INFO) : { KEEP(*(.eh_frame)) }
    .eh_frame_hdr (INFO) : { *(.eh_frame_hdr) }
}

ASSERT(__start_block_end <= ORIGIN(FLASH) + 4K,
    "ERROR: IMAGE_DEF (.start_block) must be within the first 4 KiB of FLASH!");

ASSERT(SIZEOF(.stack) >= (_max_hart_id + 1) * _hart_stack_size,
    "ERROR: .stack section is too small for _hart_stack_size (reduce SCRATCH_SIZE or static data)!");
