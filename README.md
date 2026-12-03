# Advent of Code 2026 — RISC-V Assembly on Raspberry Pi Pico 2

Advent of Code solutions written in **RV32IMAC RISC-V assembly**, running on the **Hazard3 RISC-V cores** of a **Raspberry Pi Pico 2 (RP2350)** (150 MHz, 520 KiB SRAM, 4 MiB flash) inside a minimal Rust (`rp235x-hal`) harness.

## Authorship & AI Usage

- **Harness & tooling**: The Rust harness, linker scripts, QEMU setup, and interactive RISC-V web workbench (`web/`) in this repository were generated with agentic AI.
- **Agentic-AI solutions (`solutions/ai/` & `solutions/ai-python/`)**: Written by agentic AI (RISC-V assembly solutions plus `python3` reference implementations; `solutions/ai/day00.S` is a template/smoke test).
- **Human solutions (`solutions/human/`)**: Fully written by me (at most with occasional help from non-agentic AI, e.g., reference questions).

## Project Layout

```text
.
├── .cargo/config.toml      # Default target (riscv32imac-unknown-none-elf)
├── rp235x_riscv.x          # RP2350 RISC-V linker script (FLASH, SRAM, IMAGE_DEF)
├── qemu_virt.x             # QEMU `virt` linker script (mirrors 4 MiB / 512 KiB limits)
├── scripts/qemu.sh         # Build, run, and GDB/LLDB-debug any solution in QEMU
├── src/
│   ├── lib.rs              # Rust harness (`pico2` USB-CDC + `qemu` UART0 backends)
│   └── bin/
│       └── ai_day00.rs     # Per-solution entry points (`human_dayXX.rs`, `ai_dayXX.rs`)
├── solutions/
│   ├── human/              # Human-written RISC-V assembly solutions (`dayXX.S`)
│   ├── ai/                 # Agentic-AI RISC-V assembly solutions (`dayXX.S`)
│   └── ai-python/          # Agentic-AI Python reference implementations (`dayXX.py`)
└── inputs/
    ├── day00_example.txt   # Example inputs (tracked in git)
    └── dayXX.txt           # Real puzzle inputs (gitignored)
```

## Assembly ABI

Each `.S` file must export two C-ABI functions (`solve_part1` and `solve_part2`) assembled with `rustc`'s built-in LLVM RISC-V assembler (`RV32IMAC`, `ilp32`):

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

1. Add inputs in `inputs/`:
   - `inputs/day01_example.txt` (tracked in git)
   - `inputs/day01.txt` (automatically gitignored)
2. Copy `solutions/human/template.S` to `solutions/human/day01.S` (or create `solutions/ai/day01.S`).
3. Create a matching binary entry point in `src/bin/human_day01.rs` (or `src/bin/ai_day01.rs`):
   ```rust
   #![no_std]
   #![no_main]

   aoc2026::day_entry!(
       "Day 01 (Human)",
       "../../solutions/human/day01.S",
       "../../inputs/day01_example.txt",
       "../../inputs/day01.txt"
   );
   ```
4. Test in QEMU with `./scripts/qemu.sh human_day01 --example` or build for Pico 2 with `cargo build --release --bin human_day01` (add `--features example` to use the example input on hardware).

## Interactive RISC-V Web Workbench (`web/`)

Live deployment (GitHub Pages): https://ariostas.github.io/aoc2026/

The `web/` directory contains a browser-based RISC-V (RV32IM) assembly IDE powered by a Rust-to-WebAssembly assembler and simulator (`web/rv32-sim/`), mirroring the RP2350 memory map (`0x10100000` input, `0x20000000` 384 KiB scratch SRAM, `0x20080000` stack top):

```bash
cd web
npm install
npm run build:wasm   # builds web/rv32-sim -> web/src/wasm
npm run dev          # starts local dev server (usually http://localhost:5173)
```

Features:
- CodeMirror 6 editor with RISC-V syntax highlighting, active PC line tracking, and clickable gutter breakpoints.
- Single-step (`F10`), step-back (`Shift+F10`), animated/full-speed run (`F5`), and instant preset loading for existing AI solutions and the human template.
- Live 32-register inspector (Hex / `u32` / `i32`, changed-register glow, click any pointer to jump to RAM).
- Memory visualizer for Scratch, Stack (`sp`), Input, and Code (Hex+ASCII or `u32` words, last-write highlighting).
- Searchable RV32IM & AoC ABI cheat sheet with one-click snippet insertion and `.S` export.

## Testing & Debugging in QEMU

You can run and step-debug the exact same `.S` and `src/bin/*.rs` binaries locally in QEMU (mirroring the Pico 2's 384 KiB scratch / 512 KiB RAM constraint):

```bash
# Install QEMU (macOS)
brew install qemu

# Build and run ai_day00 in QEMU (prints results to stdout and exits cleanly)
./scripts/qemu.sh ai_day00 --example

# Launch paused with a GDB server on localhost:1234
./scripts/qemu.sh ai_day00 --example --debug
```

In another terminal, attach with `lldb` (pre-installed on macOS) or `riscv64-elf-gdb`:

```bash
lldb target/riscv32imac-unknown-none-elf/release/ai_day00 \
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
cargo build --release --bin ai_day00

# Flash directly with picotool
picotool load -u -v -x -t elf target/riscv32imac-unknown-none-elf/release/ai_day00

# Or convert to UF2 and drag-and-drop onto the RP2350 USB drive
picotool uf2 convert target/riscv32imac-unknown-none-elf/release/ai_day00 ai_day00.uf2 -t elf
```

### 3. Connect Over USB Serial

```bash
# Find the Pico 2 serial device on macOS
ls /dev/cu.usbmodem*

# Connect (press Enter or 'r' to re-run, 'b' to reboot into BOOTSEL; Ctrl-A K Y to exit screen)
screen /dev/cu.usbmodem* 115200
```
