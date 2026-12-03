# Day 03 — Foggy Forest (Agentic-AI RV32IMAC Solution)
#
# Part 1: Given a rectangular grid of trees ('#') and ground ('.'), count the
#         number of axis-aligned squares whose four corners are all trees ('#'),
#         i.e. (r, c), (r, c+d), (r+d, c), (r+d, c+d) for d >= 1.
#         Example input (#.#.# / ..... / #.#.# / ..... / #.#.#) -> 5.
# Part 2: Count squares at ANY rotation whose four corners are trees ('#').
#         Every lattice square has a unique topmost-then-leftmost corner
#         P0 = (r0, c0) and clockwise neighbor P1 = (r1, c1) with dr = r1-r0 >= 0
#         and dc = c1-c0 > 0, giving P2 = (r0+dc, c0-dr) and P3 = (r1+dc, c1-dr).
#         Example input (#.#.# / ..... / #.#.# / ..... / #.#.#) -> 6.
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
# solve_part1: Parse grid into scratch_ptr (1 byte/cell: 1='#', 0='.') and
#              count all axis-aligned squares with '#' at all 4 corners.
# --------------------------------------------------------------------------
.global solve_part1
.type solve_part1, @function
solve_part1:
    # Phase 1: Parse input into contiguous H x W byte array at scratch_ptr.
    #   t0 = input cursor
    #   t1 = input end
    #   t2 = output cursor (in scratch_ptr)
    #   t3 = W (width of first non-empty row)
    #   t4 = H (number of non-empty rows)
    #   t5 = cur_w (cells in current row)
    #   a4 = scratch end (bounds check)
    mv      t0, a0
    add     t1, a0, a1
    mv      t2, a2
    add     a4, a2, a3
    li      t3, 0
    li      t4, 0
    li      t5, 0

.Lp1_parse:
    bgeu    t0, t1, .Lp1_parse_eof
    lbu     t6, 0(t0)
    addi    t0, t0, 1

    li      a5, 35              # '#'
    beq     t6, a5, .Lp1_tree
    li      a5, 46              # '.'
    beq     t6, a5, .Lp1_ground
    li      a5, 10              # '\n'
    beq     t6, a5, .Lp1_newline
    j       .Lp1_parse          # ignore '\r' or other chars

.Lp1_tree:
    bgeu    t2, a4, .Lp1_zero   # guard against exceeding scratch_len
    li      a5, 1
    sb      a5, 0(t2)
    addi    t2, t2, 1
    addi    t5, t5, 1
    j       .Lp1_parse

.Lp1_ground:
    bgeu    t2, a4, .Lp1_zero   # guard against exceeding scratch_len
    sb      zero, 0(t2)
    addi    t2, t2, 1
    addi    t5, t5, 1
    j       .Lp1_parse

.Lp1_newline:
    beqz    t5, .Lp1_parse      # skip empty lines
    bnez    t3, .Lp1_nl_inc_h
    mv      t3, t5              # W = cur_w (first non-empty row)
.Lp1_nl_inc_h:
    addi    t4, t4, 1           # H += 1
    li      t5, 0               # cur_w = 0
    j       .Lp1_parse

.Lp1_parse_eof:
    beqz    t5, .Lp1_parsed
    bnez    t3, .Lp1_eof_inc_h
    mv      t3, t5
.Lp1_eof_inc_h:
    addi    t4, t4, 1

.Lp1_parsed:
    li      t0, 2
    bltu    t3, t0, .Lp1_zero   # W < 2 => no squares
    bltu    t4, t0, .Lp1_zero   # H < 2 => no squares

    # Phase 2: Count axis-aligned squares.
    #   a0 = count_lo
    #   a1 = count_hi
    #   a2 = row_ptr (starts at scratch_ptr)
    #   a3 = W
    #   a4 = W + 1
    #   a5 = W - 1
    #   a6 = rem_r (H - 1 down to 1)
    #   a7 = rem_c (W - 1 down to 1)
    #   t1 = cell_ptr
    #   t2 = p_right
    #   t3 = p_right_end
    #   t4 = p_down
    #   t5 = p_diag
    li      a0, 0
    li      a1, 0
    mv      a3, t3              # a3 = W
    addi    a4, a3, 1           # a4 = W + 1
    addi    a5, a3, -1          # a5 = W - 1
    addi    a6, t4, -1          # a6 = rem_r = H - 1

.Lp1_r_loop:
    mv      t1, a2              # cell_ptr = row_ptr
    mv      a7, a5              # rem_c = W - 1

