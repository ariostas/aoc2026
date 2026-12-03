# Day 01 — Dusty Shed (Agentic-AI RV32IMAC Solution)
#
# Part 1: Count occurrences of each unsigned integer container ID in the input,
#         find the three most common IDs, and return their 64-bit product.
#         Example input -> 76 * 57 * 43 = 186276.
# Part 2: Find the three least common IDs and return their 64-bit product.
#         Example input -> 45 * 78 * 55 = 193050.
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
# solve_part1: Product of the three most common IDs (mode = 0).
# --------------------------------------------------------------------------
.global solve_part1
.type solve_part1, @function
solve_part1:
    li      a4, 0
    j       .Lsolve_common
.size solve_part1, .-solve_part1


# --------------------------------------------------------------------------
# solve_part2: Product of the three least common IDs (mode = 1).
# --------------------------------------------------------------------------
.global solve_part2
.type solve_part2, @function
solve_part2:
    li      a4, 1
    j       .Lsolve_common
.size solve_part2, .-solve_part2


# --------------------------------------------------------------------------
# .Lsolve_common:
#   Open-addressing hash table in scratch SRAM (32768 x 8B = 256 KiB).
#   Each slot stores (key: u32 at +0, count: u32 at +4); count == 0 is empty.
#   a4 = 0 -> top 3 most common; a4 = 1 -> bottom 3 least common.
# --------------------------------------------------------------------------
.Lsolve_common:
    addi    sp, sp, -16
    sw      s0, 0(sp)
    sw      s1, 4(sp)
    sw      s2, 8(sp)
    sw      s3, 12(sp)

    mv      s3, a4              # s3 = mode (0 = max3, 1 = min3)
    add     t0, a0, a1          # t0 = input end pointer
    mv      t1, a0              # t1 = input cursor
    li      t2, 0               # t2 = current parsed ID
    li      t3, 0               # t3 = in_number flag
    li      t4, 10              # t4 = decimal base 10
    mv      s0, a2              # s0 = hash table base (scratch_ptr)
    li      s1, 0x7FFF          # s1 = table mask (32768 - 1)
    li      s2, 0x9E3779B1      # s2 = Knuth multiplicative hash constant

.Lparse_loop:
    bgeu    t1, t0, .Lparse_eof
    lbu     a4, 0(t1)
    addi    t1, t1, 1

    addi    a5, a4, -48         # a5 = ch - '0'
    bgeu    a5, t4, .Lparse_sep # non-digit separator

    mul     t2, t2, t4
    add     t2, t2, a5
    li      t3, 1
    j       .Lparse_loop

.Lparse_sep:
    beqz    t3, .Lparse_loop    # skip consecutive delimiters
    j       .Lhash_insert

.Lparse_eof:
    beqz    t3, .Lscan_dispatch # all numbers inserted

.Lhash_insert:
    # Hash key t2 into [0, 32767] and linearly probe
    mul     a5, t2, s2
    srli    a5, a5, 17

.Lhash_probe:
    slli    a6, a5, 3           # byte offset = idx * 8
    add     a6, s0, a6          # slot pointer
    lw      a7, 4(a6)           # slot count
    beqz    a7, .Lhash_new_slot
    lw      t5, 0(a6)           # slot key
    beq     t5, t2, .Lhash_inc_slot
    addi    a5, a5, 1
    and     a5, a5, s1
    j       .Lhash_probe

.Lhash_new_slot:
    sw      t2, 0(a6)
    li      a7, 1
    sw      a7, 4(a6)
    li      t2, 0
    li      t3, 0
    j       .Lparse_loop

.Lhash_inc_slot:
    addi    a7, a7, 1
    sw      a7, 4(a6)
    li      t2, 0
    li      t3, 0
    j       .Lparse_loop

.Lscan_dispatch:
    mv      t0, s0              # t0 = slot cursor
    li      t1, 262144          # 32768 * 8 bytes
    add     t1, s0, t1          # t1 = table end
    bnez    s3, .Lscan_min

    # --- Part 1: Find top 3 most common (count, id) pairs ---
    li      t2, 0               # t2 = c1 (1st highest count)
    li      t3, 0               # t3 = id1
    li      t4, 0               # t4 = c2 (2nd highest count)
    li      t5, 0               # t5 = id2
    li      t6, 0               # t6 = c3 (3rd highest count)
    li      a4, 0               # a4 = id3

.Lmax_loop:
    bgeu    t0, t1, .Lmul_result
    lw      a5, 4(t0)           # a5 = slot count
    beqz    a5, .Lmax_next
    lw      a6, 0(t0)           # a6 = slot key

    bleu    a5, t2, .Lmax_chk2
    mv      t6, t4
    mv      a4, t5
    mv      t4, t2
    mv      t5, t3
    mv      t2, a5
    mv      t3, a6
    j       .Lmax_next

.Lmax_chk2:
    bleu    a5, t4, .Lmax_chk3
    mv      t6, t4
    mv      a4, t5
    mv      t4, a5
    mv      t5, a6
    j       .Lmax_next

.Lmax_chk3:
    bleu    a5, t6, .Lmax_next
    mv      t6, a5
    mv      a4, a6

.Lmax_next:
    addi    t0, t0, 8
    j       .Lmax_loop

    # --- Part 2: Find bottom 3 least common (count, id) pairs ---
.Lscan_min:
    li      t2, -1              # t2 = c1 (0xFFFFFFFF, 1st lowest count)
    li      t3, 0               # t3 = id1
    li      t4, -1              # t4 = c2 (0xFFFFFFFF, 2nd lowest count)
    li      t5, 0               # t5 = id2
    li      t6, -1              # t6 = c3 (0xFFFFFFFF, 3rd lowest count)
    li      a4, 0               # a4 = id3

.Lmin_loop:
    bgeu    t0, t1, .Lmul_result
    lw      a5, 4(t0)           # a5 = slot count
    beqz    a5, .Lmin_next
    lw      a6, 0(t0)           # a6 = slot key

    bgeu    a5, t2, .Lmin_chk2
    mv      t6, t4
    mv      a4, t5
    mv      t4, t2
    mv      t5, t3
    mv      t2, a5
    mv      t3, a6
    j       .Lmin_next

.Lmin_chk2:
    bgeu    a5, t4, .Lmin_chk3
    mv      t6, t4
    mv      a4, t5
    mv      t4, a5
    mv      t5, a6
    j       .Lmin_next

.Lmin_chk3:
    bgeu    a5, t6, .Lmin_next
    mv      t6, a5
    mv      a4, a6

.Lmin_next:
    addi    t0, t0, 8
    j       .Lmin_loop

.Lmul_result:
    # 64-bit unsigned product: id1 (t3) * id2 (t5) * id3 (a4)
    mul     a5, t3, t5          # p12_lo
    mulhu   a6, t3, t5          # p12_hi
    mul     a0, a5, a4          # res_lo = (p12_lo * id3)_lo
    mulhu   a7, a5, a4          # carry  = (p12_lo * id3)_hi
    mul     a1, a6, a4          # res_hi = (p12_hi * id3)_lo
    add     a1, a1, a7          # res_hi += carry

    lw      s0, 0(sp)
    lw      s1, 4(sp)
    lw      s2, 8(sp)
    lw      s3, 12(sp)
    addi    sp, sp, 16
    ret
