# Day XX — Human RISC-V (RV32IMAC) Solution Template
#
# Copy this file to solutions/human/dayXX.S and create src/bin/human_dayXX.rs.
# Note: Use `#` for comments (global_asm! uses LLVM's assembler without cpp).
#
# ABI (RV32IMAC / ilp32):
#   Arguments:
#     a0 (x10) = input_ptr   (*const u8, read-only)
#     a1 (x11) = input_len   (usize, byte length)
#     a2 (x12) = scratch_ptr (*mut u8, 16-byte aligned, zeroed before each part)
#     a3 (x13) = scratch_len (usize, 384 KiB = 393216 bytes)
#   Return (i64):
#     a0 (x10) = low  32 bits
#     a1 (x11) = high 32 bits (set to 0 for unsigned 32-bit answers)
#   Caller-saved (freely clobberable): t0-t6, a0-a7
#   Callee-saved (preserve if used):   s0-s11, sp, ra

.section .text

# --------------------------------------------------------------------------
# Part 1
# --------------------------------------------------------------------------
.global solve_part1
.type solve_part1, @function
solve_part1:
    # Optional prologue if you use s-registers or call helper functions:
    # addi    sp, sp, -16
    # sw      ra, 12(sp)
    # sw      s0,  8(sp)

    # TODO: implement Part 1
    li      a0, 0               # return low 32 bits
    li      a1, 0               # return high 32 bits

    # Optional epilogue:
    # lw      s0,  8(sp)
    # lw      ra, 12(sp)
    # addi    sp, sp, 16
    ret
.size solve_part1, .-solve_part1


# --------------------------------------------------------------------------
# Part 2
# --------------------------------------------------------------------------
.global solve_part2
.type solve_part2, @function
solve_part2:
    # TODO: implement Part 2
    li      a0, 0               # return low 32 bits
    li      a1, 0               # return high 32 bits
    ret
.size solve_part2, .-solve_part2
