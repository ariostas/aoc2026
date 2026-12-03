use serde::Serialize;
use std::collections::HashMap;

pub const TEXT_BASE: u32 = 0x1000_0000;
pub const INPUT_BASE: u32 = 0x1010_0000;
pub const SCRATCH_BASE: u32 = 0x2000_0000;
pub const SCRATCH_SIZE: u32 = 384 * 1024;
pub const RAM_BASE: u32 = 0x2000_0000;
pub const RAM_SIZE: u32 = 512 * 1024;
pub const STACK_TOP: u32 = RAM_BASE + RAM_SIZE;
pub const HALT_ADDR: u32 = 0xFFFF_FFFC;

#[derive(Debug, Clone, Serialize)]
pub struct AsmError {
    pub line: usize,
    pub message: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct AssembledInstruction {
    pub addr: u32,
    pub word: u32,
    pub line: usize,
    pub text: String,
}

#[derive(Debug, Clone)]
pub struct Program {
    pub code: Vec<u8>,
    pub instructions: Vec<AssembledInstruction>,
    pub addr_to_line: HashMap<u32, usize>,
    pub line_to_addr: HashMap<usize, u32>,
    pub symbols: HashMap<String, u32>,
    pub globals: Vec<String>,
}

#[derive(Debug, Clone)]
enum Item {
    Insn {
        addr: u32,
        line: usize,
        op: String,
        args: Vec<String>,
        raw_text: String,
    },
    Data {
        addr: u32,
        bytes: Vec<u8>,
    },
}

pub fn reg_name(r: u8) -> &'static str {
    const NAMES: [&str; 32] = [
        "zero", "ra", "sp", "gp", "tp", "t0", "t1", "t2", "s0", "s1", "a0", "a1", "a2", "a3",
        "a4", "a5", "a6", "a7", "s2", "s3", "s4", "s5", "s6", "s7", "s8", "s9", "s10", "s11",
        "t3", "t4", "t5", "t6",
    ];
    NAMES[r as usize & 31]
}

pub fn parse_reg(s: &str) -> Option<u8> {
    let t = s.trim();
    if let Some(rest) = t.strip_prefix('x') {
        if let Ok(n) = rest.parse::<u8>() {
            if n < 32 {
                return Some(n);
            }
        }
    }
    match t {
        "zero" => Some(0),
        "ra" => Some(1),
        "sp" => Some(2),
        "gp" => Some(3),
        "tp" => Some(4),
        "t0" => Some(5),
        "t1" => Some(6),
        "t2" => Some(7),
        "s0" | "fp" => Some(8),
        "s1" => Some(9),
        "a0" => Some(10),
        "a1" => Some(11),
        "a2" => Some(12),
        "a3" => Some(13),
        "a4" => Some(14),
        "a5" => Some(15),
        "a6" => Some(16),
        "a7" => Some(17),
        "s2" => Some(18),
        "s3" => Some(19),
        "s4" => Some(20),
        "s5" => Some(21),
        "s6" => Some(22),
        "s7" => Some(23),
        "s8" => Some(24),
        "s9" => Some(25),
        "s10" => Some(26),
        "s11" => Some(27),
        "t3" => Some(28),
        "t4" => Some(29),
        "t5" => Some(30),
        "t6" => Some(31),
        _ => None,
    }
}

fn strip_comment(line: &str) -> &str {
    let bytes = line.as_bytes();
    let mut in_single = false;
    let mut in_double = false;
    let mut i = 0;
    while i < bytes.len() {
        let b = bytes[i];
        if b == b'\\' && (in_single || in_double) {
            i += 2;
            continue;
        }
        if b == b'\'' && !in_double {
            in_single = !in_single;
        } else if b == b'"' && !in_single {
            in_double = !in_double;
        } else if !in_single && !in_double {
            if b == b'#' {
                return &line[..i];
            }
            if b == b'/' && i + 1 < bytes.len() && bytes[i + 1] == b'/' {
                return &line[..i];
            }
        }
        i += 1;
    }
    line
}

fn split_args(s: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut in_single = false;
    let mut in_double = false;
    let mut paren_depth = 0i32;
    let mut chars = s.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\\' && (in_single || in_double) {
            cur.push(c);
            if let Some(next) = chars.next() {
                cur.push(next);
            }
            continue;
        }
        if c == '\'' && !in_double {
            in_single = !in_single;
            cur.push(c);
        } else if c == '"' && !in_single {
            in_double = !in_double;
            cur.push(c);
        } else if !in_single && !in_double {
            if c == '(' {
                paren_depth += 1;
                cur.push(c);
            } else if c == ')' {
                paren_depth -= 1;
                cur.push(c);
            } else if c == ',' && paren_depth == 0 {
                let t = cur.trim();
                if !t.is_empty() {
                    out.push(t.to_string());
                }
                cur.clear();
            } else {
                cur.push(c);
            }
        } else {
            cur.push(c);
        }
    }
    let t = cur.trim();
    if !t.is_empty() {
        out.push(t.to_string());
    }
    out
}

