import { useEffect, useImperativeHandle, useRef, forwardRef } from 'react';
import { EditorState, RangeSet, StateEffect, StateField } from '@codemirror/state';
import {
  Decoration,
  type DecorationSet,
  EditorView,
  GutterMarker,
  gutter,
  highlightActiveLine,
  keymap,
  lineNumbers,
} from '@codemirror/view';
import { defaultKeymap, history, historyKeymap, indentWithTab } from '@codemirror/commands';
import { HighlightStyle, StreamLanguage, syntaxHighlighting } from '@codemirror/language';
import { tags as t } from '@lezer/highlight';

export interface AsmEditorHandle {
  insertSnippet: (snippet: string) => void;
  scrollToLine: (line: number) => void;
}

interface AsmEditorProps {
  value: string;
  onChange: (value: string) => void;
  activeLine: number | null;
  errorLines: number[];
  breakpoints: Set<number>;
  onToggleBreakpoint: (line: number) => void;
}

const REGISTERS = new Set([
  'zero', 'ra', 'sp', 'gp', 'tp', 'fp',
  't0', 't1', 't2', 't3', 't4', 't5', 't6',
  's0', 's1', 's2', 's3', 's4', 's5', 's6', 's7', 's8', 's9', 's10', 's11',
  'a0', 'a1', 'a2', 'a3', 'a4', 'a5', 'a6', 'a7',
  ...Array.from({ length: 32 }, (_, i) => `x${i}`),
]);

const INSTRUCTIONS = new Set([
  'add', 'sub', 'sll', 'slt', 'sltu', 'xor', 'srl', 'sra', 'or', 'and',
  'addi', 'slti', 'sltiu', 'xori', 'ori', 'andi', 'slli', 'srli', 'srai',
  'lui', 'auipc', 'jal', 'jalr',
  'beq', 'bne', 'blt', 'bge', 'bltu', 'bgeu',
  'lb', 'lh', 'lw', 'lbu', 'lhu', 'sb', 'sh', 'sw',
  'mul', 'mulh', 'mulhsu', 'mulhu', 'div', 'divu', 'rem', 'remu',
  'nop', 'li', 'mv', 'not', 'neg', 'seqz', 'snez', 'sltz', 'sgtz',
  'beqz', 'bnez', 'blez', 'bgez', 'bltz', 'bgtz', 'bgt', 'ble', 'bgtu', 'bleu',
  'j', 'jr', 'ret', 'call', 'la', 'ecall', 'ebreak', 'fence',
]);

const riscvLanguage = StreamLanguage.define({
  token(stream) {
    if (stream.eatSpace()) return null;
    if (stream.match('#') || stream.match('//')) {
      stream.skipToEnd();
      return 'comment';
    }
    if (stream.match(/^"([^"\\]|\\.)*"/)) return 'string';
    if (stream.match(/^'([^'\\]|\\.)*'/)) return 'string';
    if (stream.match(/^[A-Za-z_.][A-Za-z0-9_.$]*:/)) return 'labelName';
    if (stream.match(/^\.[A-Za-z_][A-Za-z0-9_.]*/)) return 'meta';
    if (stream.match(/^-?(0x[0-9a-fA-F]+|0b[01]+|\d+)/)) return 'number';
    if (stream.match(/^[A-Za-z_][A-Za-z0-9_]*/)) {
      const word = stream.current().toLowerCase();
      if (REGISTERS.has(word)) return 'variableName.special';
      if (INSTRUCTIONS.has(word)) return 'keyword';
      return 'variableName';
    }
    stream.next();
    return null;
  },
});

const riscvHighlight = HighlightStyle.define([
  { tag: t.comment, color: '#6b7280', fontStyle: 'italic' },
  { tag: t.keyword, color: '#60a5fa', fontWeight: '600' },
  { tag: t.special(t.variableName), color: '#f59e0b', fontWeight: '500' },
  { tag: t.labelName, color: '#34d399', fontWeight: '600' },
  { tag: t.meta, color: '#c084fc' },
  { tag: t.number, color: '#fb7185' },
  { tag: t.string, color: '#a3e635' },
  { tag: t.variableName, color: '#e2e8f0' },
]);

// Active PC line highlight
const setActiveLineEffect = StateEffect.define<number | null>();
const activeLineDeco = Decoration.line({ class: 'cm-active-pc-line' });

const activeLineField = StateField.define<DecorationSet>({
  create: () => Decoration.none,
  update(decos, tr) {
    for (const e of tr.effects) {
      if (e.is(setActiveLineEffect)) {
        if (e.value == null || e.value < 1 || e.value > tr.state.doc.lines) {
          return Decoration.none;
        }
        const line = tr.state.doc.line(e.value);
        return Decoration.set([activeLineDeco.range(line.from)]);
      }
    }
    return decos.map(tr.changes);
  },
  provide: (f) => EditorView.decorations.from(f),
});

// Error line highlights
const setErrorLinesEffect = StateEffect.define<number[]>();
const errorLineDeco = Decoration.line({ class: 'cm-error-line' });

const errorLinesField = StateField.define<DecorationSet>({
  create: () => Decoration.none,
  update(decos, tr) {
    for (const e of tr.effects) {
      if (e.is(setErrorLinesEffect)) {
        const ranges = e.value
          .filter((n) => n >= 1 && n <= tr.state.doc.lines)
          .sort((a, b) => a - b)
          .map((n) => errorLineDeco.range(tr.state.doc.line(n).from));
        return Decoration.set(ranges);
      }
    }
    return decos.map(tr.changes);
  },
  provide: (f) => EditorView.decorations.from(f),
});

