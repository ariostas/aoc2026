#![no_std]

#[cfg(all(feature = "pico2", feature = "qemu"))]
compile_error!(
    "Features `pico2` and `qemu` are mutually exclusive; use `--no-default-features --features qemu`"
);

#[cfg(not(any(feature = "pico2", feature = "qemu")))]
compile_error!("Enable either the `pico2` (default) or `qemu` feature");

use core::cell::UnsafeCell;
use core::fmt::{self, Write as _};

#[cfg(feature = "pico2")]
pub use rp235x_hal as hal;

#[cfg(feature = "qemu")]
pub use riscv_rt;

/// Scratch SRAM buffer size provided to assembly solutions (384 KiB out of 512 KiB SRAM).
/// Leaves 128 KiB for stack, USB buffers, and harness state.
pub const SCRATCH_SIZE: usize = 384 * 1024;

/// C-ABI signature for each assembly solver function.
///
/// RV32IMAC calling convention (ilp32):
/// - `a0` (`x10`): `input_ptr` (`*const u8`) — pointer to puzzle input (read-only)
/// - `a1` (`x11`): `input_len` (`usize`) — length of puzzle input in bytes
/// - `a2` (`x12`): `scratch_ptr` (`*mut u8`) — pointer to zeroed 16-byte-aligned scratch SRAM
/// - `a3` (`x13`): `scratch_len` (`usize`) — size of scratch buffer in bytes (`SCRATCH_SIZE`)
/// - Returns `i64` in `(a0 = low 32 bits, a1 = high 32 bits)`.
pub type SolverFn = unsafe extern "C" fn(
    input_ptr: *const u8,
    input_len: usize,
    scratch_ptr: *mut u8,
    scratch_len: usize,
) -> i64;

#[repr(C, align(16))]
struct ScratchBuffer(UnsafeCell<[u8; SCRATCH_SIZE]>);

// SAFETY: Only accessed from core 0, sequentially between runs.
unsafe impl Sync for ScratchBuffer {}

static SCRATCH: ScratchBuffer = ScratchBuffer(UnsafeCell::new([0u8; SCRATCH_SIZE]));

/// Declare a day binary backed by a standalone RISC-V `.S` assembly file and puzzle input.
///
/// Works identically for both the Raspberry Pi Pico 2 (`--features pico2`, default)
/// and QEMU (`--no-default-features --features qemu`).
#[macro_export]
macro_rules! day_entry {
    ($day_name:expr, $asm_path:expr, $example_input_path:expr, $real_input_path:expr) => {
        ::core::arch::global_asm!(include_str!($asm_path));

        unsafe extern "C" {
            fn solve_part1(
                input_ptr: *const u8,
                input_len: usize,
                scratch_ptr: *mut u8,
                scratch_len: usize,
            ) -> i64;
            fn solve_part2(
                input_ptr: *const u8,
                input_len: usize,
                scratch_ptr: *mut u8,
                scratch_len: usize,
            ) -> i64;
        }

        #[cfg(feature = "example")]
        static INPUT: &[u8] = include_bytes!($example_input_path);

        #[cfg(not(feature = "example"))]
        static INPUT: &[u8] = include_bytes!($real_input_path);

        #[cfg(feature = "pico2")]
        #[unsafe(link_section = ".start_block")]
        #[used]
        pub static IMAGE_DEF: $crate::hal::block::ImageDef =
            $crate::hal::block::ImageDef::secure_exe();

        #[cfg(feature = "pico2")]
        #[$crate::hal::entry]
        fn main() -> ! {
            $crate::run($day_name, INPUT, solve_part1, solve_part2)
        }

        #[cfg(feature = "qemu")]
        #[$crate::riscv_rt::entry]
        fn main() -> ! {
            $crate::run($day_name, INPUT, solve_part1, solve_part2)
        }
    };
}

/// Minimal fixed-capacity formatting buffer (no heap/alloc required).
#[cfg(feature = "pico2")]
struct StackBuf<const N: usize> {
    buf: [u8; N],
    len: usize,
}

