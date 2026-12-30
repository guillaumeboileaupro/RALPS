"""Tests of experiments/standard_threshold.py (P13.2)."""
import json
import tempfile
import unittest
from pathlib import Path

from report_figures import FigureError
from standard_threshold import CONSTANT, ROOT, SOURCE, check, parallel_sorter, recorded, threshold, wins


def timing(size, name, sorter, median):
    return {"manifest": {"count": size}, "input": name, "sorter": sorter, "elapsed_ns": [median]}


def matrix(cells):
    """Records from {(size, input): (std, sequential, parallel-2, parallel-12)} medians."""
    records = [{"commit": "abc"}]
    for (size, name), times in cells.items():
        for sorter, median in zip(["std", "sequential", "parallel-2", "parallel-12"], times):
            records.append(timing(size, name, sorter, median))
    return records


class Wins(unittest.TestCase):
    def test_the_sorter_with_the_most_workers_is_compared(self):
        self.assertEqual(parallel_sorter({"std", "parallel-2", "parallel-12", "parallel-4"}), "parallel-12")
        with self.assertRaises(FigureError):
            parallel_sorter({"std", "sequential"})

    def test_a_win_is_a_median_strictly_below_std(self):
        table = wins(matrix({
            (10, "a"): (5, 1, 1, 6),
            (10, "b"): (5, 1, 1, 5),
            (20, "a"): (5, 9, 9, 4),
            (20, "b"): (5, 9, 9, 7),
        }))
        # Only parallel-12 counts: the faster sequential and parallel-2 sorters do not.
        self.assertEqual(table, {10: ("parallel-12", 0, 2), 20: ("parallel-12", 1, 2)})

    def test_the_median_of_the_repetitions_is_used(self):
        records = [timing(10, "a", "std", 5), timing(10, "a", "parallel-12", 5)]
        records[1]["elapsed_ns"] = [1, 9, 9]
        self.assertEqual(wins(records)[10][1], 0)
        records[1]["elapsed_ns"] = [1, 1, 9]
        self.assertEqual(wins(records)[10][1], 1)

    def test_a_missing_cell_or_timing_is_an_error(self):
        with self.assertRaises(FigureError):
            wins([{"commit": "abc"}])
        with self.assertRaises(FigureError):
            wins([timing(10, "a", "std", 5), timing(10, "b", "parallel-12", 5)])


class Threshold(unittest.TestCase):
    def test_the_threshold_is_the_size_before_the_first_win(self):
        table = {10: ("p", 0, 3), 20: ("p", 0, 3), 30: ("p", 2, 3), 40: ("p", 0, 3), 50: ("p", 3, 3)}
        self.assertEqual(threshold(table), 20)

    def test_a_win_at_the_smallest_size_gives_zero(self):
        self.assertEqual(threshold({10: ("p", 1, 3), 20: ("p", 0, 3)}), 0)

    def test_no_win_gives_no_threshold(self):
        with self.assertRaises(FigureError):
            threshold({10: ("p", 0, 3), 20: ("p", 0, 3)})


class Check(unittest.TestCase):
    def tree(self, constant, cells):
        directory = tempfile.TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        root = Path(directory.name)
        (root / SOURCE).parent.mkdir(parents=True)
        (root / CONSTANT).parent.mkdir(parents=True)
        lines = [json.dumps(record) for record in matrix(cells)]
        (root / SOURCE).write_text("\n".join(lines) + "\n")
        (root / CONSTANT).write_text(f"//! crate\n{constant}\n")
        return root

    CELLS = {(1_000, "a"): (5, 9, 9, 7), (100_000, "a"): (5, 9, 9, 6), (200_000, "a"): (5, 9, 9, 4)}

    def test_the_constant_must_be_the_measured_threshold(self):
        root = self.tree("pub const MEASURED_STANDARD_MAX_KEYS: usize = 100_000;", self.CELLS)
        self.assertEqual(recorded(root), 100_000)
        self.assertEqual(check(root), [])
        root = self.tree("pub const MEASURED_STANDARD_MAX_KEYS: usize = 200_000;", self.CELLS)
        self.assertEqual(len(check(root)), 1)

    def test_a_missing_or_repeated_constant_is_an_error(self):
        root = self.tree("pub const OTHER: usize = 1;", self.CELLS)
        with self.assertRaises(FigureError):
            check(root)
        line = "pub const MEASURED_STANDARD_MAX_KEYS: usize = 100_000;"
        root = self.tree(f"{line}\n{line}", self.CELLS)
        with self.assertRaises(FigureError):
            check(root)


class Committed(unittest.TestCase):
    def test_the_constant_of_ralps_cpu_is_the_measured_threshold(self):
        self.assertEqual(check(ROOT), [])
        self.assertEqual(recorded(ROOT), 100_000)


if __name__ == "__main__":
    unittest.main()