// Breakpoint gutter
class BreakpointMarker extends GutterMarker {
  toDOM() {
    const el = document.createElement('span');
    el.className = 'cm-bp-dot';
    el.textContent = '●';
    return el;
  }
}
const bpMarker = new BreakpointMarker();
const setBreakpointsEffect = StateEffect.define<number[]>();

const breakpointField = StateField.define<RangeSet<GutterMarker>>({
  create: () => RangeSet.empty,
  update(set, tr) {
    for (const e of tr.effects) {
      if (e.is(setBreakpointsEffect)) {
        const ranges = e.value
          .filter((n) => n >= 1 && n <= tr.state.doc.lines)
          .sort((a, b) => a - b)
          .map((n) => bpMarker.range(tr.state.doc.line(n).from));
        return RangeSet.of(ranges);
      }
    }
    return set.map(tr.changes);
  },
});

const editorTheme = EditorView.theme(
  {
    '&': {
      height: '100%',
      backgroundColor: '#0d1117',
      color: '#e6edf3',
      fontSize: '13px',
      fontFamily: "'JetBrains Mono', 'Fira Code', ui-monospace, SFMono-Regular, Menlo, monospace",
    },
    '.cm-scroller': { overflow: 'auto', lineHeight: '1.55' },
    '.cm-gutters': {
      backgroundColor: '#0d1117',
      color: '#6e7681',
      borderRight: '1px solid #21262d',
    },
    '.cm-activeLine': { backgroundColor: '#161b2266' },
    '.cm-activeLineGutter': { backgroundColor: '#161b22' },
    '.cm-cursor': { borderLeftColor: '#60a5fa' },
    '.cm-selectionBackground, ::selection': { backgroundColor: '#264f78 !important' },
  },
  { dark: true }
);

export const AsmEditor = forwardRef<AsmEditorHandle, AsmEditorProps>(function AsmEditor(
  { value, onChange, activeLine, errorLines, breakpoints, onToggleBreakpoint },
  ref
) {
  const hostRef = useRef<HTMLDivElement | null>(null);
  const viewRef = useRef<EditorView | null>(null);
  const onChangeRef = useRef(onChange);
  const onToggleBpRef = useRef(onToggleBreakpoint);
  onChangeRef.current = onChange;
  onToggleBpRef.current = onToggleBreakpoint;

  useEffect(() => {
    if (!hostRef.current) return;
    const bpGutter = gutter({
      class: 'cm-bp-gutter',
      markers: (v) => v.state.field(breakpointField),
      initialSpacer: () => bpMarker,
      domEventHandlers: {
        mousedown(view, line) {
          const lineNo = view.state.doc.lineAt(line.from).number;
          onToggleBpRef.current(lineNo);
          return true;
        },
      },
    });

    const state = EditorState.create({
      doc: value,
      extensions: [
        bpGutter,
        lineNumbers(),
        history(),
        highlightActiveLine(),
        riscvLanguage,
        syntaxHighlighting(riscvHighlight),
        activeLineField,
        errorLinesField,
        breakpointField,
        editorTheme,
        keymap.of([...defaultKeymap, ...historyKeymap, indentWithTab]),
        EditorView.updateListener.of((update) => {
          if (update.docChanged) {
            onChangeRef.current(update.state.doc.toString());
          }
        }),
      ],
    });

    const view = new EditorView({ state, parent: hostRef.current });
    viewRef.current = view;
    return () => {
      view.destroy();
      viewRef.current = null;
    };
  }, []);

  // Sync external value changes (e.g. loading a preset solution)
  useEffect(() => {
    const view = viewRef.current;
    if (!view) return;
    const cur = view.state.doc.toString();
    if (cur !== value) {
      view.dispatch({
        changes: { from: 0, to: cur.length, insert: value },
      });
    }
  }, [value]);

  // Sync active PC line highlight and scroll into view
  useEffect(() => {
    const view = viewRef.current;
    if (!view) return;
    view.dispatch({ effects: setActiveLineEffect.of(activeLine) });
    if (activeLine != null && activeLine >= 1 && activeLine <= view.state.doc.lines) {
      const pos = view.state.doc.line(activeLine).from;
      view.dispatch({ effects: EditorView.scrollIntoView(pos, { y: 'nearest' }) });
    }
  }, [activeLine]);

  // Sync error lines
  useEffect(() => {
    const view = viewRef.current;
    if (!view) return;
    view.dispatch({ effects: setErrorLinesEffect.of(errorLines) });
  }, [errorLines]);

  // Sync breakpoints
  useEffect(() => {
    const view = viewRef.current;
    if (!view) return;
    view.dispatch({ effects: setBreakpointsEffect.of(Array.from(breakpoints)) });
  }, [breakpoints]);

  useImperativeHandle(ref, () => ({
    insertSnippet(snippet: string) {
      const view = viewRef.current;
      if (!view) return;
      const sel = view.state.selection.main;
      const text = snippet.endsWith('\n') ? snippet : snippet + '\n';
      view.dispatch({
        changes: { from: sel.from, to: sel.to, insert: text },
        selection: { anchor: sel.from + text.length },
      });
      view.focus();
    },
    scrollToLine(lineNo: number) {
      const view = viewRef.current;
      if (!view || lineNo < 1 || lineNo > view.state.doc.lines) return;
      const pos = view.state.doc.line(lineNo).from;
      view.dispatch({
        selection: { anchor: pos },
        effects: EditorView.scrollIntoView(pos, { y: 'center' }),
      });
      view.focus();
    },
  }));

  return <div ref={hostRef} className="asm-editor-host" />;
});