fn parse_int(s: &str, equs: &HashMap<String, i64>) -> Result<i64, String> {
    let t = s.trim();
    if let Some(&v) = equs.get(t) {
        return Ok(v);
    }
    if t.starts_with('\'') && t.ends_with('\'') && t.len() >= 3 {
        let inner = &t[1..t.len() - 1];
        let ch = match inner {
            "\\n" => '\n',
            "\\r" => '\r',
            "\\t" => '\t',
            "\\0" => '\0',
            "\\\\" => '\\',
            "\\'" => '\'',
            _ => {
                let mut it = inner.chars();
                let c = it.next().ok_or_else(|| format!("invalid char literal: {t}"))?;
                if it.next().is_some() {
                    return Err(format!("invalid char literal: {t}"));
                }
                c
            }
        };
        return Ok(ch as i64);
    }
    let (neg, body) = if let Some(rest) = t.strip_prefix('-') {
        (true, rest.trim())
    } else if let Some(rest) = t.strip_prefix('+') {
        (false, rest.trim())
    } else {
        (false, t)
    };
    let val = if let Some(hex) = body.strip_prefix("0x").or_else(|| body.strip_prefix("0X")) {
        u64::from_str_radix(hex, 16).map_err(|_| format!("invalid hex literal: {t}"))? as i64
    } else if let Some(bin) = body.strip_prefix("0b").or_else(|| body.strip_prefix("0B")) {
        u64::from_str_radix(bin, 2).map_err(|_| format!("invalid binary literal: {t}"))? as i64
    } else {
        body.parse::<i64>()
            .or_else(|_| body.parse::<u64>().map(|u| u as i64))
            .map_err(|_| format!("invalid integer: {t}"))?
    };
    Ok(if neg { val.wrapping_neg() } else { val })
}

fn parse_string_literal(s: &str) -> Result<Vec<u8>, String> {
    let t = s.trim();
    if !t.starts_with('"') || !t.ends_with('"') || t.len() < 2 {
        return Err(format!("expected string literal, got: {t}"));
    }
    let mut bytes = Vec::new();
    let mut chars = t[1..t.len() - 1].chars();
    while let Some(c) = chars.next() {
        if c == '\\' {
            match chars.next() {
                Some('n') => bytes.push(b'\n'),
                Some('r') => bytes.push(b'\r'),
                Some('t') => bytes.push(b'\t'),
                Some('0') => bytes.push(0),
                Some('\\') => bytes.push(b'\\'),
                Some('"') => bytes.push(b'"'),
                Some(other) => bytes.push(other as u8),
                None => return Err("unterminated escape sequence".into()),
            }
        } else {
            let mut buf = [0u8; 4];
            bytes.extend_from_slice(c.encode_utf8(&mut buf).as_bytes());
        }
    }
    Ok(bytes)
}

fn parse_mem_operand(s: &str, equs: &HashMap<String, i64>) -> Result<(i32, u8), String> {
    let t = s.trim();
    let open = t
        .find('(')
        .ok_or_else(|| format!("expected offset(reg), got '{t}'"))?;
    let close = t
        .rfind(')')
        .ok_or_else(|| format!("expected offset(reg), got '{t}'"))?;
    if close <= open {
        return Err(format!("malformed memory operand '{t}'"));
    }
    let off_str = t[..open].trim();
    let reg_str = t[open + 1..close].trim();
    let offset = if off_str.is_empty() {
        0
    } else {
        parse_int(off_str, equs)? as i32
    };
    let rs1 = parse_reg(reg_str).ok_or_else(|| format!("unknown register '{reg_str}'"))?;
    Ok((offset, rs1))
}