.Lp1_c_loop:
    lbu     t0, 0(t1)           # grid[r][c]
    beqz    t0, .Lp1_next_c

    # max_d = min(rem_r, rem_c)
    mv      t0, a6
    bltu    t0, a7, .Lp1_have_maxd
    mv      t0, a7
.Lp1_have_maxd:
    addi    t2, t1, 1           # p_right     = cell_ptr + 1
    add     t3, t1, t0          # p_right_end = cell_ptr + max_d
    add     t4, t1, a3          # p_down      = cell_ptr + W
    addi    t5, t4, 1           # p_diag      = cell_ptr + W + 1

.Lp1_d_loop:
    lbu     t0, 0(t2)           # grid[r][c + d]
    beqz    t0, .Lp1_next_d
    lbu     t0, 0(t4)           # grid[r + d][c]
    beqz    t0, .Lp1_next_d
    lbu     t0, 0(t5)           # grid[r + d][c + d]
    beqz    t0, .Lp1_next_d

    # Found a square: 64-bit increment (a1:a0) += 1
    addi    a0, a0, 1
    seqz    t0, a0
    add     a1, a1, t0

.Lp1_next_d:
    addi    t2, t2, 1           # p_right += 1
    add     t4, t4, a3          # p_down  += W
    add     t5, t5, a4          # p_diag  += W + 1
    bleu    t2, t3, .Lp1_d_loop

.Lp1_next_c:
    addi    t1, t1, 1           # cell_ptr += 1
    addi    a7, a7, -1          # rem_c -= 1
    bnez    a7, .Lp1_c_loop

    add     a2, a2, a3          # row_ptr += W
    addi    a6, a6, -1          # rem_r -= 1
    bnez    a6, .Lp1_r_loop
    ret

.Lp1_zero:
    li      a0, 0
    li      a1, 0
    ret
.size solve_part1, .-solve_part1


# --------------------------------------------------------------------------
# solve_part2: Count all squares (axis-aligned or rotated) with '#' corners.
#              Scratch layout:
#                [scratch_ptr .. grid_end)  : H * W bytes (1='#', 0='.')
#                [trees_base  .. trees_end) : 4 bytes per '#' tree (u16 r, u16 c)
# --------------------------------------------------------------------------
.global solve_part2
.type solve_part2, @function
solve_part2:
    addi    sp, sp, -16
    sw      s0, 0(sp)
    sw      s1, 4(sp)

    # Phase 1: Parse input into contiguous H x W byte array at scratch_ptr.
    #   t0 = input cursor
    #   t1 = input end
    #   t2 = output cursor (in scratch_ptr)
    #   t3 = W (width of first non-empty row)
    #   t4 = H (number of non-empty rows)
    #   t5 = cur_w (cells in current row)
    #   a4 = scratch_end (bounds check)
    mv      t0, a0
    add     t1, a0, a1
    mv      t2, a2
    add     a4, a2, a3
    li      t3, 0
    li      t4, 0
    li      t5, 0

.Lp2_parse:
    bgeu    t0, t1, .Lp2_parse_eof
    lbu     t6, 0(t0)
    addi    t0, t0, 1

    li      a5, 35              # '#'
    beq     t6, a5, .Lp2_tree
    li      a5, 46              # '.'
    beq     t6, a5, .Lp2_ground
    li      a5, 10              # '\n'
    beq     t6, a5, .Lp2_newline
    j       .Lp2_parse          # ignore '\r' or other chars

.Lp2_tree:
    bgeu    t2, a4, .Lp2_zero
    li      a5, 1
    sb      a5, 0(t2)
    addi    t2, t2, 1
    addi    t5, t5, 1
    j       .Lp2_parse

.Lp2_ground:
    bgeu    t2, a4, .Lp2_zero
    sb      zero, 0(t2)
    addi    t2, t2, 1
    addi    t5, t5, 1
    j       .Lp2_parse

.Lp2_newline:
    beqz    t5, .Lp2_parse
    bnez    t3, .Lp2_nl_inc_h
    mv      t3, t5
.Lp2_nl_inc_h:
    addi    t4, t4, 1
    li      t5, 0
    j       .Lp2_parse

.Lp2_parse_eof:
    beqz    t5, .Lp2_parsed
    bnez    t3, .Lp2_eof_inc_h
    mv      t3, t5
.Lp2_eof_inc_h:
    addi    t4, t4, 1

