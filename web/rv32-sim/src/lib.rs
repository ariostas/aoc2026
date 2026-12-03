pub mod asm;
pub mod sim;

use asm::{AsmError, AssembledInstruction, INPUT_BASE, RAM_BASE, RAM_SIZE, SCRATCH_BASE, SCRATCH_SIZE, STACK_TOP, TEXT_BASE, assemble};
use serde::Serialize;
use sim::{MemWrite, SimStatus, Simulator};
use std::collections::HashSet;
use wasm_bindgen::prelude::*;

#[derive(Serialize)]
struct AssembleResponse {
    ok: bool,
    errors: Vec<AsmError>,
    symbols: Vec<SymbolInfo>,
    instructions: Vec<AssembledInstruction>,
}

#[derive(Serialize)]
struct SymbolInfo {
    name: String,
    addr: u32,
    is_global: bool,
}

#[derive(Serialize)]
struct Snapshot {
    pc: u32,
    current_line: Option<usize>,
    regs: Vec<u32>,
    cycles: u64,
    status: SimStatus,
    fault: Option<String>,
    return_lo: u32,
    return_hi: u32,
    return_i64_str: String,
    return_u64_str: String,
    last_reg_write: Option<u8>,
    last_mem_write: Option<MemWrite>,
    can_step_back: bool,
    input_len: usize,
}

#[derive(Serialize)]
struct MemoryLayout {
    text_base: u32,
    input_base: u32,
    scratch_base: u32,
    scratch_size: u32,
    ram_base: u32,
    ram_size: u32,
    stack_top: u32,
}

#[wasm_bindgen]
pub struct Rv32Workbench {
    sim: Option<Simulator>,
    breakpoints: HashSet<usize>,
}

#[wasm_bindgen]
impl Rv32Workbench {
    #[wasm_bindgen(constructor)]
    pub fn new() -> Self {
        Self {
            sim: None,
            breakpoints: HashSet::new(),
        }
    }

    pub fn memory_layout(&self) -> JsValue {
        serde_wasm_bindgen::to_value(&MemoryLayout {
            text_base: TEXT_BASE,
            input_base: INPUT_BASE,
            scratch_base: SCRATCH_BASE,
            scratch_size: SCRATCH_SIZE,
            ram_base: RAM_BASE,
            ram_size: RAM_SIZE,
            stack_top: STACK_TOP,
        })
        .unwrap()
    }

    pub fn assemble_and_load(&mut self, source: &str, input: &str, entry: &str) -> JsValue {
        match assemble(source) {
            Ok(program) => {
                let mut symbols: Vec<SymbolInfo> = program
                    .symbols
                    .iter()
                    .map(|(name, &addr)| SymbolInfo {
                        is_global: program.globals.contains(name),
                        name: name.clone(),
                        addr,
                    })
                    .collect();
                symbols.sort_by_key(|s| s.addr);
                let instructions = program.instructions.clone();

                let entry_name = if program.symbols.contains_key(entry) {
                    entry.to_string()
                } else if program.symbols.contains_key("solve_part1") {
                    "solve_part1".to_string()
                } else {
                    symbols
                        .first()
                        .map(|s| s.name.clone())
                        .unwrap_or_default()
                };

                match Simulator::new(program, input.as_bytes().to_vec(), &entry_name) {
                    Ok(sim) => {
                        self.sim = Some(sim);
                        serde_wasm_bindgen::to_value(&AssembleResponse {
                            ok: true,
                            errors: vec![],
                            symbols,
                            instructions,
                        })
                        .unwrap()
                    }
                    Err(msg) => {
                        self.sim = None;
                        serde_wasm_bindgen::to_value(&AssembleResponse {
                            ok: false,
                            errors: vec![AsmError { line: 1, message: msg }],
                            symbols: vec![],
                            instructions: vec![],
                        })
                        .unwrap()
                    }
                }
            }
            Err(errors) => {
                self.sim = None;
                serde_wasm_bindgen::to_value(&AssembleResponse {
                    ok: false,
                    errors,
                    symbols: vec![],
                    instructions: vec![],
                })
                .unwrap()
            }
        }
    }

    pub fn set_entry(&mut self, symbol: &str) -> bool {
        if let Some(sim) = &mut self.sim {
            sim.set_entry(symbol).is_ok()
        } else {
            false
        }
    }

    pub fn set_input(&mut self, input: &str) {
        if let Some(sim) = &mut self.sim {
            sim.set_input(input.as_bytes().to_vec());
        }
    }

