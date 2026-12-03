use crate::asm::{
    HALT_ADDR, INPUT_BASE, Program, RAM_BASE, RAM_SIZE, SCRATCH_BASE, SCRATCH_SIZE, STACK_TOP,
    TEXT_BASE,
};
use serde::Serialize;
use std::collections::{HashSet, VecDeque};

const MAX_UNDO: usize = 10_000;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub enum SimStatus {
    Ready,
    Halted,
    Breakpoint,
    Fault,
}

#[derive(Debug, Clone, Serialize)]
pub struct MemWrite {
    pub addr: u32,
    pub len: u8,
}

#[derive(Debug, Clone)]
struct UndoEntry {
    prev_pc: u32,
    reg_write: Option<(u8, u32)>,
    mem_write: Option<(u32, u8, [u8; 4])>,
    prev_last_reg: Option<u8>,
    prev_last_mem: Option<MemWrite>,
}

pub struct Simulator {
    pub program: Program,
    pub input: Vec<u8>,
    pub ram: Vec<u8>,
    pub regs: [u32; 32],
    pub pc: u32,
    pub entry_addr: u32,
    pub cycles: u64,
    pub status: SimStatus,
    pub fault_msg: Option<String>,
    pub last_reg_write: Option<u8>,
    pub last_mem_write: Option<MemWrite>,
    undo: VecDeque<UndoEntry>,
}

impl Simulator {
    pub fn new(program: Program, input: Vec<u8>, entry_symbol: &str) -> Result<Self, String> {
        let entry_addr = if let Some(&addr) = program.symbols.get(entry_symbol) {
            addr
        } else if let Some(first) = program.instructions.first() {
            first.addr
        } else {
            return Err(format!("entry symbol '{entry_symbol}' not found and program is empty"));
        };

        let mut sim = Self {
            program,
            input,
            ram: vec![0u8; RAM_SIZE as usize],
            regs: [0u32; 32],
            pc: entry_addr,
            entry_addr,
            cycles: 0,
            status: SimStatus::Ready,
            fault_msg: None,
            last_reg_write: None,
            last_mem_write: None,
            undo: VecDeque::with_capacity(1024),
        };
        sim.reset(entry_addr);
        Ok(sim)
    }

    pub fn reset(&mut self, entry_addr: u32) {
        self.entry_addr = entry_addr;
        self.ram.fill(0);
        self.regs = [0u32; 32];
        self.regs[1] = HALT_ADDR; // ra -> sentinel halt address
        self.regs[2] = STACK_TOP; // sp -> top of 512 KiB SRAM
        self.regs[10] = INPUT_BASE; // a0 = input_ptr
        self.regs[11] = self.input.len() as u32; // a1 = input_len
        self.regs[12] = SCRATCH_BASE; // a2 = scratch_ptr
        self.regs[13] = SCRATCH_SIZE; // a3 = scratch_len
        self.pc = entry_addr;
        self.cycles = 0;
        self.status = SimStatus::Ready;
        self.fault_msg = None;
        self.last_reg_write = None;
        self.last_mem_write = None;
        self.undo.clear();
    }

    pub fn set_entry(&mut self, symbol: &str) -> Result<(), String> {
        let addr = *self
            .program
            .symbols
            .get(symbol)
            .ok_or_else(|| format!("symbol '{symbol}' not found"))?;
        self.reset(addr);
        Ok(())
    }

    pub fn set_input(&mut self, input: Vec<u8>) {
        self.input = input;
        let entry = self.entry_addr;
        self.reset(entry);
    }

    pub fn current_line(&self) -> Option<usize> {
        self.program.addr_to_line.get(&self.pc).copied()
    }

    pub fn return_value_i64(&self) -> i64 {
        let lo = self.regs[10] as u64;
        let hi = self.regs[11] as u64;
        ((hi << 32) | lo) as i64
    }

    pub fn can_step_back(&self) -> bool {
        !self.undo.is_empty()
    }

    pub fn read_u8(&self, addr: u32) -> Result<u8, String> {
        if addr >= RAM_BASE && addr < RAM_BASE + RAM_SIZE {
            return Ok(self.ram[(addr - RAM_BASE) as usize]);
        }
        if addr >= INPUT_BASE && (addr - INPUT_BASE) < self.input.len() as u32 {
            return Ok(self.input[(addr - INPUT_BASE) as usize]);
        }
        if addr >= TEXT_BASE && (addr - TEXT_BASE) < self.program.code.len() as u32 {
            return Ok(self.program.code[(addr - TEXT_BASE) as usize]);
        }
        Err(format!("load fault: address 0x{addr:08x} is out of bounds"))
    }