.Lp2_parsed:
    li      t0, 2
    bltu    t3, t0, .Lp2_zero   # W < 2 => no squares
    bltu    t4, t0, .Lp2_zero   # H < 2 => no squares

    # Phase 2: Build sorted list of '#' tree coordinates (u16 r, u16 c)
    #          starting at 4-byte-aligned address after grid_end (t2).
    #   a2 = grid_base (preserved)
    #   a3 = W
    #   a4 = scratch_end
    #   a5 = trees_base
    #   a6 = trees_cursor
    #   t0 = grid_cursor
    #   t1 = r
    #   t2 = c
    #   t4 = H (preserved)
    mv      a3, t3              # a3 = W
    addi    a5, t2, 3
    andi    a5, a5, -4          # a5 = trees_base (4-byte aligned)
    mv      a6, a5              # a6 = trees_cursor
    mv      t0, a2              # t0 = grid_cursor
    li      t1, 0               # r = 0

.Lp2_collect_r:
    li      t2, 0               # c = 0
.Lp2_collect_c:
    lbu     t6, 0(t0)
    addi    t0, t0, 1
    beqz    t6, .Lp2_collect_next_c
    addi    t5, a6, 4
    bgtu    t5, a4, .Lp2_zero   # guard against exceeding scratch_len
    sh      t1, 0(a6)           # store r (u16)
    sh      t2, 2(a6)           # store c (u16)
    mv      a6, t5
.Lp2_collect_next_c:
    addi    t2, t2, 1
    bltu    t2, a3, .Lp2_collect_c
    addi    t1, t1, 1
    bltu    t1, t4, .Lp2_collect_r

    # Need at least 4 trees (16 bytes) to form a square.
    sub     t0, a6, a5
    li      t1, 16
    bltu    t0, t1, .Lp2_zero

    # Phase 3: Enumerate pairs (P0, P1) of trees with r1 >= r0 and c1 > c0.
    #   a0 = count_lo
    #   a1 = count_hi
    #   a2 = grid_base
    #   a3 = W
    #   a4 = H
    #   a5 = trees_end
    #   a6 = p_i (current P0 pointer)
    #   a7 = p_j (current P1 pointer)
    #   t0 = r0
    #   t1 = c0
    #   t2 = r0 + c0 (max valid r1 so that c2 = c0 - (r1 - r0) >= 0)
    mv      a4, t4              # a4 = H
    mv      t0, a5              # temp = trees_base
    mv      a5, a6              # a5 = trees_end
    mv      a6, t0              # a6 = p_i = trees_base
    li      a0, 0
    li      a1, 0

.Lp2_i_loop:
    addi    a7, a6, 4           # p_j = p_i + 4
    bgeu    a7, a5, .Lp2_ret    # no more pairs
    lhu     t0, 0(a6)           # r0
    lhu     t1, 2(a6)           # c0
    add     t2, t0, t1          # t2 = r0 + c0

.Lp2_j_loop:
    lhu     t3, 0(a7)           # r1
    bgtu    t3, t2, .Lp2_next_i # r1 > r0 + c0 => c0 - dr < 0 for all j' >= j
    lhu     t4, 2(a7)           # c1
    sub     t6, t4, t1          # dc = c1 - c0
    blez    t6, .Lp2_next_j     # require dc > 0
    sub     t5, t3, t0          # dr = r1 - r0 (>= 0, and <= c0)
    add     t3, t3, t6          # r3 = r1 + dc (= r0 + dr + dc)
    bgeu    t3, a4, .Lp2_next_j # require r3 < H

    # Check P2 = (r0 + dc, c0 - dr)
    add     s0, t0, t6          # r2 = r0 + dc
    mul     s0, s0, a3          # r2 * W
    sub     s1, t1, t5          # c2 = c0 - dr
    add     s0, s0, s1
    add     s0, s0, a2
    lbu     s0, 0(s0)
    beqz    s0, .Lp2_next_j

    # Check P3 = (r3, c1 - dr)
    mul     s0, t3, a3          # r3 * W
    sub     s1, t4, t5          # c3 = c1 - dr
    add     s0, s0, s1
    add     s0, s0, a2
    lbu     s0, 0(s0)
    beqz    s0, .Lp2_next_j

    # Found a square: 64-bit increment (a1:a0) += 1
    addi    a0, a0, 1
    seqz    s0, a0
    add     a1, a1, s0

.Lp2_next_j:
    addi    a7, a7, 4
    bltu    a7, a5, .Lp2_j_loop

.Lp2_next_i:
    addi    a6, a6, 4
    j       .Lp2_i_loop

.Lp2_zero:
    li      a0, 0
    li      a1, 0

.Lp2_ret:
    lw      s0, 0(sp)
    lw      s1, 4(sp)
    addi    sp, sp, 16
    ret
.size solve_part2, .-solve_part2
