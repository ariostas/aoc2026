# Day 02 — Fulminating Farmland (Agentic-AI RV32IMAC Solution)
#
# Part 1: Waypoints repeat in a 6-color cycle: r(0), o(1), y(2), g(3), b(4), v(5).
#         The robot starts at red (0). Each instruction moves forward to the
#         very next waypoint of that color (distance in 1..6). Return total
#         distance traveled (64-bit).
#         Example input ("obbvb") -> 16.
# Part 2: Placeholder (returns 0; Part 2 description requires AoC login).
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
# solve_part1: Simulate robot waypoint traversal and sum distances (64-bit).
# --------------------------------------------------------------------------
.global solve_part1
.type solve_part1, @function
solve_part1:
    add     t0, a0, a1          # t0 = input end pointer
    mv      t1, a0              # t1 = input cursor
    li      t2, 0               # t2 = total_lo
    li      t3, 0               # t3 = total_hi
    li      t4, 0               # t4 = current color index (0 = red)

.Lp1_loop:
    bgeu    t1, t0, .Lp1_done
    lbu     a4, 0(t1)
    addi    t1, t1, 1

    li      t5, 114             # 'r' -> 0
    beq     a4, t5, .Lp1_r
    li      t5, 111             # 'o' -> 1
    beq     a4, t5, .Lp1_o
    li      t5, 121             # 'y' -> 2
    beq     a4, t5, .Lp1_y
    li      t5, 103             # 'g' -> 3
    beq     a4, t5, .Lp1_g
    li      t5, 98              # 'b' -> 4
    beq     a4, t5, .Lp1_b
    li      t5, 118             # 'v' -> 5
    beq     a4, t5, .Lp1_v
    j       .Lp1_loop           # ignore whitespace/newlines

.Lp1_r:
    li      a5, 0
    j       .Lp1_step
.Lp1_o:
    li      a5, 1
    j       .Lp1_step
.Lp1_y:
    li      a5, 2
    j       .Lp1_step
.Lp1_g:
    li      a5, 3
    j       .Lp1_step
.Lp1_b:
    li      a5, 4
    j       .Lp1_step
.Lp1_v:
    li      a5, 5

.Lp1_step:
    sub     a6, a5, t4          # d = target - pos
    bgtz    a6, .Lp1_add        # if d > 0, use d
    addi    a6, a6, 6           # else d += 6 (wraps into 1..6)

.Lp1_add:
    add     a7, t2, a6          # 64-bit add: (t3:t2) += d
    sltu    t5, a7, t2
    mv      t2, a7
    add     t3, t3, t5
    mv      t4, a5              # pos = target
    j       .Lp1_loop

.Lp1_done:
    mv      a0, t2
    mv      a1, t3
    ret
.size solve_part1, .-solve_part1


# --------------------------------------------------------------------------
# solve_part2: Placeholder until Part 2 is unlocked/provided.
# --------------------------------------------------------------------------
.global solve_part2
.type solve_part2, @function
solve_part2:
    li      a0, 0
    li      a1, 0
    ret
.size solve_part2, .-solve_part2