#[cfg(feature = "pico2")]
impl<const N: usize> StackBuf<N> {
    const fn new() -> Self {
        Self {
            buf: [0; N],
            len: 0,
        }
    }

    fn as_str(&self) -> &str {
        core::str::from_utf8(&self.buf[..self.len]).unwrap_or("")
    }
}

#[cfg(feature = "pico2")]
impl<const N: usize> fmt::Write for StackBuf<N> {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        let bytes = s.as_bytes();
        let avail = N.saturating_sub(self.len);
        let to_copy = bytes.len().min(avail);
        self.buf[self.len..self.len + to_copy].copy_from_slice(&bytes[..to_copy]);
        self.len += to_copy;
        Ok(())
    }
}

// ============================================================================
// Pico 2 (RP2350) hardware backend
// ============================================================================

#[cfg(feature = "pico2")]
mod backend {
    use super::*;
    use embedded_hal::digital::OutputPin;
    use panic_halt as _;

    use hal::clocks::{Clock, init_clocks_and_plls};
    use hal::gpio::Pins;
    use hal::reboot::{RebootArch, RebootKind, reboot};
    use hal::sio::Sio;
    use hal::timer::Timer;
    use hal::usb::UsbBus;
    use hal::watchdog::Watchdog;

    use usb_device::class_prelude::UsbBusAllocator;
    use usb_device::prelude::*;
    use usbd_serial::SerialPort;

    /// External crystal frequency on the Raspberry Pi Pico 2 (12 MHz).
    const XTAL_FREQ_HZ: u32 = 12_000_000;

    struct RunResult {
        answer: i64,
        elapsed_us: u64,
        cycles: u64,
    }

    pub fn run(day_name: &str, input: &[u8], part1: SolverFn, part2: SolverFn) -> ! {
        let mut pac = hal::pac::Peripherals::take().unwrap();
        let mut watchdog = Watchdog::new(pac.WATCHDOG);

        let clocks = init_clocks_and_plls(
            XTAL_FREQ_HZ,
            pac.XOSC,
            pac.CLOCKS,
            pac.PLL_SYS,
            pac.PLL_USB,
            &mut pac.RESETS,
            &mut watchdog,
        )
        .ok()
        .unwrap();

        let sys_freq_hz = clocks.system_clock.freq().to_Hz();
        let timer = Timer::new_timer0(pac.TIMER0, &mut pac.RESETS, &clocks);

        // Onboard LED on Pico 2 is GPIO 25.
        let sio = Sio::new(pac.SIO);
        let pins = Pins::new(
            pac.IO_BANK0,
            pac.PADS_BANK0,
            sio.gpio_bank0,
            &mut pac.RESETS,
        );
        let mut led = pins.gpio25.into_push_pull_output();
        let _ = led.set_high();

        // Set up USB-CDC serial port.
        let usb_bus = UsbBusAllocator::new(UsbBus::new(
            pac.USB,
            pac.USB_DPRAM,
            clocks.usb_clock,
            true,
            &mut pac.RESETS,
        ));
        let mut serial = SerialPort::new(&usb_bus);
        let mut usb_dev = UsbDeviceBuilder::new(&usb_bus, UsbVidPid(0x2E8A, 0x000A))
            .strings(&[StringDescriptors::default()
                .manufacturer("AoC 2026")
                .product("Pico 2 RISC-V Harness")
                .serial_number("AOC2026")])
            .unwrap()
            .device_class(usbd_serial::USB_CLASS_CDC)
            .build();

        // Run both parts once immediately on boot so results are ready as soon as serial connects.
        let mut p1 = execute_solver(input, part1, &timer);
        let mut p2 = execute_solver(input, part2, &timer);
        let _ = led.set_low();

        let mut printed_initial = false;
        let mut read_buf = [0u8; 64];

        loop {
            if !usb_dev.poll(&mut [&mut serial]) {
                if !printed_initial && serial.dtr() {
                    printed_initial = true;
                    print_report(
                        &mut usb_dev,
                        &mut serial,
                        day_name,
                        sys_freq_hz,
                        input.len(),
                        &p1,
                        &p2,
                    );
                }
                continue;
            }

            if let Ok(count) = serial.read(&mut read_buf) {
                for &b in &read_buf[..count] {
                    match b {
                        b'r' | b'R' | b'\r' | b'\n' => {
                            let _ = led.set_high();
                            p1 = execute_solver(input, part1, &timer);
                            p2 = execute_solver(input, part2, &timer);
                            let _ = led.set_low();
                            printed_initial = true;
                            print_report(
                                &mut usb_dev,
                                &mut serial,
                                day_name,
                                sys_freq_hz,
                                input.len(),
                                &p1,
                                &p2,
                            );
                        }
                        b'b' | b'B' => {
                            write_str(
                                &mut usb_dev,
                                &mut serial,
                                "\r\nRebooting into BOOTSEL mode...\r\n",
                            );
                            let start = timer.get_counter();
                            while (timer.get_counter() - start).to_millis() < 50 {
                                usb_dev.poll(&mut [&mut serial]);
                            }
                            reboot(
                                RebootKind::BootSel {
                                    picoboot_disabled: false,
                                    msd_disabled: false,
                                },
                                RebootArch::Normal,
                            );
                        }
                        _ => {}
                    }
                }
            }
        }
    }

