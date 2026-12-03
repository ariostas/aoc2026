import { useState } from 'react';
import { ChevronLeft, ChevronRight, Crosshair } from 'lucide-react';
import type { MemViewMode, MemWrite, MemoryLayout } from '../types';
import { REG_META } from './RegisterView';

interface MemoryViewProps {
  layout: MemoryLayout;
  regs: number[];
  lastMemWrite: MemWrite | null;
  baseAddr: number;
  followReg: number | null;
  onBaseAddrChange: (addr: number) => void;
  onFollowRegChange: (reg: number | null) => void;
  readMemory: (addr: number, len: number) => Uint8Array;
}

const BYTES_PER_PAGE = 256;

export function MemoryView({
  layout,
  regs,
  lastMemWrite,
  baseAddr,
  followReg,
  onBaseAddrChange,
  onFollowRegChange,
  readMemory,
}: MemoryViewProps) {
  const [mode, setMode] = useState<MemViewMode>('hex');
  const [addrInput, setAddrInput] = useState('');

  const effectiveAddr =
    followReg !== null ? ((regs[followReg] ?? 0) >>> 0) & ~0xf : baseAddr & ~0xf;
  const bytes = readMemory(effectiveAddr, BYTES_PER_PAGE);

  const isHighlighted = (addr: number) => {
    if (!lastMemWrite) return false;
    return addr >= lastMemWrite.addr && addr < lastMemWrite.addr + lastMemWrite.len;
  };

  const sp = (regs[2] ?? layout.stack_top) >>> 0;

  const jumpTo = (addr: number) => {
    onFollowRegChange(null);
    onBaseAddrChange((addr >>> 0) & ~0xf);
  };

  const handleAddrSubmit = (e: React.FormEvent) => {
    e.preventDefault();
    const cleaned = addrInput.trim().replace(/^0x/i, '');
    const parsed = parseInt(cleaned, 16);
    if (!Number.isNaN(parsed)) {
      jumpTo(parsed);
      setAddrInput('');
    }
  };

  return (
    <div className="panel-body">
      <div className="mem-controls">
        <div className="mem-presets">
          <button
            className={
              followReg === null && effectiveAddr === layout.scratch_base ? 'active' : ''
            }
            onClick={() => jumpTo(layout.scratch_base)}
            title="384 KiB zeroed SRAM scratch buffer (a2)"
          >
            Scratch
          </button>
          <button
            className={followReg === 2 ? 'active' : ''}
            onClick={() => onFollowRegChange(2)}
            title="Follow stack pointer (sp)"
          >
            Stack (sp)
          </button>
          <button
            className={
              followReg === null && effectiveAddr === layout.input_base ? 'active' : ''
            }
            onClick={() => jumpTo(layout.input_base)}
            title="Puzzle input bytes in Flash (a0)"
          >
            Input
          </button>
          <button
            className={
              followReg === null && effectiveAddr === layout.text_base ? 'active' : ''
            }
            onClick={() => jumpTo(layout.text_base)}
            title="Assembled machine code in Flash"
          >
            Code
          </button>
          {lastMemWrite && (
            <button
              className="accent-btn"
              onClick={() => jumpTo(lastMemWrite.addr)}
              title={`Jump to last store at 0x${lastMemWrite.addr.toString(16).padStart(8, '0')}`}
            >
              <Crosshair size={12} /> Last Write
            </button>
          )}
        </div>

        <div className="mem-row2">
          <select
            className="mini-select"
            value={followReg === null ? '' : String(followReg)}
            onChange={(e) => {
              const v = e.target.value;
              onFollowRegChange(v === '' ? null : Number(v));
            }}
            title="Automatically follow a register address"
          >
            <option value="">Follow reg…</option>
            {[2, 10, 12, 5, 6, 7, 8, 9, 14, 15, 16, 17, 18, 19, 28, 29, 30, 31].map((r) => (
              <option key={r} value={r}>
                Follow {REG_META[r].abi} (0x{((regs[r] ?? 0) >>> 0).toString(16).padStart(8, '0')})
              </option>
            ))}
          </select>

          <form onSubmit={handleAddrSubmit} className="addr-form">
            <input
              type="text"
              placeholder="0x20000000"
              value={addrInput}
              onChange={(e) => setAddrInput(e.target.value)}
            />
          </form>

          <div className="segmented">
            <button className={mode === 'hex' ? 'active' : ''} onClick={() => setMode('hex')}>
              Hex+ASCII
            </button>
            <button className={mode === 'words' ? 'active' : ''} onClick={() => setMode('words')}>
              u32 Words
            </button>
          </div>

          <div className="pager">
            <button
              onClick={() => jumpTo(Math.max(0, effectiveAddr - BYTES_PER_PAGE))}
              title="Previous 256 bytes"
            >
              <ChevronLeft size={14} />
            </button>
            <button
              onClick={() => jumpTo(effectiveAddr + BYTES_PER_PAGE)}
              title="Next 256 bytes"
            >
              <ChevronRight size={14} />
            </button>
          </div>
        </div>
      </div>

      <div className="mem-dump">
        {mode === 'hex' ? (
          Array.from({ length: BYTES_PER_PAGE / 16 }, (_, row) => {
            const rowAddr = (effectiveAddr + row * 16) >>> 0;
            const slice = bytes.subarray(row * 16, row * 16 + 16);
            return (
              <div key={rowAddr} className="mem-line">
                <span className="mem-addr">0x{rowAddr.toString(16).padStart(8, '0')}</span>
                <span className="mem-hex">
                  {Array.from(slice, (b, col) => {
                    const a = (rowAddr + col) >>> 0;
                    const hi = isHighlighted(a);
                    const isSp = a === sp;
                    return (
                      <span
                        key={col}
                        className={`mem-byte ${b === 0 ? 'zero' : ''} ${hi ? 'written' : ''} ${
                          isSp ? 'sp-mark' : ''
                        } ${col === 7 ? 'gap' : ''}`}
                        title={`0x${a.toString(16).padStart(8, '0')}: 0x${b
                          .toString(16)
                          .padStart(2, '0')} (${b})`}
                      >
                        {b.toString(16).padStart(2, '0')}
                      </span>
                    );
                  })}
                </span>
                <span className="mem-ascii">
                  {Array.from(slice, (b, col) => {
                    const a = (rowAddr + col) >>> 0;
                    const ch = b >= 32 && b < 127 ? String.fromCharCode(b) : '·';
                    return (
                      <span
                        key={col}
                        className={`${b >= 32 && b < 127 ? 'printable' : 'nonprint'} ${
                          isHighlighted(a) ? 'written' : ''
                        }`}
                      >
                        {ch}
                      </span>
                    );
                  })}
                </span>
              </div>
            );
          })
        ) : (
          Array.from({ length: BYTES_PER_PAGE / 16 }, (_, row) => {
            const rowAddr = (effectiveAddr + row * 16) >>> 0;
            return (
              <div key={rowAddr} className="mem-line words-line">
                <span className="mem-addr">0x{rowAddr.toString(16).padStart(8, '0')}</span>
                <span className="mem-words">
                  {Array.from({ length: 4 }, (_, w) => {
                    const off = row * 16 + w * 4;
                    const a = (rowAddr + w * 4) >>> 0;
                    const word =
                      (bytes[off] |
                        (bytes[off + 1] << 8) |
                        (bytes[off + 2] << 16) |
                        (bytes[off + 3] << 24)) >>>
                      0;
                    const hi =
                      isHighlighted(a) ||
                      isHighlighted(a + 1) ||
                      isHighlighted(a + 2) ||
                      isHighlighted(a + 3);
                    return (
                      <span
                        key={w}
                        className={`mem-word ${word === 0 ? 'zero' : ''} ${hi ? 'written' : ''}`}
                        title={`0x${a.toString(16).padStart(8, '0')}\nHex: 0x${word
                          .toString(16)
                          .padStart(8, '0')}\nu32: ${word}\ni32: ${word | 0}`}
                      >
                        {word}
                      </span>
                    );
                  })}
                </span>
              </div>
            );
          })
        )}
      </div>
    </div>
  );
}