    pub fn read_u16(&self, addr: u32) -> Result<u16, String> {
        let b0 = self.read_u8(addr)?;
        let b1 = self.read_u8(addr.wrapping_add(1))?;
        Ok(u16::from_le_bytes([b0, b1]))
    }

    pub fn read_u32(&self, addr: u32) -> Result<u32, String> {
        if addr >= RAM_BASE && addr + 4 <= RAM_BASE + RAM_SIZE {
            let off = (addr - RAM_BASE) as usize;
            return Ok(u32::from_le_bytes([
                self.ram[off],
                self.ram[off + 1],
                self.ram[off + 2],
                self.ram[off + 3],
            ]));
        }
        let b0 = self.read_u8(addr)?;
        let b1 = self.read_u8(addr.wrapping_add(1))?;
        let b2 = self.read_u8(addr.wrapping_add(2))?;
        let b3 = self.read_u8(addr.wrapping_add(3))?;
        Ok(u32::from_le_bytes([b0, b1, b2, b3]))
    }

    pub fn read_slice(&self, addr: u32, len: usize) -> Vec<u8> {
        let mut out = vec![0u8; len];
        for (i, slot) in out.iter_mut().enumerate() {
            if let Ok(b) = self.read_u8(addr.wrapping_add(i as u32)) {
                *slot = b;
            }
        }
        out
    }

    fn write_bytes(&mut self, addr: u32, bytes: &[u8]) -> Result<[u8; 4], String> {
        if addr < RAM_BASE || (addr as u64 + bytes.len() as u64) > (RAM_BASE as u64 + RAM_SIZE as u64)
        {
            return Err(format!(
                "store fault: address 0x{addr:08x} is not writable SRAM (0x20000000..0x20080000)"
            ));
        }
        let off = (addr - RAM_BASE) as usize;
        let mut old = [0u8; 4];
        for (i, &b) in bytes.iter().enumerate() {
            old[i] = self.ram[off + i];
            self.ram[off + i] = b;
        }
        Ok(old)
    }

    fn fetch(&self, pc: u32) -> Result<u32, String> {
        if pc % 4 != 0 {
            return Err(format!("misaligned instruction fetch at 0x{pc:08x}"));
        }
        if pc < TEXT_BASE || (pc - TEXT_BASE) + 4 > self.program.code.len() as u32 {
            return Err(format!("instruction fetch out of bounds at 0x{pc:08x}"));
        }
        let off = (pc - TEXT_BASE) as usize;
        Ok(u32::from_le_bytes([
            self.program.code[off],
            self.program.code[off + 1],
            self.program.code[off + 2],
            self.program.code[off + 3],
        ]))
    }

