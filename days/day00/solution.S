# Day 00 — Example / Template RISC-V (RV32IMAC) Solution
#
# ABI (ilp32):
#   Arguments:
#     a0 (x10) = input_ptr   (*const u8, read-only in flash)
#     a1 (x11) = input_len   (usize, byte length)
#     a2 (x12) = scratch_ptr (*mut u8, 16-byte aligned, zeroed in SRAM)
#     a3 (x13) = scratch_len (usize, 384 KiB)
#   Return (i64):
#     a0 (x10) = low  32 bits
#     a1 (x11) = high 32 bits
#   Caller-saved (scratch): t0-t6, a0-a7
#   Callee-saved (must preserve): s0-s11, sp, ra

.section .text

# --------------------------------------------------------------------------
# solve_part1: Sum all unsigned decimal integers in the input (64-bit sum).
# For days/day00/input.txt -> 202.
# --------------------------------------------------------------------------
.global solve_part1
.type solve_part1, @function
solve_part1:
    add     t0, a0, a1          # t0 = end pointer (input_ptr + input_len)
    mv      t1, a0              # t1 = current cursor
    li      t2, 0               # t2 = sum_lo
    li      t3, 0               # t3 = sum_hi
    li      t4, 0               # t4 = current parsed number
    li      t5, 0               # t5 = in_number flag
    li      t6, 10              # t6 = constant 10

.Lp1_loop:
    bgeu    t1, t0, .Lp1_eof
    lbu     a4, 0(t1)           # a4 = *cursor
    addi    t1, t1, 1

    # Check if '0' <= a4 <= '9'
    addi    a5, a4, -48         # a5 = a4 - '0'
    bgeu    a5, t6, .Lp1_sep    # unsigned >= 10 means not a digit

    # Accumulate digit: t4 = t4 * 10 + a5
    mul     t4, t4, t6
    add     t4, t4, a5
    li      t5, 1
    j       .Lp1_loop

.Lp1_sep:
    beqz    t5, .Lp1_loop       # skip consecutive delimiters
    # 64-bit add: (t3:t2) += t4
    add     a6, t2, t4
    sltu    a7, a6, t2          # carry = (new_lo < old_lo) ? 1 : 0
    mv      t2, a6
    add     t3, t3, a7
    li      t4, 0
    li      t5, 0
    j       .Lp1_loop

.Lp1_eof:
    beqz    t5, .Lp1_done
    add     a6, t2, t4
    sltu    a7, a6, t2
    mv      t2, a6
    add     t3, t3, a7

.Lp1_done:
    mv      a0, t2              # return low 32 bits
    mv      a1, t3              # return high 32 bits
    ret
.size solve_part1, .-solve_part1


# --------------------------------------------------------------------------
# solve_part2: Parse integers into scratch SRAM, then return the maximum.
# For days/day00/input.txt -> 100.
# --------------------------------------------------------------------------
.global solve_part2
.type solve_part2, @function
solve_part2:
    add     t0, a0, a1          # t0 = input end
    mv      t1, a0              # t1 = input cursor
    mv      t2, a2              # t2 = scratch write pointer (u32 array)
    li      t3, 0               # t3 = count of parsed integers
    li      t4, 0               # t4 = current number
    li      t5, 0               # t5 = in_number flag
    li      t6, 10              # t6 = constant 10

.Lp2_parse:
    bgeu    t1, t0, .Lp2_parse_eof
    lbu     a4, 0(t1)
    addi    t1, t1, 1

    addi    a5, a4, -48
    bgeu    a5, t6, .Lp2_parse_sep

    mul     t4, t4, t6
    add     t4, t4, a5
    li      t5, 1
    j       .Lp2_parse

.Lp2_parse_sep:
    beqz    t5, .Lp2_parse
    sw      t4, 0(t2)           # store parsed u32 into scratch
    addi    t2, t2, 4
    addi    t3, t3, 1
    li      t4, 0
    li      t5, 0
    j       .Lp2_parse

.Lp2_parse_eof:
    beqz    t5, .Lp2_find_max
    sw      t4, 0(t2)
    addi    t3, t3, 1

.Lp2_find_max:
    li      a0, 0               # a0 = max
    mv      t1, a2              # t1 = scratch read pointer

.Lp2_max_loop:
    beqz    t3, .Lp2_done
    lw      t4, 0(t1)
    addi    t1, t1, 4
    addi    t3, t3, -1
    bgeu    a0, t4, .Lp2_max_loop
    mv      a0, t4
    j       .Lp2_max_loop

.Lp2_done:
    li      a1, 0               # high 32 bits = 0
    ret
.size solve_part2, .-solve_part2