fn resolve_target(
    target: &str,
    pc: u32,
    symbols: &HashMap<String, u32>,
    numeric_labels: &HashMap<u32, Vec<u32>>,
    equs: &HashMap<String, i64>,
) -> Result<u32, String> {
    let t = target.trim();
    if let Some(&addr) = symbols.get(t) {
        return Ok(addr);
    }
    if let Some(num_str) = t.strip_suffix('f') {
        if let Ok(n) = num_str.parse::<u32>() {
            if let Some(addrs) = numeric_labels.get(&n) {
                if let Some(&a) = addrs.iter().find(|&&a| a > pc) {
                    return Ok(a);
                }
            }
            return Err(format!("forward local label '{t}' not found"));
        }
    }
    if let Some(num_str) = t.strip_suffix('b') {
        if let Ok(n) = num_str.parse::<u32>() {
            if let Some(addrs) = numeric_labels.get(&n) {
                if let Some(&a) = addrs.iter().rev().find(|&&a| a <= pc) {
                    return Ok(a);
                }
            }
            return Err(format!("backward local label '{t}' not found"));
        }
    }
    if let Ok(v) = parse_int(t, equs) {
        return Ok(v as u32);
    }
    Err(format!("undefined symbol '{t}'"))
}

fn li_instruction_count(imm: i64) -> usize {
    let v = imm as i32;
    if (-2048..=2047).contains(&v) {
        1
    } else {
        let lo = (v << 20) >> 20;
        if lo == 0 { 1 } else { 2 }
    }
}

fn encode_r(opcode: u32, rd: u8, funct3: u32, rs1: u8, rs2: u8, funct7: u32) -> u32 {
    (funct7 << 25)
        | ((rs2 as u32) << 20)
        | ((rs1 as u32) << 15)
        | (funct3 << 12)
        | ((rd as u32) << 7)
        | opcode
}

fn encode_i(opcode: u32, rd: u8, funct3: u32, rs1: u8, imm: i32) -> Result<u32, String> {
    if !(-2048..=2047).contains(&imm) {
        return Err(format!("12-bit signed immediate out of range: {imm}"));
    }
    let uimm = (imm as u32) & 0xFFF;
    Ok((uimm << 20) | ((rs1 as u32) << 15) | (funct3 << 12) | ((rd as u32) << 7) | opcode)
}

fn encode_s(opcode: u32, funct3: u32, rs1: u8, rs2: u8, imm: i32) -> Result<u32, String> {
    if !(-2048..=2047).contains(&imm) {
        return Err(format!("store offset out of 12-bit range: {imm}"));
    }
    let u = (imm as u32) & 0xFFF;
    let imm11_5 = (u >> 5) & 0x7F;
    let imm4_0 = u & 0x1F;
    Ok((imm11_5 << 25)
        | ((rs2 as u32) << 20)
        | ((rs1 as u32) << 15)
        | (funct3 << 12)
        | (imm4_0 << 7)
        | opcode)
}

fn encode_b(funct3: u32, rs1: u8, rs2: u8, offset: i32) -> Result<u32, String> {
    if offset % 2 != 0 || !(-4096..=4094).contains(&offset) {
        return Err(format!("branch target offset out of range: {offset}"));
    }
    let u = offset as u32;
    let bit12 = (u >> 12) & 1;
    let bits10_5 = (u >> 5) & 0x3F;
    let bits4_1 = (u >> 1) & 0xF;
    let bit11 = (u >> 11) & 1;
    Ok((bit12 << 31)
        | (bits10_5 << 25)
        | ((rs2 as u32) << 20)
        | ((rs1 as u32) << 15)
        | (funct3 << 12)
        | (bits4_1 << 8)
        | (bit11 << 7)
        | 0x63)
}

fn encode_u(opcode: u32, rd: u8, imm20: u32) -> u32 {
    ((imm20 & 0xF_FFFF) << 12) | ((rd as u32) << 7) | opcode
}

fn encode_j(rd: u8, offset: i32) -> Result<u32, String> {
    if offset % 2 != 0 || !(-1_048_576..=1_048_574).contains(&offset) {
        return Err(format!("jump target offset out of range: {offset}"));
    }
    let u = offset as u32;
    let bit20 = (u >> 20) & 1;
    let bits10_1 = (u >> 1) & 0x3FF;
    let bit11 = (u >> 11) & 1;
    let bits19_12 = (u >> 12) & 0xFF;
    Ok((bit20 << 31)
        | (bits10_1 << 21)
        | (bit11 << 20)
        | (bits19_12 << 12)
        | ((rd as u32) << 7)
        | 0x6F)
}

fn split_hi_lo(val: i32) -> (u32, i32) {
    let lo = (val << 20) >> 20;
    let hi = ((val.wrapping_sub(lo)) as u32) >> 12;
    (hi, lo)
}

fn req_reg(args: &[String], idx: usize) -> Result<u8, String> {
    let s = args
        .get(idx)
        .ok_or_else(|| format!("missing operand #{}", idx + 1))?;
    parse_reg(s).ok_or_else(|| format!("unknown register '{s}'"))
}