    pub fn set_breakpoints(&mut self, lines: &[u32]) {
        self.breakpoints.clear();
        for &l in lines {
            self.breakpoints.insert(l as usize);
        }
    }

    pub fn reset(&mut self) {
        if let Some(sim) = &mut self.sim {
            let entry = sim.entry_addr;
            sim.reset(entry);
        }
    }

    pub fn step(&mut self) -> JsValue {
        if let Some(sim) = &mut self.sim {
            sim.step(true);
        }
        self.snapshot()
    }

    pub fn step_back(&mut self) -> JsValue {
        if let Some(sim) = &mut self.sim {
            sim.step_back();
        }
        self.snapshot()
    }

    pub fn run_steps(&mut self, max_steps: u32) -> JsValue {
        if let Some(sim) = &mut self.sim {
            sim.run_steps(max_steps, &self.breakpoints);
        }
        self.snapshot()
    }

    pub fn snapshot(&self) -> JsValue {
        if let Some(sim) = &self.sim {
            let val_i64 = sim.return_value_i64();
            let snap = Snapshot {
                pc: sim.pc,
                current_line: sim.current_line(),
                regs: sim.regs.to_vec(),
                cycles: sim.cycles,
                status: sim.status.clone(),
                fault: sim.fault_msg.clone(),
                return_lo: sim.regs[10],
                return_hi: sim.regs[11],
                return_i64_str: val_i64.to_string(),
                return_u64_str: (val_i64 as u64).to_string(),
                last_reg_write: sim.last_reg_write,
                last_mem_write: sim.last_mem_write.clone(),
                can_step_back: sim.can_step_back(),
                input_len: sim.input.len(),
            };
            serde_wasm_bindgen::to_value(&snap).unwrap()
        } else {
            JsValue::NULL
        }
    }

    pub fn read_memory(&self, addr: u32, len: usize) -> Vec<u8> {
        if let Some(sim) = &self.sim {
            sim.read_slice(addr, len)
        } else {
            vec![]
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    fn run_solution(asm_src: &str, input: &str, entry: &str) -> i64 {
        let prog = assemble(asm_src).expect("assembly should succeed");
        let mut sim = Simulator::new(prog, input.as_bytes().to_vec(), entry).unwrap();
        let bp = HashSet::new();
        let status = sim.run_steps(50_000_000, &bp);
        assert_eq!(
            status,
            SimStatus::Halted,
            "expected Halted for {entry}, got {status:?} (fault={:?})",
            sim.fault_msg
        );
        sim.return_value_i64()
    }

    #[test]
    fn test_day00() {
        let src = include_str!("../../../solutions/ai/day00.S");
        let inp = include_str!("../../../inputs/day00_example.txt");
        assert_eq!(run_solution(src, inp, "solve_part1"), 202);
        assert_eq!(run_solution(src, inp, "solve_part2"), 100);
    }

    #[test]
    fn test_day01() {
        let src = include_str!("../../../solutions/ai/day01.S");
        let inp = include_str!("../../../inputs/day01_example.txt");
        assert_eq!(run_solution(src, inp, "solve_part1"), 186276);
        assert_eq!(run_solution(src, inp, "solve_part2"), 193050);
    }

    #[test]
    fn test_day02() {
        let src = include_str!("../../../solutions/ai/day02.S");
        let inp = include_str!("../../../inputs/day02_example.txt");
        assert_eq!(run_solution(src, inp, "solve_part1"), 16);
        assert_eq!(run_solution(src, inp, "solve_part2"), 25);
    }

    #[test]
    fn test_day03() {
        let src = include_str!("../../../solutions/ai/day03.S");
        let inp = include_str!("../../../inputs/day03_example.txt");
        assert_eq!(run_solution(src, inp, "solve_part1"), 5);
        assert_eq!(run_solution(src, inp, "solve_part2"), 6);
    }

    #[test]
    fn test_step_back() {
        let src = include_str!("../../../solutions/ai/day00.S");
        let inp = include_str!("../../../inputs/day00_example.txt");
        let prog = assemble(src).unwrap();
        let mut sim = Simulator::new(prog, inp.as_bytes().to_vec(), "solve_part1").unwrap();
        let pc0 = sim.pc;
        let regs0 = sim.regs;
        sim.step(true);
        sim.step(true);
        assert_ne!(sim.pc, pc0);
        assert!(sim.step_back());
        assert!(sim.step_back());
        assert_eq!(sim.pc, pc0);
        assert_eq!(sim.regs, regs0);
    }
}
