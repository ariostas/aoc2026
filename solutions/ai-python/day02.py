#!/usr/bin/env python3
"""Advent of Code 2026 — Day 2: Fulminating Farmland (AI Python reference)."""

from pathlib import Path
import sys

COLORS = "roygbv"


def solve_part1(text: str) -> int:
    pos = 0
    total = 0
    for ch in text.strip():
        idx = COLORS.index(ch)
        total += (idx - pos) % 6 or 6
        pos = idx
    return total


def solve_part2(text: str) -> int:
    counts = [0] * 6
    for ch in text.strip():
        counts[COLORS.index(ch)] += 1

    pos = 0
    total = 0
    for idx in (0, 5, 4, 3, 2, 1):
        cnt = counts[idx]
        if cnt:
            first_step = (idx - pos) % 6 or 6
            total += first_step + 6 * (cnt - 1)
            pos = idx
    return total


def main() -> None:
    use_example = "--example" in sys.argv[1:]
    repo_root = Path(__file__).resolve().parents[2]
    filename = "day02_example.txt" if use_example else "day02.txt"
    text = (repo_root / "inputs" / filename).read_text()

    label = "example" if use_example else "real"
    print(f"Day 02 [{label}]")
    print(f"  Part 1: {solve_part1(text)}")
    print(f"  Part 2: {solve_part2(text)}")


if __name__ == "__main__":
    main()
