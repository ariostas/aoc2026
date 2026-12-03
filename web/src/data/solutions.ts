import humanTemplateAsm from '../../../solutions/human/template.S?raw';
import aiDay00Asm from '../../../solutions/ai/day00.S?raw';
import aiDay01Asm from '../../../solutions/ai/day01.S?raw';
import aiDay02Asm from '../../../solutions/ai/day02.S?raw';
import aiDay03Asm from '../../../solutions/ai/day03.S?raw';

import day00Example from '../../../inputs/day00_example.txt?raw';
import day01Example from '../../../inputs/day01_example.txt?raw';
import day02Example from '../../../inputs/day02_example.txt?raw';
import day03Example from '../../../inputs/day03_example.txt?raw';

export interface PresetSolution {
  id: string;
  label: string;
  category: 'Human' | 'AI';
  filename: string;
  description: string;
  asm: string;
  exampleInput: string;
  expectedPart1?: string;
  expectedPart2?: string;
}

export const PRESET_SOLUTIONS: PresetSolution[] = [
  {
    id: 'human-template',
    label: 'Human Starter Template',
    category: 'Human',
    filename: 'dayXX.S',
    description: 'Clean starting skeleton with ABI comments and empty solve_part1 / solve_part2 stubs.',
    asm: humanTemplateAsm,
    exampleInput: day00Example,
  },
  {
    id: 'ai-day00',
    label: 'Day 00 — Template (AI)',
    category: 'AI',
    filename: 'day00.S',
    description: 'Part 1: 64-bit sum of integers. Part 2: parse into scratch SRAM and find max.',
    asm: aiDay00Asm,
    exampleInput: day00Example,
    expectedPart1: '202',
    expectedPart2: '100',
  },
  {
    id: 'ai-day01',
    label: 'Day 01 — Dusty Shed (AI)',
    category: 'AI',
    filename: 'day01.S',
    description: 'Open-addressing hash table in scratch SRAM; product of 3 most/least common IDs.',
    asm: aiDay01Asm,
    exampleInput: day01Example,
    expectedPart1: '186276',
    expectedPart2: '193050',
  },
  {
    id: 'ai-day02',
    label: 'Day 02 — Fulminating Farmland (AI)',
    category: 'AI',
    filename: 'day02.S',
    description: '6-color waypoint cycle traversal (Part 1) and greedy reverse-cycle maximization (Part 2).',
    asm: aiDay02Asm,
    exampleInput: day02Example,
    expectedPart1: '16',
    expectedPart2: '25',
  },
  {
    id: 'ai-day03',
    label: 'Day 03 — Foggy Forest (AI)',
    category: 'AI',
    filename: 'day03.S',
    description: 'Grid parsing into scratch SRAM; count axis-aligned (Part 1) and rotated (Part 2) tree squares.',
    asm: aiDay03Asm,
    exampleInput: day03Example,
    expectedPart1: '5',
    expectedPart2: '6',
  },
];
