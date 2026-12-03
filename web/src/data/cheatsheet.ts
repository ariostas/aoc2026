export interface CheatItem {
  mnemonic: string;
  syntax: string;
  summary: string;
  snippet: string;
  category:
    | 'ABI & Memory'
    | 'Arithmetic'
    | 'Multiply / Divide'
    | 'Bitwise & Shifts'
    | 'Loads & Stores'
    | 'Branches & Jumps'
    | 'Pseudo-instructions'
    | 'AoC Idioms';
}

export const CHEAT_CATEGORIES: CheatItem['category'][] = [
  'ABI & Memory',
  'Arithmetic',
  'Multiply / Divide',
  'Bitwise & Shifts',
  'Loads & Stores',
  'Branches & Jumps',
  'Pseudo-instructions',
  'AoC Idioms',
];

export const CHEAT_SHEET: CheatItem[] = [
  // ABI & Memory
  {
    category: 'ABI & Memory',
    mnemonic: 'Arguments (a0..a3)',
    syntax: 'a0=input_ptr, a1=input_len, a2=scratch_ptr, a3=scratch_len',
    summary: 'Input is read-only at 0x10100000; scratch is 384 KiB zeroed SRAM at 0x20000000.',
    snippet: '    add     t0, a0, a1          # t0 = input end ptr\n    mv      t1, a0              # t1 = cursor',
  },
  {
    category: 'ABI & Memory',
    mnemonic: 'Return (a0, a1)',
    syntax: 'a0 = low 32 bits, a1 = high 32 bits',
    summary: '64-bit i64 return value. Set a1 = 0 for unsigned 32-bit answers, then execute ret.',
    snippet: '    mv      a0, t2              # low 32 bits\n    li      a1, 0               # high 32 bits\n    ret',
  },
  {
    category: 'ABI & Memory',
    mnemonic: 'Caller vs Callee-saved',
    syntax: 'Scratch: t0-t6, a0-a7 | Preserve: s0-s11, sp, ra',
    summary: 'Use t0-t6 and a4-a7 freely. If you modify s0-s11 or call helpers (ra), save/restore on sp.',
    snippet: '    addi    sp, sp, -16\n    sw      ra, 12(sp)\n    sw      s0, 8(sp)\n    # ... body ...\n    lw      s0, 8(sp)\n    lw      ra, 12(sp)\n    addi    sp, sp, 16\n    ret',
  },

  // Arithmetic
  {
    category: 'Arithmetic',
    mnemonic: 'add / sub',
    syntax: 'add rd, rs1, rs2  |  sub rd, rs1, rs2',
    summary: 'rd = rs1 + rs2  or  rd = rs1 - rs2 (wraps modulo 2^32).',
    snippet: '    add     t0, t1, t2',
  },
  {
    category: 'Arithmetic',
    mnemonic: 'addi',
    syntax: 'addi rd, rs1, imm12',
    summary: 'rd = rs1 + imm12 (signed 12-bit immediate: -2048..2047).',
    snippet: '    addi    t1, t1, 1',
  },
  {
    category: 'Arithmetic',
    mnemonic: 'slt / sltu',
    syntax: 'slt rd, rs1, rs2  |  sltu rd, rs1, rs2',
    summary: 'Set rd = 1 if rs1 < rs2 (signed / unsigned), else 0. Great for 64-bit carry detection!',
    snippet: '    sltu    t5, t2, t1          # carry if wrapped',
  },
  {
    category: 'Arithmetic',
    mnemonic: 'lui',
    syntax: 'lui rd, imm20',
    summary: 'Load upper 20 bits: rd = imm20 << 12. (Usually use `li` instead.)',
    snippet: '    lui     t0, 0x20000',
  },

  // Multiply / Divide
  {
    category: 'Multiply / Divide',
    mnemonic: 'mul / mulhu / mulh',
    syntax: 'mul rd, rs1, rs2  |  mulhu rd, rs1, rs2',
    summary: 'mul = low 32 bits of rs1*rs2; mulhu = upper 32 bits (unsigned); mulh = upper 32 bits (signed).',
    snippet: '    mul     t2, t2, t6          # t2 *= 10',
  },
  {
    category: 'Multiply / Divide',
    mnemonic: 'div / divu',
    syntax: 'div rd, rs1, rs2  |  divu rd, rs1, rs2',
    summary: 'Integer division (signed / unsigned). Division by 0 returns -1 (0xFFFFFFFF).',
    snippet: '    divu    t0, t1, t2',
  },
  {
    category: 'Multiply / Divide',
    mnemonic: 'rem / remu',
    syntax: 'rem rd, rs1, rs2  |  remu rd, rs1, rs2',
    summary: 'Integer remainder (signed / unsigned). Remainder by 0 returns rs1.',
    snippet: '    remu    t0, t1, t2',
  },

  // Bitwise & Shifts
  {
    category: 'Bitwise & Shifts',
    mnemonic: 'and / or / xor',
    syntax: 'and rd, rs1, rs2  |  andi rd, rs1, imm12',
    summary: 'Bitwise AND, OR, XOR (register or 12-bit signed immediate).',
    snippet: '    andi    t0, t0, 0xFF',
  },
  {
    category: 'Bitwise & Shifts',
    mnemonic: 'slli / srli / srai',
    syntax: 'slli rd, rs1, shamt  (0..31)',
    summary: 'Shift left logical (* 2^k), shift right logical (unsigned / 2^k), shift right arithmetic (signed).',
    snippet: '    slli    t0, t1, 2           # t0 = t1 * 4',
  },

  // Loads & Stores
  {
    category: 'Loads & Stores',
    mnemonic: 'lbu / lb',
    syntax: 'lbu rd, off(rs1)  |  lb rd, off(rs1)',
    summary: 'Load 1 byte from memory: lbu zero-extends (use for ASCII!), lb sign-extends.',
    snippet: '    lbu     a4, 0(t1)',
  },
  {
    category: 'Loads & Stores',
    mnemonic: 'lhu / lh / lw',
    syntax: 'lhu rd, off(rs1)  |  lw rd, off(rs1)',
    summary: 'Load 16-bit halfword (unsigned/signed) or 32-bit word from rs1 + off.',
    snippet: '    lw      t4, 0(a2)',
  },
  {
    category: 'Loads & Stores',
    mnemonic: 'sb / sh / sw',
    syntax: 'sb rs2, off(rs1)  |  sw rs2, off(rs1)',
    summary: 'Store 1 byte, 2 bytes, or 4 bytes from rs2 into SRAM at rs1 + off.',
    snippet: '    sw      t4, 0(a2)',
  },

  // Branches & Jumps
  {
    category: 'Branches & Jumps',
    mnemonic: 'beq / bne',
    syntax: 'beq rs1, rs2, label  |  bne rs1, rs2, label',
    summary: 'Branch to label if rs1 == rs2 or rs1 != rs2.',
    snippet: '    beq     a4, t5, .Lmatch',
  },
  {
    category: 'Branches & Jumps',
    mnemonic: 'blt / bge / bltu / bgeu',
    syntax: 'bgeu rs1, rs2, label',
    summary: 'Signed (blt/bge) or unsigned (bltu/bgeu) comparison branch. Use bgeu/bltu for pointers!',
    snippet: '    bgeu    t1, t0, .Ldone',
  },
  {
    category: 'Branches & Jumps',
    mnemonic: 'beqz / bnez / bgtz / blez',
    syntax: 'beqz rs1, label  |  bnez rs1, label',
    summary: 'Branch comparing rs1 against zero.',
    snippet: '    beqz    t3, .Ldone',
  },
  {
    category: 'Branches & Jumps',
    mnemonic: 'j / call / ret',
    syntax: 'j label  |  call fn  |  ret',
    summary: 'Unconditional jump, function call (sets ra), and return (jumps to ra).',
    snippet: '    j       .Lloop',
  },

  // Pseudo-instructions
  {
    category: 'Pseudo-instructions',
    mnemonic: 'li',
    syntax: 'li rd, imm32',
    summary: 'Load any 32-bit immediate (expands to addi or lui+addi automatically).',
    snippet: '    li      t6, 10',
  },
  {
    category: 'Pseudo-instructions',
    mnemonic: 'mv / neg / not',
    syntax: 'mv rd, rs  |  neg rd, rs  |  not rd, rs',
    summary: 'Copy register, two\'s complement negate, or bitwise invert.',
    snippet: '    mv      t1, a0',
  },
  {
    category: 'Pseudo-instructions',
    mnemonic: 'seqz / snez',
    syntax: 'seqz rd, rs  |  snez rd, rs',
    summary: 'Set rd = 1 if rs == 0 (or rs != 0), else 0.',
    snippet: '    seqz    t0, t1',
  },

  // AoC Idioms
  {
    category: 'AoC Idioms',
    mnemonic: '64-bit Add (hi:lo += val)',
    syntax: '(t3:t2) += t4',
    summary: 'Unsigned 64-bit accumulation in RV32 using sltu for carry propagation.',
    snippet: '    add     a6, t2, t4\n    sltu    a7, a6, t2          # carry = (new_lo < old_lo)\n    mv      t2, a6\n    add     t3, t3, a7',
  },
  {
    category: 'AoC Idioms',
    mnemonic: 'ASCII Digit Check',
    syntax: "0 <= ch - '0' < 10",
    summary: 'Single unsigned branch checks if byte a4 is an ASCII digit 0..9.',
    snippet: '    addi    a5, a4, -48         # a5 = ch - \'0\'\n    li      t6, 10\n    bgeu    a5, t6, .Lnot_digit # unsigned >= 10 -> not digit',
  },
  {
    category: 'AoC Idioms',
    mnemonic: '64-bit Multiply (u32 × u32)',
    syntax: '(a1:a0) = t0 * t1',
    summary: 'Full 64-bit unsigned product of two 32-bit registers.',
    snippet: '    mul     a0, t0, t1          # low 32 bits\n    mulhu   a1, t0, t1          # high 32 bits',
  },
];
