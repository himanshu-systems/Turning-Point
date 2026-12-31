#!/usr/bin/env python3
"""Works out what a Point and living copies took, from the files that lab/two-forks.sh wrote with TP_SAMPLES.

  python3 lab/resources.py evidence/resources        prints the table; every number is the reading before minus the reading after
"""
import csv
from pathlib import Path
from statistics import median
import sys

PHASES = ["original", "captured", "fork_one", "fork_two", "cold"]
NAMES = ["Taking a Point", "First living copy", "Second living copy", "The same disk, booted cold"]


def main(folder):
    files = sorted(folder.glob("run-*.csv"), key=lambda p: int(p.stem.split("-")[1]))
    taken = [[] for _ in NAMES]
    for file in files:
        rows = list(csv.DictReader(file.open()))
        if [r["phase"] for r in rows] != PHASES:
            print(f"left out, not finished: {file.name}")
            continue
        for n, (a, b) in enumerate(zip(rows, rows[1:])):
            taken[n].append([(int(a[k]) - int(b[k])) / 1024 for k in ("available_kib", "free_var_lib_kib")])
    print("| Operation | Memory, middle | Memory, least to most | Disk, middle | Disk, least to most | Rounds |\n|---|---:|---:|---:|---:|---:|")
    for name, values in zip(NAMES, taken):
        cells = []
        for column in zip(*values):
            cells += [f"{median(column):.0f} MiB", f"{min(column):.0f} to {max(column):.0f} MiB"]
        print(f"| {name} | {' | '.join(cells)} | {len(values)} |")


if __name__ == "__main__":
    if len(sys.argv) != 2:
        sys.exit(__doc__)
    main(Path(sys.argv[1]))
