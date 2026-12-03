#!/usr/bin/env python3
"""Advent of Code 2026 — Day 3: Foggy Forest (AI Python reference)."""

from pathlib import Path
import sys


def solve_part1(text: str) -> int:
    grid = [line for line in text.splitlines() if line]
    rows = len(grid)
    cols = len(grid[0]) if rows else 0
    count = 0

    for r in range(rows):
        for c in range(cols):
            if grid[r][c] != "#":
                continue
            max_d = min(rows - 1 - r, cols - 1 - c)
            for d in range(1, max_d + 1):
                if (
                    grid[r][c + d] == "#"
                    and grid[r + d][c] == "#"
                    and grid[r + d][c + d] == "#"
                ):
                    count += 1
    return count


def solve_part2(text: str) -> int:
    # Part 2 not yet unlocked.
    return 0


def main() -> None:
    use_example = "--example" in sys.argv[1:]
    repo_root = Path(__file__).resolve().parents[2]
    filename = "day03_example.txt" if use_example else "day03.txt"
    text = (repo_root / "inputs" / filename).read_text()

    label = "example" if use_example else "real"
    print(f"Day 03 [{label}]")
    print(f"  Part 1: {solve_part1(text)}")
    print(f"  Part 2: {solve_part2(text)}")


if __name__ == "__main__":
    main()
