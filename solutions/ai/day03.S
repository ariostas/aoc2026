# Day 03 — Foggy Forest (Agentic-AI RV32IMAC Solution)
#
# Part 1: Given a rectangular grid of trees ('#') and ground ('.'), count the
#         number of axis-aligned squares whose four corners are all trees ('#'),
#         i.e. (r, c), (r, c+d), (r+d, c), (r+d, c+d) for d >= 1.
#         Example input (#.#.# / ..... / #.#.# / ..... / #.#.#) -> 5.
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
# solve_part2: Placeholder until Part 2 is unlocked/provided.
# --------------------------------------------------------------------------
.global solve_part2
.type solve_part2, @function
solve_part2:
    li      a0, 0
    li      a1, 0
    ret
.size solve_part2, .-solve_part2