    fn execute_solver(
        input: &[u8],
        solver: SolverFn,
        timer: &Timer<hal::timer::CopyableTimer0>,
    ) -> RunResult {
        // SAFETY: Single-core sequential access; scratch is zeroed before every run.
        let scratch = unsafe { &mut *SCRATCH.0.get() };
        scratch.fill(0);

        let start_us = timer.get_counter();
        let start_cycles = riscv::register::mcycle::read64();

        let answer = unsafe {
            solver(
                input.as_ptr(),
                input.len(),
                scratch.as_mut_ptr(),
                scratch.len(),
            )
        };

        let end_cycles = riscv::register::mcycle::read64();
        let end_us = timer.get_counter();

        RunResult {
            answer,
            elapsed_us: (end_us - start_us).to_micros(),
            cycles: end_cycles.wrapping_sub(start_cycles),
        }
    }

    fn print_report(
        usb_dev: &mut UsbDevice<'_, UsbBus>,
        serial: &mut SerialPort<'_, UsbBus>,
        day_name: &str,
        sys_freq_hz: u32,
        input_len: usize,
        p1: &RunResult,
        p2: &RunResult,
    ) {
        let input_kind = if cfg!(feature = "example") { "example" } else { "real" };
        let mut buf = StackBuf::<512>::new();
        let _ = writeln!(buf, "\r\n========================================");
        let _ = writeln!(buf, " AoC 2026 - {} [{}] (RP2350 Hazard3 RISC-V)", day_name, input_kind);
        let _ = writeln!(
            buf,
            " Clock: {} MHz | Input: {} B | Scratch: {} KiB",
            sys_freq_hz / 1_000_000,
            input_len,
            SCRATCH_SIZE / 1024
        );
        let _ = writeln!(buf, "----------------------------------------");
        let _ = writeln!(
            buf,
            " Part 1: {} ({} us, {} cycles)",
            p1.answer, p1.elapsed_us, p1.cycles
        );
        let _ = writeln!(
            buf,
            " Part 2: {} ({} us, {} cycles)",
            p2.answer, p2.elapsed_us, p2.cycles
        );
        let _ = writeln!(buf, "========================================");
        let _ = writeln!(buf, " [r / Enter] re-run   [b] reboot to BOOTSEL\r");

        write_str(usb_dev, serial, buf.as_str());
    }

    fn write_str(
        usb_dev: &mut UsbDevice<'_, UsbBus>,
        serial: &mut SerialPort<'_, UsbBus>,
        s: &str,
    ) {
        let mut remaining = s.as_bytes();
        while !remaining.is_empty() {
            usb_dev.poll(&mut [serial]);
            match serial.write(remaining) {
                Ok(0) | Err(UsbError::WouldBlock) => {}
                Ok(n) => remaining = &remaining[n..],
                Err(_) => break,
            }
        }
    }
}