    pub fn step(&mut self, record_undo: bool) -> SimStatus {
        if self.status == SimStatus::Halted || self.status == SimStatus::Fault {
            return self.status.clone();
        }
        if self.pc == HALT_ADDR {
            self.status = SimStatus::Halted;
            return self.status.clone();
        }

        let word = match self.fetch(self.pc) {
            Ok(w) => w,
            Err(e) => {
                self.status = SimStatus::Fault;
                self.fault_msg = Some(e);
                return self.status.clone();
            }
        };

        let prev_pc = self.pc;
        let prev_last_reg = self.last_reg_write;
        let prev_last_mem = self.last_mem_write.clone();

        let opcode = word & 0x7F;
        let rd = ((word >> 7) & 0x1F) as u8;
        let funct3 = (word >> 12) & 0x7;
        let rs1 = ((word >> 15) & 0x1F) as u8;
        let rs2 = ((word >> 20) & 0x1F) as u8;
        let funct7 = (word >> 25) & 0x7F;

        let mut next_pc = self.pc.wrapping_add(4);
        let mut reg_write: Option<(u8, u32)> = None;
        let mut mem_write: Option<(u32, u8, [u8; 4])> = None;
        let mut fault: Option<String> = None;

        let mut set_reg = |regs: &mut [u32; 32], r: u8, val: u32| {
            if r != 0 {
                reg_write = Some((r, regs[r as usize]));
                regs[r as usize] = val;
            }
        };

        match opcode {
            // LUI
            0x37 => {
                let imm = word & 0xFFFF_F000;
                set_reg(&mut self.regs, rd, imm);
            }
            // AUIPC
            0x17 => {
                let imm = word & 0xFFFF_F000;
                set_reg(&mut self.regs, rd, self.pc.wrapping_add(imm));
            }
            // JAL
            0x6F => {
                let imm20 = ((word >> 31) & 1) << 20;
                let imm10_1 = ((word >> 21) & 0x3FF) << 1;
                let imm11 = ((word >> 20) & 1) << 11;
                let imm19_12 = ((word >> 12) & 0xFF) << 12;
                let imm = (((imm20 | imm19_12 | imm11 | imm10_1) as i32) << 11) >> 11;
                set_reg(&mut self.regs, rd, next_pc);
                next_pc = self.pc.wrapping_add(imm as u32);
            }
            // JALR
            0x67 => {
                let imm = ((word as i32) >> 20) as u32;
                let target = self.regs[rs1 as usize].wrapping_add(imm) & !1;
                set_reg(&mut self.regs, rd, next_pc);
                next_pc = target;
            }
            // BRANCH
            0x63 => {
                let b12 = ((word >> 31) & 1) << 12;
                let b10_5 = ((word >> 25) & 0x3F) << 5;
                let b4_1 = ((word >> 8) & 0xF) << 1;
                let b11 = ((word >> 7) & 1) << 11;
                let imm = (((b12 | b11 | b10_5 | b4_1) as i32) << 19) >> 19;
                let a = self.regs[rs1 as usize];
                let b = self.regs[rs2 as usize];
                let take = match funct3 {
                    0x0 => a == b,
                    0x1 => a != b,
                    0x4 => (a as i32) < (b as i32),
                    0x5 => (a as i32) >= (b as i32),
                    0x6 => a < b,
                    0x7 => a >= b,
                    _ => {
                        fault = Some(format!("illegal branch funct3={funct3}"));
                        false
                    }
                };
                if take {
                    next_pc = self.pc.wrapping_add(imm as u32);
                }
            }
            // LOAD
            0x03 => {
                let imm = ((word as i32) >> 20) as u32;
                let addr = self.regs[rs1 as usize].wrapping_add(imm);
                let val = match funct3 {
                    0x0 => self.read_u8(addr).map(|v| (v as i8) as i32 as u32),
                    0x1 => self.read_u16(addr).map(|v| (v as i16) as i32 as u32),
                    0x2 => self.read_u32(addr),
                    0x4 => self.read_u8(addr).map(|v| v as u32),
                    0x5 => self.read_u16(addr).map(|v| v as u32),
                    _ => Err(format!("illegal load funct3={funct3}")),
                };
                match val {
                    Ok(v) => set_reg(&mut self.regs, rd, v),
                    Err(e) => fault = Some(e),
                }
            }
            // STORE
            0x23 => {
                let imm11_5 = (word >> 25) & 0x7F;
                let imm4_0 = (word >> 7) & 0x1F;
                let imm = ((((imm11_5 << 5) | imm4_0) as i32) << 20) >> 20;
                let addr = self.regs[rs1 as usize].wrapping_add(imm as u32);
                let val = self.regs[rs2 as usize];
                let res = match funct3 {
                    0x0 => self.write_bytes(addr, &[val as u8]).map(|old| (1u8, old)),
                    0x1 => self
                        .write_bytes(addr, &(val as u16).to_le_bytes())
                        .map(|old| (2u8, old)),
                    0x2 => self
                        .write_bytes(addr, &val.to_le_bytes())
                        .map(|old| (4u8, old)),
                    _ => Err(format!("illegal store funct3={funct3}")),
                };
                match res {
                    Ok((len, old)) => mem_write = Some((addr, len, old)),
                    Err(e) => fault = Some(e),
                }
            }
            // OP-IMM
            0x13 => {
                let imm = (word as i32) >> 20;
                let a = self.regs[rs1 as usize];
                let shamt = rs2 as u32;
                let val = match funct3 {
                    0x0 => a.wrapping_add(imm as u32),
                    0x1 => a.wrapping_shl(shamt),
                    0x2 => ((a as i32) < imm) as u32,
                    0x3 => (a < (imm as u32)) as u32,
                    0x4 => a ^ (imm as u32),
                    0x5 => {
                        if funct7 == 0x20 {
                            ((a as i32) >> shamt) as u32
                        } else {
                            a >> shamt
                        }
                    }
                    0x6 => a | (imm as u32),
                    0x7 => a & (imm as u32),
                    _ => unreachable!(),
                };
                set_reg(&mut self.regs, rd, val);
            }
            // OP (RV32I + RV32M)
            0x33 => {
                let a = self.regs[rs1 as usize];
                let b = self.regs[rs2 as usize];
                let val = if funct7 == 0x01 {
                    // RV32M
                    match funct3 {
                        0x0 => a.wrapping_mul(b),
                        0x1 => (((a as i32 as i64) * (b as i32 as i64)) >> 32) as u32,
                        0x2 => (((a as i32 as i64) * (b as u64 as i64)) >> 32) as u32,
                        0x3 => (((a as u64) * (b as u64)) >> 32) as u32,
                        0x4 => {
                            let sa = a as i32;
                            let sb = b as i32;
                            if sb == 0 {
                                u32::MAX
                            } else if sa == i32::MIN && sb == -1 {
                                i32::MIN as u32
                            } else {
                                sa.wrapping_div(sb) as u32
                            }
                        }
                        0x5 => {
                            if b == 0 {
                                u32::MAX
                            } else {
                                a / b
                            }
                        }
                        0x6 => {
                            let sa = a as i32;
                            let sb = b as i32;
                            if sb == 0 {
                                a
                            } else if sa == i32::MIN && sb == -1 {
                                0
                            } else {
                                sa.wrapping_rem(sb) as u32
                            }
                        }
                        0x7 => {
                            if b == 0 {
                                a
                            } else {
                                a % b
                            }
                        }
                        _ => unreachable!(),
                    }
                } else {
                    match (funct3, funct7) {
                        (0x0, 0x00) => a.wrapping_add(b),
                        (0x0, 0x20) => a.wrapping_sub(b),
                        (0x1, 0x00) => a.wrapping_shl(b & 31),
                        (0x2, 0x00) => ((a as i32) < (b as i32)) as u32,
                        (0x3, 0x00) => (a < b) as u32,
                        (0x4, 0x00) => a ^ b,
                        (0x5, 0x00) => a.wrapping_shr(b & 31),
                        (0x5, 0x20) => ((a as i32).wrapping_shr(b & 31)) as u32,
                        (0x6, 0x00) => a | b,
                        (0x7, 0x00) => a & b,
                        _ => {
                            fault = Some(format!(
                                "illegal R-type funct3={funct3} funct7=0x{funct7:02x}"
                            ));
                            0
                        }
                    }
                };
                if fault.is_none() {
                    set_reg(&mut self.regs, rd, val);
                }
            }
            // FENCE
            0x0F => {}
            // SYSTEM (ecall / ebreak)
            0x73 => {
                if word == 0x0010_0073 {
                    self.pc = next_pc;
                    self.cycles += 1;
                    self.status = SimStatus::Breakpoint;
                    return self.status.clone();
                } else {
                    self.status = SimStatus::Halted;
                    return self.status.clone();
                }
            }
            _ => {
                fault = Some(format!(
                    "illegal instruction 0x{word:08x} at 0x{:08x}",
                    self.pc
                ));
            }
        }

        if let Some(msg) = fault {
            self.status = SimStatus::Fault;
            self.fault_msg = Some(msg);
            return self.status.clone();
        }

        self.pc = next_pc;
        self.cycles += 1;
        self.last_reg_write = reg_write.map(|(r, _)| r);
        self.last_mem_write = mem_write.map(|(addr, len, _)| MemWrite { addr, len });

        if record_undo {
            if self.undo.len() >= MAX_UNDO {
                self.undo.pop_front();
            }
            self.undo.push_back(UndoEntry {
                prev_pc,
                reg_write,
                mem_write,
                prev_last_reg,
                prev_last_mem,
            });
        }

        if self.pc == HALT_ADDR {
            self.status = SimStatus::Halted;
        } else {
            self.status = SimStatus::Ready;
        }
        self.status.clone()
    }

