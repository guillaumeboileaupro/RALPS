"""Take the size below which the standard sort is used from a scaling matrix (P13.2). Standard library only.

    python3 experiments/standard_threshold.py            print the wins of each size and the threshold
    python3 experiments/standard_threshold.py --check    fail unless the constant of ralps-cpu is that threshold

The source is docs/validation/p13-2-standard-before.jsonl, the run of scaling_matrix without the threshold. For each
size, the sorter with the most workers wins on an input when its median time is below the median time of `std`.
The threshold is the largest measured size below the first size at which that sorter wins on at least one input:
up to it, no measured input is sorted faster by the recursion. It is 0 when the smallest size already has a win.
The check fails when the source lacks a cell, when no size has a win, or when MEASURED_STANDARD_MAX_KEYS of
crates/ralps-cpu/src/lib.rs differs from the threshold.
"""
import re
import statistics
import sys
from pathlib import Path

from report_figures import FigureError, read_jsonl

ROOT = Path(__file__).resolve().parents[1]
SOURCE = Path("docs/validation/p13-2-standard-before.jsonl")
CONSTANT = Path("crates/ralps-cpu/src/lib.rs")
PATTERN = re.compile(r"pub const MEASURED_STANDARD_MAX_KEYS: usize = ([0-9_]+);")


def parallel_sorter(sorters):
    """The parallel sorter with the most workers, from names such as parallel-12."""
    parallel = [name for name in sorters if name.startswith("parallel-")]
    if not parallel:
        raise FigureError("scaling: no parallel sorter")
    return max(parallel, key=lambda name: int(name.split("-", 1)[1]))


def wins(records):
    """Map each size to (sorter, number of inputs it wins, number of inputs)."""
    times = {}
    for record in records:
        if "elapsed_ns" in record:
            key = (record["manifest"]["count"], record["input"], record["sorter"])
            times[key] = statistics.median(record["elapsed_ns"])
    if not times:
        raise FigureError("scaling: no timing")
    sorter = parallel_sorter({name for _, _, name in times})
    result = {}
    for size in sorted({size for size, _, _ in times}):
        inputs = sorted({name for count, name, _ in times if count == size})
        won = 0
        for name in inputs:
            for other in ("std", sorter):
                if (size, name, other) not in times:
                    raise FigureError(f"scaling: no {other} for {name} at {size} keys")
            won += times[(size, name, sorter)] < times[(size, name, "std")]
        result[size] = (sorter, won, len(inputs))
    return result


def threshold(table):
    """The largest size below the first size with a win, or 0 when the first size has one."""
    below = 0
    for size, (_, won, _) in sorted(table.items()):
        if won:
            return below
        below = size
    raise FigureError("scaling: the recursion wins at no size, so no threshold is measured")


def recorded(root=ROOT):
    matches = PATTERN.findall((root / CONSTANT).read_text())
    if len(matches) != 1:
        raise FigureError(f"{CONSTANT}: expected one MEASURED_STANDARD_MAX_KEYS, found {len(matches)}")
    return int(matches[0].replace("_", ""))


def check(root=ROOT):
    table = wins(read_jsonl(root / SOURCE))
    measured = threshold(table)
    constant = recorded(root)
    if constant != measured:
        return [f"{CONSTANT}: MEASURED_STANDARD_MAX_KEYS is {constant}, the scaling matrix gives {measured}"]
    return []


def main(arguments):
    try:
        if arguments == ["--check"]:
            problems = check()
            for problem in problems:
                print(problem)
            print(f"{len(problems)} problems")
            return 1 if problems else 0
        if arguments:
            print(__doc__)
            return 2
        table = wins(read_jsonl(ROOT / SOURCE))
        for size, (sorter, won, inputs) in table.items():
            print(f"{size} keys: {sorter} beats std on {won} of {inputs} inputs")
        print(f"threshold: {threshold(table)}")
        return 0
    except (FigureError, OSError, ValueError) as error:
        print(f"standard_threshold: {error}")
        return 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