// ============================================================================
// QEMU `virt` RISC-V 32-bit backend (UART0 stdout + SiFive test finisher exit)
// ============================================================================

#[cfg(feature = "qemu")]
mod backend {
    use super::*;
    use core::panic::PanicInfo;

    /// QEMU `virt` NS16550A UART0 TX register.
    const UART0_TX: *mut u8 = 0x1000_0000 as *mut u8;

    /// QEMU `virt` SiFive Test/Finisher MMIO register for clean shutdown.
    const SIFIVE_TEST: *mut u32 = 0x0010_0000 as *mut u32;
    const FINISHER_PASS: u32 = 0x5555;
    const FINISHER_FAIL: u32 = 0x3333;

    struct UartWriter;

    impl fmt::Write for UartWriter {
        fn write_str(&mut self, s: &str) -> fmt::Result {
            for &b in s.as_bytes() {
                unsafe { UART0_TX.write_volatile(b) };
            }
            Ok(())
        }
    }

    fn qemu_exit(code: u32) -> ! {
        unsafe { SIFIVE_TEST.write_volatile(code) };
        loop {
            riscv::asm::wfi();
        }
    }

    pub fn run(day_name: &str, input: &[u8], part1: SolverFn, part2: SolverFn) -> ! {
        let (p1_ans, p1_cycles) = execute_solver(input, part1);
        let (p2_ans, p2_cycles) = execute_solver(input, part2);

        let input_kind = if cfg!(feature = "example") { "example" } else { "real" };
        let mut out = UartWriter;
        let _ = writeln!(out, "========================================");
        let _ = writeln!(out, " AoC 2026 - {} [{}] (QEMU virt RV32IMAC)", day_name, input_kind);
        let _ = writeln!(
            out,
            " Input: {} B | Scratch: {} KiB",
            input.len(),
            SCRATCH_SIZE / 1024
        );
        let _ = writeln!(out, "----------------------------------------");
        let _ = writeln!(out, " Part 1: {} ({} cycles)", p1_ans, p1_cycles);
        let _ = writeln!(out, " Part 2: {} ({} cycles)", p2_ans, p2_cycles);
        let _ = writeln!(out, "========================================");

        qemu_exit(FINISHER_PASS);
    }

    fn execute_solver(input: &[u8], solver: SolverFn) -> (i64, u64) {
        // SAFETY: Single-core sequential access; scratch is zeroed before every run.
        let scratch = unsafe { &mut *SCRATCH.0.get() };
        scratch.fill(0);

        let start_cycles = riscv::register::mcycle::read64();
        let answer = unsafe {
            solver(
                input.as_ptr(),
                input.len(),
                scratch.as_mut_ptr(),
                scratch.len(),
            )
        };
        let end_cycles = riscv::register::mcycle::read64();

        (answer, end_cycles.wrapping_sub(start_cycles))
    }

    /// Print trap details (mcause, mepc, mtval) and exit QEMU on RISC-V exceptions
    /// (e.g., illegal instruction, misaligned access, or out-of-bounds load/store).
    #[unsafe(no_mangle)]
    extern "C" fn ExceptionHandler() -> ! {
        let cause = riscv::register::mcause::read().bits();
        let epc = riscv::register::mepc::read();
        let tval = riscv::register::mtval::read();
        let mut out = UartWriter;
        let _ = writeln!(
            out,
            "\n[RISC-V EXCEPTION] mcause=0x{:08x} mepc=0x{:08x} mtval=0x{:08x}",
            cause, epc, tval
        );
        qemu_exit(FINISHER_FAIL);
    }

    #[panic_handler]
    fn panic(info: &PanicInfo) -> ! {
        let mut out = UartWriter;
        let _ = writeln!(out, "\n[PANIC] {}", info);
        qemu_exit(FINISHER_FAIL);
    }
}

/// Main harness entry point called by `day_entry!`.
pub fn run(day_name: &str, input: &[u8], part1: SolverFn, part2: SolverFn) -> ! {
    backend::run(day_name, input, part1, part2)
}