fn req_arg(args: &[String], idx: usize) -> Result<&str, String> {
    args.get(idx)
        .map(|s| s.as_str())
        .ok_or_else(|| format!("missing operand #{}", idx + 1))
}

pub fn assemble(source: &str) -> Result<Program, Vec<AsmError>> {
    let mut errors = Vec::new();
    let mut symbols: HashMap<String, u32> = HashMap::new();
    let mut numeric_labels: HashMap<u32, Vec<u32>> = HashMap::new();
    let mut globals: Vec<String> = Vec::new();
    let mut equs: HashMap<String, i64> = HashMap::new();
    let mut items: Vec<Item> = Vec::new();

    let mut cur_addr: u32 = TEXT_BASE;

    // Pass 1: parse labels, directives, and assign addresses.
    for (idx, raw_line) in source.lines().enumerate() {
        let line_no = idx + 1;
        let mut rest = strip_comment(raw_line).trim();
        if rest.is_empty() {
            continue;
        }

        // Consume one or more labels on this line (e.g. `foo: .Lbar: addi ...`)
        loop {
            let mut found_colon = None;
            let mut in_str = false;
            for (i, c) in rest.char_indices() {
                if c == '"' {
                    in_str = !in_str;
                } else if c == ':' && !in_str {
                    found_colon = Some(i);
                    break;
                } else if c.is_whitespace() && !in_str {
                    break;
                }
            }
            if let Some(ci) = found_colon {
                let label = rest[..ci].trim();
                if let Ok(n) = label.parse::<u32>() {
                    numeric_labels.entry(n).or_default().push(cur_addr);
                } else {
                    symbols.insert(label.to_string(), cur_addr);
                }
                rest = rest[ci + 1..].trim();
                if rest.is_empty() {
                    break;
                }
            } else {
                break;
            }
        }

        if rest.is_empty() {
            continue;
        }

        let (op_raw, args_str) = match rest.find(|c: char| c.is_whitespace()) {
            Some(i) => (&rest[..i], rest[i..].trim()),
            None => (rest, ""),
        };
        let op = op_raw.to_ascii_lowercase();

        // Directives
        if op.starts_with('.') {
            let args = split_args(args_str);
            match op.as_str() {
                ".section" | ".text" | ".rodata" | ".data" | ".type" | ".size" | ".option"
                | ".attribute" => {}
                ".global" | ".globl" => {
                    for a in args {
                        if !globals.contains(&a) {
                            globals.push(a);
                        }
                    }
                }
                ".equ" | ".set" => {
                    if args.len() != 2 {
                        errors.push(AsmError {
                            line: line_no,
                            message: format!("{op} expects 2 arguments"),
                        });
                    } else {
                        match parse_int(&args[1], &equs) {
                            Ok(v) => {
                                equs.insert(args[0].clone(), v);
                            }
                            Err(e) => errors.push(AsmError {
                                line: line_no,
                                message: e,
                            }),
                        }
                    }
                }
                ".align" | ".p2align" => {
                    let p = args
                        .first()
                        .and_then(|s| parse_int(s, &equs).ok())
                        .unwrap_or(2) as u32;
                    let align = 1u32.checked_shl(p).unwrap_or(4).max(1);
                    let rem = cur_addr % align;
                    if rem != 0 {
                        let pad = (align - rem) as usize;
                        items.push(Item::Data {
                            addr: cur_addr,
                            bytes: vec![0; pad],
                        });
                        cur_addr += pad as u32;
                    }
                }
                ".balign" => {
                    let align = args
                        .first()
                        .and_then(|s| parse_int(s, &equs).ok())
                        .unwrap_or(4)
                        .max(1) as u32;
                    let rem = cur_addr % align;
                    if rem != 0 {
                        let pad = (align - rem) as usize;
                        items.push(Item::Data {
                            addr: cur_addr,
                            bytes: vec![0; pad],
                        });
                        cur_addr += pad as u32;
                    }
                }
                ".byte" => {
                    let mut bytes = Vec::new();
                    for a in args {
                        match parse_int(&a, &equs) {
                            Ok(v) => bytes.push(v as u8),
                            Err(e) => errors.push(AsmError {
                                line: line_no,
                                message: e,
                            }),
                        }
                    }
                    let len = bytes.len() as u32;
                    items.push(Item::Data {
                        addr: cur_addr,
                        bytes,
                    });
                    cur_addr += len;
                }
                ".half" | ".short" => {
                    let mut bytes = Vec::new();
                    for a in args {
                        match parse_int(&a, &equs) {
                            Ok(v) => bytes.extend_from_slice(&(v as u16).to_le_bytes()),
                            Err(e) => errors.push(AsmError {
                                line: line_no,
                                message: e,
                            }),
                        }
                    }
                    let len = bytes.len() as u32;
                    items.push(Item::Data {
                        addr: cur_addr,
                        bytes,
                    });
                    cur_addr += len;
                }
                ".word" | ".long" => {
                    let mut bytes = Vec::new();
                    for a in args {
                        match parse_int(&a, &equs) {
                            Ok(v) => bytes.extend_from_slice(&(v as u32).to_le_bytes()),
                            Err(e) => errors.push(AsmError {
                                line: line_no,
                                message: e,
                            }),
                        }
                    }
                    let len = bytes.len() as u32;
                    items.push(Item::Data {
                        addr: cur_addr,
                        bytes,
                    });
                    cur_addr += len;
                }
                ".asciz" | ".string" | ".ascii" => {
                    match parse_string_literal(args_str) {
                        Ok(mut bytes) => {
                            if op != ".ascii" {
                                bytes.push(0);
                            }
                            let len = bytes.len() as u32;
                            items.push(Item::Data {
                                addr: cur_addr,
                                bytes,
                            });
                            cur_addr += len;
                        }
                        Err(e) => errors.push(AsmError {
                            line: line_no,
                            message: e,
                        }),
                    }
                }
                ".zero" | ".space" => {
                    let n = args
                        .first()
                        .and_then(|s| parse_int(s, &equs).ok())
                        .unwrap_or(0)
                        .max(0) as usize;
                    items.push(Item::Data {
                        addr: cur_addr,
                        bytes: vec![0; n],
                    });
                    cur_addr += n as u32;
                }
                _ => {
                    errors.push(AsmError {
                        line: line_no,
                        message: format!("unsupported directive '{op}'"),
                    });
                }
            }
            continue;
        }

        // Ensure instructions are 4-byte aligned
        if cur_addr % 4 != 0 {
            let pad = (4 - (cur_addr % 4)) as usize;
            items.push(Item::Data {
                addr: cur_addr,
                bytes: vec![0; pad],
            });
            cur_addr += pad as u32;
        }

        let args = split_args(args_str);
        let word_count = match op.as_str() {
            "li" => {
                if let Some(imm_s) = args.get(1) {
                    match parse_int(imm_s, &equs) {
                        Ok(v) => li_instruction_count(v),
                        Err(_) => 2,
                    }
                } else {
                    1
                }
            }
            "la" | "call" => 2,
            _ => 1,
        };

        items.push(Item::Insn {
            addr: cur_addr,
            line: line_no,
            op,
            args,
            raw_text: rest.to_string(),
        });
        cur_addr += (word_count * 4) as u32;
    }

    if !errors.is_empty() {
        return Err(errors);
    }

    // Pass 2: encode all instructions and emit flat code image.
    let total_len = (cur_addr - TEXT_BASE) as usize;
    let mut code = vec![0u8; total_len];
    let mut instructions = Vec::new();
    let mut addr_to_line = HashMap::new();
    let mut line_to_addr = HashMap::new();

    for item in items {
        match item {
            Item::Data { addr, bytes } => {
                let off = (addr - TEXT_BASE) as usize;
                code[off..off + bytes.len()].copy_from_slice(&bytes);
            }
            Item::Insn {
                addr,
                line,
                op,
                args,
                raw_text,
            } => {
                match encode_insn(&op, &args, addr, &symbols, &numeric_labels, &equs) {
                    Ok(words) => {
                        line_to_addr.entry(line).or_insert(addr);
                        for (i, w) in words.iter().enumerate() {
                            let ia = addr + (i as u32) * 4;
                            let off = (ia - TEXT_BASE) as usize;
                            code[off..off + 4].copy_from_slice(&w.to_le_bytes());
                            addr_to_line.insert(ia, line);
                            instructions.push(AssembledInstruction {
                                addr: ia,
                                word: *w,
                                line,
                                text: raw_text.clone(),
                            });
                        }
                    }
                    Err(msg) => errors.push(AsmError { line, message: msg }),
                }
            }
        }
    }

    if !errors.is_empty() {
        return Err(errors);
    }

    Ok(Program {
        code,
        instructions,
        addr_to_line,
        line_to_addr,
        symbols,
        globals,
    })
}