    pub fn step_back(&mut self) -> bool {
        let Some(entry) = self.undo.pop_back() else {
            return false;
        };
        if let Some((r, old_val)) = entry.reg_write {
            self.regs[r as usize] = old_val;
        }
        if let Some((addr, len, old_bytes)) = entry.mem_write {
            let off = (addr - RAM_BASE) as usize;
            for i in 0..len as usize {
                self.ram[off + i] = old_bytes[i];
            }
        }
        self.pc = entry.prev_pc;
        self.cycles = self.cycles.saturating_sub(1);
        self.last_reg_write = entry.prev_last_reg;
        self.last_mem_write = entry.prev_last_mem;
        self.status = SimStatus::Ready;
        self.fault_msg = None;
        true
    }

    pub fn run_steps(&mut self, max_steps: u32, breakpoint_lines: &HashSet<usize>) -> SimStatus {
        let record_undo = max_steps <= 1000;
        if !record_undo {
            self.undo.clear();
        }
        if self.status == SimStatus::Breakpoint {
            self.status = SimStatus::Ready;
        }
        for _ in 0..max_steps {
            let st = self.step(record_undo);
            if st != SimStatus::Ready {
                return st;
            }
            if !breakpoint_lines.is_empty() {
                if let Some(line) = self.current_line() {
                    if breakpoint_lines.contains(&line) {
                        self.status = SimStatus::Breakpoint;
                        return self.status.clone();
                    }
                }
            }
        }
        self.status.clone()
    }
}
