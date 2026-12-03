import type { RegFormat } from '../types';

export const REG_META: { abi: string; role: string; kind: 'zero' | 'sys' | 'arg' | 'temp' | 'saved' }[] = [
  { abi: 'zero', role: 'Hardwired zero', kind: 'zero' },
  { abi: 'ra', role: 'Return address (callee-saved)', kind: 'sys' },
  { abi: 'sp', role: 'Stack pointer (callee-saved)', kind: 'sys' },
  { abi: 'gp', role: 'Global pointer', kind: 'sys' },
  { abi: 'tp', role: 'Thread pointer', kind: 'sys' },
  { abi: 't0', role: 'Temporary (caller-saved)', kind: 'temp' },
  { abi: 't1', role: 'Temporary (caller-saved)', kind: 'temp' },
  { abi: 't2', role: 'Temporary (caller-saved)', kind: 'temp' },
  { abi: 's0', role: 'Saved / fp (callee-saved)', kind: 'saved' },
  { abi: 's1', role: 'Saved (callee-saved)', kind: 'saved' },
  { abi: 'a0', role: 'input_ptr / return lo32', kind: 'arg' },
  { abi: 'a1', role: 'input_len / return hi32', kind: 'arg' },
  { abi: 'a2', role: 'scratch_ptr (0x20000000)', kind: 'arg' },
  { abi: 'a3', role: 'scratch_len (384 KiB)', kind: 'arg' },
  { abi: 'a4', role: 'Arg / scratch (caller-saved)', kind: 'arg' },
  { abi: 'a5', role: 'Arg / scratch (caller-saved)', kind: 'arg' },
  { abi: 'a6', role: 'Arg / scratch (caller-saved)', kind: 'arg' },
  { abi: 'a7', role: 'Arg / scratch (caller-saved)', kind: 'arg' },
  { abi: 's2', role: 'Saved (callee-saved)', kind: 'saved' },
  { abi: 's3', role: 'Saved (callee-saved)', kind: 'saved' },
  { abi: 's4', role: 'Saved (callee-saved)', kind: 'saved' },
  { abi: 's5', role: 'Saved (callee-saved)', kind: 'saved' },
  { abi: 's6', role: 'Saved (callee-saved)', kind: 'saved' },
  { abi: 's7', role: 'Saved (callee-saved)', kind: 'saved' },
  { abi: 's8', role: 'Saved (callee-saved)', kind: 'saved' },
  { abi: 's9', role: 'Saved (callee-saved)', kind: 'saved' },
  { abi: 's10', role: 'Saved (callee-saved)', kind: 'saved' },
  { abi: 's11', role: 'Saved (callee-saved)', kind: 'saved' },
  { abi: 't3', role: 'Temporary (caller-saved)', kind: 'temp' },
  { abi: 't4', role: 'Temporary (caller-saved)', kind: 'temp' },
  { abi: 't5', role: 'Temporary (caller-saved)', kind: 'temp' },
  { abi: 't6', role: 'Temporary (caller-saved)', kind: 'temp' },
];

function formatReg(val: number, fmt: RegFormat): string {
  const u = val >>> 0;
  if (fmt === 'hex') return '0x' + u.toString(16).padStart(8, '0');
  if (fmt === 'signed') return String(val | 0);
  return String(u);
}

interface RegisterViewProps {
  regs: number[];
  pc: number;
  lastRegWrite: number | null;
  format: RegFormat;
  onFormatChange: (fmt: RegFormat) => void;
  onJumpMemory: (addr: number, label: string) => void;
}

export function RegisterView({
  regs,
  pc,
  lastRegWrite,
  format,
  onFormatChange,
  onJumpMemory,
}: RegisterViewProps) {
  return (
    <div className="panel-body">
      <div className="panel-toolbar">
        <div className="pc-badge" title="Program Counter">
          <span className="muted">PC</span>{' '}
          <code>0x{(pc >>> 0).toString(16).padStart(8, '0')}</code>
        </div>
        <div className="segmented">
          {(['hex', 'dec', 'signed'] as RegFormat[]).map((f) => (
            <button
              key={f}
              className={format === f ? 'active' : ''}
              onClick={() => onFormatChange(f)}
            >
              {f === 'hex' ? 'Hex' : f === 'dec' ? 'u32' : 'i32'}
            </button>
          ))}
        </div>
      </div>

      <div className="reg-grid">
        {REG_META.map((meta, idx) => {
          const val = regs[idx] ?? 0;
          const u = val >>> 0;
          const changed = lastRegWrite === idx;
          const isPtr =
            (u >= 0x1000_0000 && u < 0x1040_0000) || (u >= 0x2000_0000 && u <= 0x2008_0000);
          return (
            <div
              key={idx}
              className={`reg-cell kind-${meta.kind} ${changed ? 'changed' : ''} ${
                isPtr ? 'clickable' : ''
              }`}
              title={`${meta.abi} (x${idx}): ${meta.role}\nHex: 0x${u
                .toString(16)
                .padStart(8, '0')}\nu32: ${u} | i32: ${val | 0}${
                isPtr ? '\nClick to inspect address in RAM viewer' : ''
              }`}
              onClick={() => {
                if (isPtr) onJumpMemory(u, meta.abi);
              }}
            >
              <span className="reg-name">
                {meta.abi}
                <small>x{idx}</small>
              </span>
              <code className="reg-val">{formatReg(val, format)}</code>
            </div>
          );
        })}
      </div>
    </div>
  );
}