fn encode_insn(
    op: &str,
    args: &[String],
    pc: u32,
    symbols: &HashMap<String, u32>,
    numeric_labels: &HashMap<u32, Vec<u32>>,
    equs: &HashMap<String, i64>,
) -> Result<Vec<u32>, String> {
    let w = match op {
        // R-type RV32I
        "add" => encode_r(0x33, req_reg(args, 0)?, 0x0, req_reg(args, 1)?, req_reg(args, 2)?, 0x00),
        "sub" => encode_r(0x33, req_reg(args, 0)?, 0x0, req_reg(args, 1)?, req_reg(args, 2)?, 0x20),
        "sll" => encode_r(0x33, req_reg(args, 0)?, 0x1, req_reg(args, 1)?, req_reg(args, 2)?, 0x00),
        "slt" => encode_r(0x33, req_reg(args, 0)?, 0x2, req_reg(args, 1)?, req_reg(args, 2)?, 0x00),
        "sltu" => encode_r(0x33, req_reg(args, 0)?, 0x3, req_reg(args, 1)?, req_reg(args, 2)?, 0x00),
        "xor" => encode_r(0x33, req_reg(args, 0)?, 0x4, req_reg(args, 1)?, req_reg(args, 2)?, 0x00),
        "srl" => encode_r(0x33, req_reg(args, 0)?, 0x5, req_reg(args, 1)?, req_reg(args, 2)?, 0x00),
        "sra" => encode_r(0x33, req_reg(args, 0)?, 0x5, req_reg(args, 1)?, req_reg(args, 2)?, 0x20),
        "or" => encode_r(0x33, req_reg(args, 0)?, 0x6, req_reg(args, 1)?, req_reg(args, 2)?, 0x00),
        "and" => encode_r(0x33, req_reg(args, 0)?, 0x7, req_reg(args, 1)?, req_reg(args, 2)?, 0x00),

        // R-type RV32M
        "mul" => encode_r(0x33, req_reg(args, 0)?, 0x0, req_reg(args, 1)?, req_reg(args, 2)?, 0x01),
        "mulh" => encode_r(0x33, req_reg(args, 0)?, 0x1, req_reg(args, 1)?, req_reg(args, 2)?, 0x01),
        "mulhsu" => encode_r(0x33, req_reg(args, 0)?, 0x2, req_reg(args, 1)?, req_reg(args, 2)?, 0x01),
        "mulhu" => encode_r(0x33, req_reg(args, 0)?, 0x3, req_reg(args, 1)?, req_reg(args, 2)?, 0x01),
        "div" => encode_r(0x33, req_reg(args, 0)?, 0x4, req_reg(args, 1)?, req_reg(args, 2)?, 0x01),
        "divu" => encode_r(0x33, req_reg(args, 0)?, 0x5, req_reg(args, 1)?, req_reg(args, 2)?, 0x01),
        "rem" => encode_r(0x33, req_reg(args, 0)?, 0x6, req_reg(args, 1)?, req_reg(args, 2)?, 0x01),
        "remu" => encode_r(0x33, req_reg(args, 0)?, 0x7, req_reg(args, 1)?, req_reg(args, 2)?, 0x01),

        // I-type ALU
        "addi" => encode_i(0x13, req_reg(args, 0)?, 0x0, req_reg(args, 1)?, parse_int(req_arg(args, 2)?, equs)? as i32)?,
        "slti" => encode_i(0x13, req_reg(args, 0)?, 0x2, req_reg(args, 1)?, parse_int(req_arg(args, 2)?, equs)? as i32)?,
        "sltiu" => encode_i(0x13, req_reg(args, 0)?, 0x3, req_reg(args, 1)?, parse_int(req_arg(args, 2)?, equs)? as i32)?,
        "xori" => encode_i(0x13, req_reg(args, 0)?, 0x4, req_reg(args, 1)?, parse_int(req_arg(args, 2)?, equs)? as i32)?,
        "ori" => encode_i(0x13, req_reg(args, 0)?, 0x6, req_reg(args, 1)?, parse_int(req_arg(args, 2)?, equs)? as i32)?,
        "andi" => encode_i(0x13, req_reg(args, 0)?, 0x7, req_reg(args, 1)?, parse_int(req_arg(args, 2)?, equs)? as i32)?,
        "slli" => {
            let shamt = parse_int(req_arg(args, 2)?, equs)? as u32;
            if shamt > 31 {
                return Err(format!("shift amount out of range: {shamt}"));
            }
            encode_r(0x13, req_reg(args, 0)?, 0x1, req_reg(args, 1)?, shamt as u8, 0x00)
        }
        "srli" => {
            let shamt = parse_int(req_arg(args, 2)?, equs)? as u32;
            if shamt > 31 {
                return Err(format!("shift amount out of range: {shamt}"));
            }
            encode_r(0x13, req_reg(args, 0)?, 0x5, req_reg(args, 1)?, shamt as u8, 0x00)
        }
        "srai" => {
            let shamt = parse_int(req_arg(args, 2)?, equs)? as u32;
            if shamt > 31 {
                return Err(format!("shift amount out of range: {shamt}"));
            }
            encode_r(0x13, req_reg(args, 0)?, 0x5, req_reg(args, 1)?, shamt as u8, 0x20)
        }

        // Loads
        "lb" | "lh" | "lw" | "lbu" | "lhu" => {
            let funct3 = match op {
                "lb" => 0x0,
                "lh" => 0x1,
                "lw" => 0x2,
                "lbu" => 0x4,
                "lhu" => 0x5,
                _ => unreachable!(),
            };
            let rd = req_reg(args, 0)?;
            let (off, rs1) = parse_mem_operand(req_arg(args, 1)?, equs)?;
            encode_i(0x03, rd, funct3, rs1, off)?
        }

        // Stores
        "sb" | "sh" | "sw" => {
            let funct3 = match op {
                "sb" => 0x0,
                "sh" => 0x1,
                "sw" => 0x2,
                _ => unreachable!(),
            };
            let rs2 = req_reg(args, 0)?;
            let (off, rs1) = parse_mem_operand(req_arg(args, 1)?, equs)?;
            encode_s(0x23, funct3, rs1, rs2, off)?
        }

        // Branches
        "beq" | "bne" | "blt" | "bge" | "bltu" | "bgeu" => {
            let funct3 = match op {
                "beq" => 0x0,
                "bne" => 0x1,
                "blt" => 0x4,
                "bge" => 0x5,
                "bltu" => 0x6,
                "bgeu" => 0x7,
                _ => unreachable!(),
            };
            let rs1 = req_reg(args, 0)?;
            let rs2 = req_reg(args, 1)?;
            let target = resolve_target(req_arg(args, 2)?, pc, symbols, numeric_labels, equs)?;
            encode_b(funct3, rs1, rs2, target.wrapping_sub(pc) as i32)?
        }

        // Branch pseudo-instructions
        "beqz" => {
            let target = resolve_target(req_arg(args, 1)?, pc, symbols, numeric_labels, equs)?;
            encode_b(0x0, req_reg(args, 0)?, 0, target.wrapping_sub(pc) as i32)?
        }
        "bnez" => {
            let target = resolve_target(req_arg(args, 1)?, pc, symbols, numeric_labels, equs)?;
            encode_b(0x1, req_reg(args, 0)?, 0, target.wrapping_sub(pc) as i32)?
        }
        "blez" => {
            let target = resolve_target(req_arg(args, 1)?, pc, symbols, numeric_labels, equs)?;
            encode_b(0x5, 0, req_reg(args, 0)?, target.wrapping_sub(pc) as i32)?
        }
        "bgez" => {
            let target = resolve_target(req_arg(args, 1)?, pc, symbols, numeric_labels, equs)?;
            encode_b(0x5, req_reg(args, 0)?, 0, target.wrapping_sub(pc) as i32)?
        }
        "bltz" => {
            let target = resolve_target(req_arg(args, 1)?, pc, symbols, numeric_labels, equs)?;
            encode_b(0x4, req_reg(args, 0)?, 0, target.wrapping_sub(pc) as i32)?
        }
        "bgtz" => {
            let target = resolve_target(req_arg(args, 1)?, pc, symbols, numeric_labels, equs)?;
            encode_b(0x4, 0, req_reg(args, 0)?, target.wrapping_sub(pc) as i32)?
        }
        "bgt" => {
            let target = resolve_target(req_arg(args, 2)?, pc, symbols, numeric_labels, equs)?;
            encode_b(0x4, req_reg(args, 1)?, req_reg(args, 0)?, target.wrapping_sub(pc) as i32)?
        }
        "ble" => {
            let target = resolve_target(req_arg(args, 2)?, pc, symbols, numeric_labels, equs)?;
            encode_b(0x5, req_reg(args, 1)?, req_reg(args, 0)?, target.wrapping_sub(pc) as i32)?
        }
        "bgtu" => {
            let target = resolve_target(req_arg(args, 2)?, pc, symbols, numeric_labels, equs)?;
            encode_b(0x6, req_reg(args, 1)?, req_reg(args, 0)?, target.wrapping_sub(pc) as i32)?
        }
        "bleu" => {
            let target = resolve_target(req_arg(args, 2)?, pc, symbols, numeric_labels, equs)?;
            encode_b(0x7, req_reg(args, 1)?, req_reg(args, 0)?, target.wrapping_sub(pc) as i32)?
        }

        // U-type
        "lui" => encode_u(0x37, req_reg(args, 0)?, parse_int(req_arg(args, 1)?, equs)? as u32),
        "auipc" => encode_u(0x17, req_reg(args, 0)?, parse_int(req_arg(args, 1)?, equs)? as u32),

        // Jumps
        "jal" => {
            if args.len() == 1 {
                let target = resolve_target(req_arg(args, 0)?, pc, symbols, numeric_labels, equs)?;
                encode_j(1, target.wrapping_sub(pc) as i32)?
            } else {
                let rd = req_reg(args, 0)?;
                let target = resolve_target(req_arg(args, 1)?, pc, symbols, numeric_labels, equs)?;
                encode_j(rd, target.wrapping_sub(pc) as i32)?
            }
        }
        "jalr" => {
            if args.len() == 1 {
                encode_i(0x67, 1, 0x0, req_reg(args, 0)?, 0)?
            } else if args.len() == 2 {
                let rd = req_reg(args, 0)?;
                let (off, rs1) = parse_mem_operand(req_arg(args, 1)?, equs)?;
                encode_i(0x67, rd, 0x0, rs1, off)?
            } else {
                encode_i(
                    0x67,
                    req_reg(args, 0)?,
                    0x0,
                    req_reg(args, 1)?,
                    parse_int(req_arg(args, 2)?, equs)? as i32,
                )?
            }
        }

        // Common pseudo-instructions
        "nop" => encode_i(0x13, 0, 0x0, 0, 0)?,
        "mv" => encode_i(0x13, req_reg(args, 0)?, 0x0, req_reg(args, 1)?, 0)?,
        "not" => encode_i(0x13, req_reg(args, 0)?, 0x4, req_reg(args, 1)?, -1)?,
        "neg" => encode_r(0x33, req_reg(args, 0)?, 0x0, 0, req_reg(args, 1)?, 0x20),
        "seqz" => encode_i(0x13, req_reg(args, 0)?, 0x3, req_reg(args, 1)?, 1)?,
        "snez" => encode_r(0x33, req_reg(args, 0)?, 0x3, 0, req_reg(args, 1)?, 0x00),
        "sltz" => encode_r(0x33, req_reg(args, 0)?, 0x2, req_reg(args, 1)?, 0, 0x00),
        "sgtz" => encode_r(0x33, req_reg(args, 0)?, 0x2, 0, req_reg(args, 1)?, 0x00),
        "j" => {
            let target = resolve_target(req_arg(args, 0)?, pc, symbols, numeric_labels, equs)?;
            encode_j(0, target.wrapping_sub(pc) as i32)?
        }
        "jr" => encode_i(0x67, 0, 0x0, req_reg(args, 0)?, 0)?,
        "ret" => encode_i(0x67, 0, 0x0, 1, 0)?,
        "li" => {
            let rd = req_reg(args, 0)?;
            let imm = parse_int(req_arg(args, 1)?, equs)? as i32;
            if (-2048..=2047).contains(&imm) {
                return Ok(vec![encode_i(0x13, rd, 0x0, 0, imm)?]);
            }
            let (hi, lo) = split_hi_lo(imm);
            if lo == 0 {
                return Ok(vec![encode_u(0x37, rd, hi)]);
            }
            return Ok(vec![
                encode_u(0x37, rd, hi),
                encode_i(0x13, rd, 0x0, rd, lo)?,
            ]);
        }
        "la" => {
            let rd = req_reg(args, 0)?;
            let target = resolve_target(req_arg(args, 1)?, pc, symbols, numeric_labels, equs)?;
            let delta = target.wrapping_sub(pc) as i32;
            let (hi, lo) = split_hi_lo(delta);
            return Ok(vec![
                encode_u(0x17, rd, hi),
                encode_i(0x13, rd, 0x0, rd, lo)?,
            ]);
        }
        "call" => {
            let target = resolve_target(req_arg(args, 0)?, pc, symbols, numeric_labels, equs)?;
            let delta = target.wrapping_sub(pc) as i32;
            let (hi, lo) = split_hi_lo(delta);
            return Ok(vec![
                encode_u(0x17, 1, hi),
                encode_i(0x67, 1, 0x0, 1, lo)?,
            ]);
        }
        "ecall" => 0x0000_0073,
        "ebreak" => 0x0010_0073,
        "fence" => 0x0FF0_000F,

        _ => return Err(format!("unknown instruction '{op}'")),
    };

    Ok(vec![w])
}
