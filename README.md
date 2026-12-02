# Advent of Code 2026 — RISC-V Assembly on Raspberry Pi Pico 2

Advent of Code solutions written in **RV32IMAC RISC-V assembly**, running on the **Hazard3 RISC-V cores** of a **Raspberry Pi Pico 2 (RP2350)** (150 MHz, 520 KiB SRAM, 4 MiB flash) inside a minimal Rust (`rp235x-hal`) harness.

## Project Layout

```text
.
├── .cargo/config.toml      # Default target (riscv32imac-unknown-none-elf)
├── rp235x_riscv.x          # RP2350 RISC-V linker script (FLASH, SRAM, IMAGE_DEF)
├── qemu_virt.x             # QEMU `virt` linker script (mirrors 4 MiB / 512 KiB limits)
├── scripts/qemu.sh         # Build, run, and GDB/LLDB-debug any day in QEMU
├── src/
│   ├── lib.rs              # Rust harness (`pico2` USB-CDC + `qemu` UART0 backends)
│   └── bin/
│       └── day00.rs        # Per-day entry point (works on both Pico 2 and QEMU)
├── days/
│   └── day00/
│       └── solution.S      # Standalone RISC-V assembly solution
└── inputs/
    ├── day00_example.txt   # Example inputs (tracked in git)
    └── dayXX.txt           # Real puzzle inputs (gitignored)
```

## Assembly ABI

Each `solution.S` must export two C-ABI functions (`solve_part1` and `solve_part2`) assembled with `rustc`'s built-in LLVM RISC-V assembler (`RV32IMAC`, `ilp32`):

```c
int64_t solve_part1(const uint8_t *input_ptr, size_t input_len,
                    uint8_t *scratch_ptr, size_t scratch_len);
int64_t solve_part2(const uint8_t *input_ptr, size_t input_len,
                    uint8_t *scratch_ptr, size_t scratch_len);
```

| Register | Role |
| --- | --- |
| `a0` (`x10`) | `input_ptr` (read-only in flash) / **Return low 32 bits** |
| `a1` (`x11`) | `input_len` (bytes) / **Return high 32 bits** |
| `a2` (`x12`) | `scratch_ptr` (16-byte aligned, zeroed before each part) |
| `a3` (`x13`) | `scratch_len` (`384 KiB` = `393216` bytes) |
| `t0`–`t6`, `a0`–`a7` | Caller-saved (freely clobberable) |
| `s0`–`s11`, `sp`, `ra` | Callee-saved (must preserve if modified) |

## Adding a New Day

1. Create `days/day01/solution.S`.
2. Add inputs in `inputs/`:
   - `inputs/day01_example.txt` (tracked in git)
   - `inputs/day01.txt` (automatically gitignored)
3. Create `src/bin/day01.rs`:
   ```rust
   #![no_std]
   #![no_main]

   aoc2026::day_entry!(
       "Day 01",
       "../../days/day01/solution.S",
       "../../inputs/day01_example.txt",
       "../../inputs/day01.txt"
   );
   ```
4. Test with `./scripts/qemu.sh day01 --example` or build for Pico 2 with `cargo build --release --bin day01` (add `--features example` to use the example input on hardware).

## Testing & Debugging in QEMU

You can run and step-debug the exact same `solution.S` and `dayXX.rs` binaries locally in QEMU (mirroring the Pico 2's 384 KiB scratch / 512 KiB RAM constraint):

```bash
# Install QEMU (macOS)
brew install qemu

# Build and run day00 in QEMU (prints results to stdout and exits cleanly)
./scripts/qemu.sh day00

# Launch paused with a GDB server on localhost:1234
./scripts/qemu.sh day00 --debug
```

In another terminal, attach with `lldb` (pre-installed on macOS) or `riscv64-elf-gdb`:

```bash
lldb target/riscv32imac-unknown-none-elf/release/day00 \
  -o 'gdb-remote localhost:1234' \
  -o 'b solve_part1' \
  -o 'c'
```

Useful LLDB commands while stepping through assembly: `si` (step instruction), `register read` (inspect `a0`–`a7`, `t0`–`t6`, `s0`–`s11`), `disassemble -f` (view current function).

If your assembly triggers a RISC-V exception (illegal instruction, misaligned access, or invalid memory access), the QEMU harness prints `mcause`, `mepc`, and `mtval` and exits with a non-zero status.

## Building, Flashing & Viewing Output (Pico 2)

### 1. Install `picotool` (macOS)

```bash
brew install picotool
```

Once installed, uncomment `runner = "picotool load -u -v -x -t elf"` in `.cargo/config.toml` to flash directly with `cargo run`.

### 2. Build & Flash

Hold **BOOTSEL** while plugging in the Pico 2 (or press `b` in the serial console if the harness is already running), then:

```bash
# Build ELF
cargo build --release --bin day00

# Flash directly with picotool
picotool load -u -v -x -t elf target/riscv32imac-unknown-none-elf/release/day00

# Or convert to UF2 and drag-and-drop onto the RP2350 USB drive
picotool uf2 convert target/riscv32imac-unknown-none-elf/release/day00 day00.uf2 -t elf
```

### 3. Connect Over USB Serial

```bash
# Find the Pico 2 serial device on macOS
ls /dev/cu.usbmodem*

# Connect (press Enter or 'r' to re-run, 'b' to reboot into BOOTSEL; Ctrl-A K Y to exit screen)
screen /dev/cu.usbmodem* 115200
```
