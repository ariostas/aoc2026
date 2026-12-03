import { useCallback, useEffect, useRef, useState } from 'react';
import {
  BookOpen,
  Cpu,
  Download,
  Hammer,
  Pause,
  Play,
  RotateCcw,
  StepBack,
  StepForward,
  CheckCircle2,
  AlertTriangle,
  FileText,
} from 'lucide-react';
import initWasm, { Rv32Workbench } from './wasm/rv32_sim';
import { PRESET_SOLUTIONS, type PresetSolution } from './data/solutions';
import { AsmEditor, type AsmEditorHandle } from './components/AsmEditor';
import { RegisterView } from './components/RegisterView';
import { MemoryView } from './components/MemoryView';
import { CheatSheet } from './components/CheatSheet';
import type {
  AssembleResponse,
  AsmError,
  MemoryLayout,
  RegFormat,
  Snapshot,
  SymbolInfo,
} from './types';

type RunSpeed = 'fast' | 'animated' | 'slow';
type RightTab = 'inspect' | 'cheatsheet';

const DEFAULT_LAYOUT: MemoryLayout = {
  text_base: 0x1000_0000,
  input_base: 0x1010_0000,
  scratch_base: 0x2000_0000,
  scratch_size: 384 * 1024,
  ram_base: 0x2000_0000,
  ram_size: 512 * 1024,
  stack_top: 0x2008_0000,
};

