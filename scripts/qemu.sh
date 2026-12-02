#!/usr/bin/env bash
set -euo pipefail

if [[ $# -lt 1 ]]; then
    echo "Usage: $0 <bin> [--example] [--debug]"
    echo "Example: $0 ai_day00"
    echo "Example: $0 ai_day00 --example"
    echo "Example: $0 human_day01 --example --debug"
    exit 1
fi

DAY="$1"
shift

DEBUG=0
FEATURES="qemu"

for arg in "$@"; do
    case "$arg" in
        --example)
            FEATURES="$FEATURES,example"
            ;;
        --debug)
            DEBUG=1
            ;;
        *)
            echo "Unknown option: $arg" >&2
            exit 1
            ;;
    esac
done

if ! command -v qemu-system-riscv32 >/dev/null 2>&1; then
    echo "Error: qemu-system-riscv32 not found. Install it with: brew install qemu" >&2
    exit 1
fi

cargo build --release --bin "$DAY" --no-default-features --features "$FEATURES"

ELF="target/riscv32imac-unknown-none-elf/release/$DAY"

if [[ "$DEBUG" -eq 1 ]]; then
    echo "Starting QEMU GDB server on localhost:1234 (paused at reset)."
    echo "Attach in another terminal with:"
    echo "  lldb $ELF -o 'gdb-remote localhost:1234' -o 'b solve_part1' -o 'c'"
    echo "  # or: riscv64-elf-gdb $ELF -ex 'target remote :1234' -ex 'b solve_part1' -ex 'c'"
    exec qemu-system-riscv32 \
        -machine virt \
        -cpu rv32 \
        -bios none \
        -nographic \
        -s -S \
        -kernel "$ELF"
else
    exec qemu-system-riscv32 \
        -machine virt \
        -cpu rv32 \
        -bios none \
        -nographic \
        -kernel "$ELF"
fi
