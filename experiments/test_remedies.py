"""Tests of experiments/remedies.py (P13.5)."""
import json
import tempfile
import unittest
from pathlib import Path

import remedies
from report_figures import FigureError


def manifest(sha, count):
    return {"input": "x", "manifest": {"count": count, "sha256": sha}}


def cell(sha, name, sorter, verdict, speedup, dtype="u64"):
    return {"dtype": dtype, "input": name, "sha256": sha, "sorter": sorter, "verdict": verdict, "speedup": speedup}


RAW = [manifest("a", 1_000_000), manifest("b", 100_000)]
BEFORE = [
    {"source": "raw"},
    {"dtype": "u64", "input": "uniform", "sha256": "a", "sorter": "std", "median_ns": 1},
    cell("a", "uniform", "parallel-12", "faster", 1.4),
    cell("a", "sorted", "parallel-12", "slower", 0.05),
    cell("b", "uniform", "sequential", "slower", 0.2),
    cell("b", "uniform", "parallel-2", "slower", 0.3),
]
AFTER = [
    {"source": "raw"},
    cell("a", "uniform", "parallel-12", "faster", 1.5),
    cell("a", "sorted", "parallel-12", "faster", 1.2),
    cell("b", "uniform", "sequential", "undecided", 1.0),
    cell("b", "uniform", "parallel-2", "undecided", 0.99),
]
EARLIER = [
    cell("a", "uniform", "parallel-12", "faster", 1.6),
    cell("a", "sorted", "parallel-12", "undecided", 0.06),
]


class Cells(unittest.TestCase):
    def test_sizes_come_from_the_manifest_lines(self):
        raw = RAW + [{"manifest": {"count": 5, "sha256": "c"}, "repetition": 0}]
        self.assertEqual(remedies.sizes(raw), {"a": 1_000_000, "b": 100_000})

    def test_only_speedups_are_cells(self):
        cells = remedies.verdicts(BEFORE, remedies.sizes(RAW), "before")
        self.assertEqual(len(cells), 4)
        self.assertEqual(cells[(100_000, "u64", "uniform", "sequential")], ("slower", 0.2))

    def test_an_input_without_a_size_a_repeated_cell_or_no_cell_is_an_error(self):
        with self.assertRaises(FigureError):
            remedies.verdicts(BEFORE, {"a": 1}, "before")
        with self.assertRaises(FigureError):
            remedies.verdicts(BEFORE + [BEFORE[2]], remedies.sizes(RAW), "before")
        with self.assertRaises(FigureError):
            remedies.verdicts([{"source": "raw"}], {}, "before")

    def test_sorters_are_in_the_order_of_their_workers(self):
        names = ["parallel-12", "sequential", "parallel-2", "std"]
        self.assertEqual(sorted(names, key=remedies.sorter_order), ["std", "sequential", "parallel-2", "parallel-12"])


class Tables(unittest.TestCase):
    def setUp(self):
        counts = remedies.sizes(RAW)
        self.before = remedies.verdicts(BEFORE, counts, "before")
        self.after = remedies.verdicts(AFTER, counts, "after")

    def test_the_summary_counts_each_verdict_per_size_and_sorter(self):
        rows = remedies.summary(self.before, self.after)
        self.assertEqual(rows[2], "| 100,000 | sequential | 0 | 0 | 1 | 0 | 0 | 1 |")
        self.assertEqual(rows[3], "| 100,000 | parallel-2 | 0 | 0 | 1 | 0 | 0 | 1 |")
        self.assertEqual(rows[4], "| 1,000,000 | parallel-12 | 1 | 2 | 1 | 0 | 0 | 0 |")

    def test_runs_with_other_cells_are_an_error(self):
        after = dict(self.after)
        after.pop(next(iter(after)))
        with self.assertRaises(FigureError):
            remedies.summary(self.before, after)

    def test_only_changed_verdicts_are_listed(self):
        rows, count = remedies.changes(self.before, self.after)
        self.assertEqual(count, 3)
        self.assertIn("| 1,000,000 | u64 | sorted | parallel-12 | slower (0.05) | faster (1.20) |", rows)
        self.assertFalse(any("| uniform | parallel-12 |" in row for row in rows))
        rows, count = remedies.changes(self.before, self.before)
        self.assertEqual(count, 0)
        self.assertIn("no verdict changed", rows[-1])

    def test_the_drift_compares_the_shared_cells(self):
        earlier = remedies.verdicts(EARLIER, {"a": 1_000_000}, "earlier")
        line = remedies.drift(self.before, earlier)[0]
        self.assertIn("1 of 2 shared cells", line)
        # Ratios 1.4 / 1.6 and 0.05 / 0.06: a median of 0.85.
        self.assertIn("median ratio of 0.85 (0.83 to 0.87)", line)
        same = [cell("a", "uniform", "parallel-12", "faster", 1.6), cell("a", "sorted", "parallel-12", "slower", 0.06)]
        line = remedies.drift(self.before, remedies.verdicts(same, {"a": 1_000_000}, "earlier"))[0]
        self.assertIn("2 of 2 shared cells", line)
        with self.assertRaises(FigureError):
            remedies.drift(self.before, {})


class Note(unittest.TestCase):
    def tree(self):
        directory = tempfile.TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        root = Path(directory.name)
        for name, records in [("raw_before", RAW), ("raw_after", RAW), ("before", BEFORE), ("after", AFTER),
                              ("earlier", EARLIER)]:
            path = root / remedies.SOURCES[name]
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text("".join(json.dumps(record) + "\n" for record in records))
        (root / remedies.NOTE).parent.mkdir(parents=True, exist_ok=True)
        return root

    def test_the_note_must_hold_the_regenerated_tables(self):
        root = self.tree()
        note = root / remedies.NOTE
        note.write_text("# Note\n\n" + remedies.BEGIN + "\nold\n" + remedies.END + "\n\nEnd.\n")
        self.assertEqual(len(remedies.check(root)), 1)
        note.write_text("# Note\n\n" + remedies.block(root) + "\n\nEnd.\n")
        self.assertEqual(remedies.check(root), [])
        self.assertIn("SHA-256", note.read_text())

    def test_a_missing_or_repeated_marker_is_an_error(self):
        root = self.tree()
        note = root / remedies.NOTE
        note.write_text("# Note\n")
        with self.assertRaises(FigureError):
            remedies.check(root)
        note.write_text(remedies.BEGIN + remedies.BEGIN + remedies.END)
        with self.assertRaises(FigureError):
            remedies.check(root)


if __name__ == "__main__":
    unittest.main()