export function App() {
  const wbRef = useRef<Rv32Workbench | null>(null);
  const editorRef = useRef<AsmEditorHandle | null>(null);
  const runTimerRef = useRef<number | null>(null);

  const [wasmReady, setWasmReady] = useState(false);
  const [layout, setLayout] = useState<MemoryLayout>(DEFAULT_LAYOUT);

  const [presetId, setPresetId] = useState<string>('ai-day00');
  const [source, setSource] = useState<string>(PRESET_SOLUTIONS[1].asm);
  const [inputText, setInputText] = useState<string>(PRESET_SOLUTIONS[1].exampleInput);
  const [dirty, setDirty] = useState(false);

  const [entrySymbol, setEntrySymbol] = useState<string>('solve_part1');
  const [symbols, setSymbols] = useState<SymbolInfo[]>([]);
  const [errors, setErrors] = useState<AsmError[]>([]);
  const [snapshot, setSnapshot] = useState<Snapshot | null>(null);

  const [breakpoints, setBreakpoints] = useState<Set<number>>(() => new Set());
  const [running, setRunning] = useState(false);
  const [speed, setSpeed] = useState<RunSpeed>('fast');
  const [regFormat, setRegFormat] = useState<RegFormat>('dec');
  const [rightTab, setRightTab] = useState<RightTab>('inspect');
  const [memBaseAddr, setMemBaseAddr] = useState<number>(DEFAULT_LAYOUT.scratch_base);
  const [followReg, setFollowReg] = useState<number | null>(null);
  const [showInputPane, setShowInputPane] = useState(true);

  const currentPreset: PresetSolution | undefined = PRESET_SOLUTIONS.find(
    (p) => p.id === presetId
  );

  const stopRunning = useCallback(() => {
    if (runTimerRef.current !== null) {
      window.clearTimeout(runTimerRef.current);
      window.cancelAnimationFrame(runTimerRef.current);
      runTimerRef.current = null;
    }
    setRunning(false);
  }, []);

  const assembleCurrent = useCallback(
    (src: string, inp: string, entry: string) => {
      const wb = wbRef.current;
      if (!wb) return false;
      stopRunning();
      const res = wb.assemble_and_load(src, inp, entry) as AssembleResponse;
      if (res.ok) {
        setErrors([]);
        setSymbols(res.symbols);
        const globalNames = res.symbols.filter((s) => s.is_global).map((s) => s.name);
        if (globalNames.length > 0 && !res.symbols.some((s) => s.name === entry)) {
          setEntrySymbol(globalNames[0]);
        }
        wb.set_breakpoints(new Uint32Array(Array.from(breakpoints)));
        setSnapshot(wb.snapshot() as Snapshot);
        setDirty(false);
        return true;
      } else {
        setErrors(res.errors);
        setSnapshot(null);
        return false;
      }
    },
    [breakpoints, stopRunning]
  );

  // Initialize WASM once on mount
  useEffect(() => {
    let cancelled = false;
    initWasm().then(() => {
      if (cancelled) return;
      const wb = new Rv32Workbench();
      wbRef.current = wb;
      const memLayout = wb.memory_layout() as MemoryLayout;
      setLayout(memLayout);
      setMemBaseAddr(memLayout.scratch_base);
      setWasmReady(true);

      const initial = PRESET_SOLUTIONS[1];
      const res = wb.assemble_and_load(initial.asm, initial.exampleInput, 'solve_part1') as AssembleResponse;
      if (res.ok) {
        setSymbols(res.symbols);
        setSnapshot(wb.snapshot() as Snapshot);
      }
    });
    return () => {
      cancelled = true;
      stopRunning();
    };
  }, [stopRunning]);

  // Keep breakpoints synced to WASM
  useEffect(() => {
    const wb = wbRef.current;
    if (wb) {
      wb.set_breakpoints(new Uint32Array(Array.from(breakpoints)));
    }
  }, [breakpoints]);

  const handleLoadPreset = (id: string) => {
    const p = PRESET_SOLUTIONS.find((x) => x.id === id);
    if (!p) return;
    stopRunning();
    setPresetId(id);
    setSource(p.asm);
    setInputText(p.exampleInput);
    setEntrySymbol('solve_part1');
    setBreakpoints(new Set());
    assembleCurrent(p.asm, p.exampleInput, 'solve_part1');
  };

  const handleEntryChange = (sym: string) => {
    stopRunning();
    setEntrySymbol(sym);
    const wb = wbRef.current;
    if (dirty || !wb) {
      assembleCurrent(source, inputText, sym);
    } else if (wb.set_entry(sym)) {
      setSnapshot(wb.snapshot() as Snapshot);
    }
  };

  const handleInputChange = (val: string) => {
    setInputText(val);
    const wb = wbRef.current;
    if (wb && !dirty) {
      stopRunning();
      wb.set_input(val);
      setSnapshot(wb.snapshot() as Snapshot);
    }
  };

  const handleStep = useCallback(() => {
    const wb = wbRef.current;
    if (!wb) return;
    if (dirty) {
      if (!assembleCurrent(source, inputText, entrySymbol)) return;
    }
    stopRunning();
    setSnapshot(wb.step() as Snapshot);
  }, [dirty, assembleCurrent, source, inputText, entrySymbol, stopRunning]);

  const handleStepBack = useCallback(() => {
    const wb = wbRef.current;
    if (!wb) return;
    stopRunning();
    setSnapshot(wb.step_back() as Snapshot);
  }, [stopRunning]);

  const handleReset = useCallback(() => {
    const wb = wbRef.current;
    if (!wb) return;
    stopRunning();
    if (dirty) {
      assembleCurrent(source, inputText, entrySymbol);
    } else {
      wb.reset();
      setSnapshot(wb.snapshot() as Snapshot);
    }
  }, [dirty, assembleCurrent, source, inputText, entrySymbol, stopRunning]);

  const handleRunToggle = useCallback(() => {
    if (running) {
      stopRunning();
      return;
    }
    const wb = wbRef.current;
    if (!wb) return;
    if (dirty) {
      if (!assembleCurrent(source, inputText, entrySymbol)) return;
    } else if (snapshot?.status === 'Halted' || snapshot?.status === 'Fault') {
      wb.reset();
    }
    setRunning(true);
  }, [running, stopRunning, dirty, assembleCurrent, source, inputText, entrySymbol, snapshot]);

  // Run loop driven by `running` + `speed`
  useEffect(() => {
    if (!running) return;
    const wb = wbRef.current;
    if (!wb) return;

    let cancelled = false;
    const tick = () => {
      if (cancelled) return;
      const snap = (
        speed === 'fast' ? wb.run_steps(200_000) : wb.step()
      ) as Snapshot;
      setSnapshot(snap);

      if (snap.status === 'Halted' || snap.status === 'Fault' || snap.status === 'Breakpoint') {
        setRunning(false);
        return;
      }

      if (speed === 'fast') {
        runTimerRef.current = window.requestAnimationFrame(tick);
      } else {
        const delay = speed === 'animated' ? 50 : 250;
        runTimerRef.current = window.setTimeout(tick, delay);
      }
    };

    if (speed === 'fast') {
      runTimerRef.current = window.requestAnimationFrame(tick);
    } else {
      runTimerRef.current = window.setTimeout(tick, 10);
    }

    return () => {
      cancelled = true;
      if (runTimerRef.current !== null) {
        window.clearTimeout(runTimerRef.current);
        window.cancelAnimationFrame(runTimerRef.current);
        runTimerRef.current = null;
      }
    };
  }, [running, speed]);

  // Keyboard shortcuts
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.key === 'F10') {
        e.preventDefault();
        if (e.shiftKey) handleStepBack();
        else handleStep();
      } else if (e.key === 'F5') {
        e.preventDefault();
        handleRunToggle();
      }
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, [handleStep, handleStepBack, handleRunToggle]);

  const handleToggleBreakpoint = useCallback((line: number) => {
    setBreakpoints((prev) => {
      const next = new Set(prev);
      if (next.has(line)) next.delete(line);
      else next.add(line);
      return next;
    });
  }, []);

  const handleDownloadAsm = () => {
    const blob = new Blob([source], { type: 'text/plain;charset=utf-8' });
    const url = URL.createObjectURL(blob);
    const a = document.createElement('a');
    a.href = url;
    a.download = currentPreset?.filename ?? 'solution.S';
    a.click();
    URL.revokeObjectURL(url);
  };

  const readMemory = useCallback(
    (addr: number, len: number) => {
      const wb = wbRef.current;
      if (!wb) return new Uint8Array(len);
      return wb.read_memory(addr >>> 0, len);
    },
    // Re-read whenever snapshot updates
    // eslint-disable-next-line react-hooks/exhaustive-deps
    [snapshot]
  );

  const entryChoices = symbols.filter(
    (s) => s.is_global || s.name === 'solve_part1' || s.name === 'solve_part2'
  );

  const expectedAnswer =
    currentPreset && inputText === currentPreset.exampleInput
      ? entrySymbol === 'solve_part1'
        ? currentPreset.expectedPart1
        : entrySymbol === 'solve_part2'
          ? currentPreset.expectedPart2
          : undefined
      : undefined;

  const matchesExpected =
    snapshot?.status === 'Halted' &&
    expectedAnswer !== undefined &&
    snapshot.return_i64_str === expectedAnswer;

  return (
    <div className="app-shell">
      <header className="topbar">
        <div className="brand">
          <Cpu size={18} />
          <span>AoC 2026</span>
          <span className="brand-sub">RV32IM Workbench</span>
        </div>

        <div className="controls-group">
          <select
            className="preset-select"
            value={presetId}
            onChange={(e) => handleLoadPreset(e.target.value)}
            title="Load a solution or template"
          >
            {PRESET_SOLUTIONS.map((p) => (
              <option key={p.id} value={p.id}>
                [{p.category}] {p.label}
              </option>
            ))}
          </select>

          <select
            className="entry-select"
            value={entrySymbol}
            onChange={(e) => handleEntryChange(e.target.value)}
            title="Entry point function"
          >
            {(entryChoices.length > 0
              ? entryChoices
              : [{ name: entrySymbol, addr: 0, is_global: true }]
            ).map((s) => (
              <option key={s.name} value={s.name}>
                {s.name}
              </option>
            ))}
          </select>

          <div className="btn-divider" />

          <button
            className={`tool-btn ${dirty ? 'btn-accent' : ''}`}
            onClick={() => assembleCurrent(source, inputText, entrySymbol)}
            disabled={!wasmReady}
            title="Assemble source code and reset simulator"
          >
            <Hammer size={14} /> Assemble
          </button>

          <button
            className="tool-btn"
            onClick={handleStepBack}
            disabled={!wasmReady || !snapshot?.can_step_back || running}
            title="Step Back (Shift+F10)"
          >
            <StepBack size={14} />
          </button>

          <button
            className="tool-btn"
            onClick={handleStep}
            disabled={!wasmReady || running}
            title="Step Forward 1 instruction (F10)"
          >
            <StepForward size={14} /> Step
          </button>

          <button
            className={`tool-btn ${running ? 'btn-warn' : 'btn-primary'}`}
            onClick={handleRunToggle}
            disabled={!wasmReady}
            title="Run / Pause (F5)"
          >
            {running ? (
              <>
                <Pause size={14} /> Pause
              </>
            ) : (
              <>
                <Play size={14} /> Run
              </>
            )}
          </button>

          <button
            className="tool-btn"
            onClick={handleReset}
            disabled={!wasmReady}
            title="Reset CPU, registers, and SRAM"
          >
            <RotateCcw size={14} />
          </button>

          <select
            className="speed-select"
            value={speed}
            onChange={(e) => setSpeed(e.target.value as RunSpeed)}
            title="Execution speed"
          >
            <option value="fast">Speed: Full</option>
            <option value="animated">Speed: 20 Hz</option>
            <option value="slow">Speed: 4 Hz</option>
          </select>
        </div>

        <div className="topbar-right">
          <button
            className="tool-btn"
            onClick={handleDownloadAsm}
            title="Download .S file for Pico 2 / QEMU"
          >
            <Download size={14} /> .S
          </button>
        </div>
      </header>

      {/* Status / Result Strip */}
      <div className="status-bar">
        <div className="status-left">
          <span
            className={`status-pill status-${
              running ? 'running' : (snapshot?.status ?? 'Ready').toLowerCase()
            }`}
          >
            {running ? 'Running' : snapshot?.status ?? (wasmReady ? 'Error' : 'Loading WASM…')}
          </span>
          <span className="stat-item">
            Cycles: <strong>{snapshot ? snapshot.cycles.toLocaleString() : '0'}</strong>
          </span>
          <span className="stat-item">
            Line: <strong>{snapshot?.current_line ?? '—'}</strong>
          </span>
          {currentPreset && <span className="preset-desc">{currentPreset.description}</span>}
        </div>

        <div className="status-right">
          {snapshot?.status === 'Fault' && snapshot.fault && (
            <span className="fault-msg">
              <AlertTriangle size={14} /> {snapshot.fault}
            </span>
          )}
          {snapshot && (
            <span className={`result-badge ${matchesExpected ? 'match' : ''}`}>
              {matchesExpected && <CheckCircle2 size={14} />}
              Result (a1:a0): <strong>{snapshot.return_i64_str}</strong>
              {expectedAnswer !== undefined && (
                <span className="expected-hint"> (expected {expectedAnswer})</span>
              )}
            </span>
          )}
        </div>
      </div>

      {/* Main Split Workspace */}
      <main className="workspace">
        {/* Left: Editor + Input */}
        <section className="left-pane">
          {errors.length > 0 && (
            <div className="error-banner">
              {errors.map((err, i) => (
                <div
                  key={i}
                  className="error-row"
                  onClick={() => editorRef.current?.scrollToLine(err.line)}
                >
                  <AlertTriangle size={13} />
                  <span>
                    Line {err.line}: {err.message}
                  </span>
                </div>
              ))}
            </div>
          )}

          <div className="editor-wrap">
            <AsmEditor
              ref={editorRef}
              value={source}
              onChange={(v) => {
                setSource(v);
                setDirty(true);
              }}
              activeLine={snapshot?.current_line ?? null}
              errorLines={errors.map((e) => e.line)}
              breakpoints={breakpoints}
              onToggleBreakpoint={handleToggleBreakpoint}
            />
          </div>

          <div className={`input-drawer ${showInputPane ? 'open' : 'collapsed'}`}>
            <div className="drawer-header" onClick={() => setShowInputPane((v) => !v)}>
              <span className="drawer-title">
                <FileText size={13} /> Puzzle Input ({new TextEncoder().encode(inputText).length}{' '}
                bytes @ 0x{layout.input_base.toString(16)})
              </span>
              <span className="muted">
                {showInputPane ? 'Hide' : 'Show'} · stays 100% local in browser
              </span>
            </div>
            {showInputPane && (
              <textarea
                className="input-textarea"
                value={inputText}
                onChange={(e) => handleInputChange(e.target.value)}
                spellCheck={false}
                placeholder="Paste example or real puzzle input here…"
              />
            )}
          </div>
        </section>

        {/* Right: Registers + RAM OR Cheat Sheet */}
        <section className="right-pane">
          <div className="right-tabs">
            <button
              className={rightTab === 'inspect' ? 'active' : ''}
              onClick={() => setRightTab('inspect')}
            >
              <Cpu size={14} /> Registers &amp; RAM
            </button>
            <button
              className={rightTab === 'cheatsheet' ? 'active' : ''}
              onClick={() => setRightTab('cheatsheet')}
            >
              <BookOpen size={14} /> RV32IM Cheat Sheet
            </button>
          </div>

          {rightTab === 'inspect' ? (
            <div className="inspector-stack">
              <div className="panel registers-panel">
                <div className="panel-title">Registers (click any pointer to view in RAM)</div>
                <RegisterView
                  regs={snapshot?.regs ?? Array(32).fill(0)}
                  pc={snapshot?.pc ?? layout.text_base}
                  lastRegWrite={snapshot?.last_reg_write ?? null}
                  format={regFormat}
                  onFormatChange={setRegFormat}
                  onJumpMemory={(addr) => {
                    setFollowReg(null);
                    setMemBaseAddr(addr & ~0xf);
                  }}
                />
              </div>

              <div className="panel memory-panel">
                <div className="panel-title">
                  Memory Visualizer (RP2350 Map: 4 MiB Flash · 384 KiB Scratch · 128 KiB Stack)
                </div>
                <MemoryView
                  layout={layout}
                  regs={snapshot?.regs ?? Array(32).fill(0)}
                  lastMemWrite={snapshot?.last_mem_write ?? null}
                  baseAddr={memBaseAddr}
                  followReg={followReg}
                  onBaseAddrChange={setMemBaseAddr}
                  onFollowRegChange={setFollowReg}
                  readMemory={readMemory}
                />
              </div>
            </div>
          ) : (
            <div className="panel cheatsheet-panel">
              <CheatSheet
                onInsertSnippet={(snippet) => {
                  editorRef.current?.insertSnippet(snippet);
                  setDirty(true);
                }}
              />
            </div>
          )}
        </section>
      </main>
    </div>
  );
}
