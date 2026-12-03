export interface AsmError {
  line: number;
  message: string;
}

export interface SymbolInfo {
  name: string;
  addr: number;
  is_global: boolean;
}

export interface AssembledInstruction {
  addr: number;
  word: number;
  line: number;
  text: string;
}

export interface AssembleResponse {
  ok: boolean;
  errors: AsmError[];
  symbols: SymbolInfo[];
  instructions: AssembledInstruction[];
}

export interface MemWrite {
  addr: number;
  len: number;
}

export type SimStatus = 'Ready' | 'Halted' | 'Breakpoint' | 'Fault';

export interface Snapshot {
  pc: number;
  current_line: number | null;
  regs: number[];
  cycles: number;
  status: SimStatus;
  fault: string | null;
  return_lo: number;
  return_hi: number;
  return_i64_str: string;
  return_u64_str: string;
  last_reg_write: number | null;
  last_mem_write: MemWrite | null;
  can_step_back: boolean;
  input_len: number;
}

export interface MemoryLayout {
  text_base: number;
  input_base: number;
  scratch_base: number;
  scratch_size: number;
  ram_base: number;
  ram_size: number;
  stack_top: number;
}

export type RegFormat = 'hex' | 'dec' | 'signed';
export type MemViewMode = 'hex' | 'words';
