#!/usr/bin/env python3
"""Advent of Code 2026 — Day 1: Dusty Shed (AI Python reference)."""

from collections import Counter
import math
from pathlib import Path
import sys


def solve_part1(text: str) -> int:
    counts = Counter(int(x) for x in text.split())
    top3 = counts.most_common(3)
    return math.prod(item_id for item_id, _ in top3)


def solve_part2(text: str) -> int:
    counts = Counter(int(x) for x in text.split())
    bottom3 = sorted(counts.items(), key=lambda kv: kv[1])[:3]
    return math.prod(item_id for item_id, _ in bottom3)


def main() -> None:
    use_example = "--example" in sys.argv[1:]
    repo_root = Path(__file__).resolve().parents[2]
    filename = "day01_example.txt" if use_example else "day01.txt"
    text = (repo_root / "inputs" / filename).read_text()

    label = "example" if use_example else "real"
    print(f"Day 01 [{label}]")
    print(f"  Part 1: {solve_part1(text)}")
    print(f"  Part 2: {solve_part2(text)}")


if __name__ == "__main__":
    main()
