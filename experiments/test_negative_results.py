"""The negative results of the report are recomputed from the raw files (P12.2)."""
import json
import shutil
import statistics
import tempfile
import unittest
from pathlib import Path

import negative_results
from negative_results import (BEGIN, END, NOTE, SOURCES, FigureError, block, check, drift, gpu, one_thread, small_sizes,
                              twelve_workers)

ROOT = negative_results.ROOT


def lines(name):
    return [json.loads(line) for line in (ROOT / SOURCES[name]).read_text().splitlines()]


def table_row(number):
    note = (ROOT / NOTE).read_text().splitlines()
    return next(line for line in note if line.startswith(f"| N{number} |"))


class CommittedNote(unittest.TestCase):
    def test_the_table_of_the_note_is_reproduced(self):
        self.assertEqual(check(), [])

    def test_two_generations_give_the_same_table(self):
        self.assertEqual(block(), block())

    def test_the_values_match_an_independent_reading_of_the_raw_files(self):
        # N5: the largest GPU time over std, from the raw times of the crossover.
        times = {}
        for row in lines("gpu"):
            if "elapsed_ns" in row:
                times.setdefault(row["manifest"]["count"], {})[row["sorter"]] = statistics.median(row["elapsed_ns"])
        largest = max(by_sorter["gpu"] / by_sorter["std"] for by_sorter in times.values())
        self.assertIn(f"to {largest:.2f} |", table_row(5))
        # N3: the verdicts of 12 workers on u64 keys.
        verdicts = [row["verdict"] for row in lines("uncertainty")
                    if row.get("sorter") == "parallel-12" and row["dtype"] == "u64"]
        expected = " / ".join(str(verdicts.count(verdict)) for verdict in ("faster", "slower", "undecided"))
        self.assertIn(f"u64 {expected};", table_row(3))
        # N6: earlier medians inside the intervals of the later run.
        earlier = {(row["input"], row["sorter"]): statistics.median(row["elapsed_ns"]) for row in lines("scaling")
                   if "elapsed_ns" in row and row["manifest"]["count"] == 1_000_000}
        common = [row for row in lines("uncertainty")
                  if row.get("dtype") == "u64" and (row["input"], row["sorter"]) in earlier]
        inside = sum(row["median_low_ns"] <= earlier[(row["input"], row["sorter"])] <= row["median_high_ns"]
                     for row in common)
        self.assertIn(f"run: {inside} of {len(common)};", table_row(6))


class Copy(unittest.TestCase):
    """A copy of the note and of its sources, to change one at a time."""

    def setUp(self):
        self.directory = tempfile.TemporaryDirectory()
        self.root = Path(self.directory.name)
        for path in list(SOURCES.values()) + [NOTE]:
            (self.root / path).parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(ROOT / path, self.root / path)

    def tearDown(self):
        self.directory.cleanup()

    def note(self):
        return self.root / NOTE

    def test_an_unchanged_copy_passes(self):
        self.assertEqual(check(self.root), [])

    def test_a_changed_source_fails(self):
        path = self.root / SOURCES["gpu"]
        path.write_text(path.read_text() + "{}\n")
        self.assertEqual(check(self.root), [f"the table of {NOTE} is not reproduced"])

    def test_a_missing_source_fails(self):
        (self.root / SOURCES["ablation"]).unlink()
        self.assertEqual(check(self.root), [f"missing source {SOURCES['ablation']}"])

    def test_an_edited_table_fails(self):
        text = self.note().read_text()
        self.note().write_text(text.replace("45 of 91", "91 of 91", 1))
        self.assertEqual(check(self.root), [f"the table of {NOTE} is not reproduced"])

    def test_an_edit_outside_the_table_passes(self):
        self.note().write_text(self.note().read_text() + "\nA new paragraph.\n")
        self.assertEqual(check(self.root), [])

    def test_a_missing_or_repeated_marker_fails(self):
        text = self.note().read_text()
        for changed in (text.replace(END, ""), text.replace(BEGIN, BEGIN + "\n" + BEGIN)):
            self.note().write_text(changed)
            self.assertEqual(check(self.root), [f"{NOTE} needs each marker once"])

    def test_markers_in_the_wrong_order_fail(self):
        text = self.note().read_text()
        swapped = text.replace(BEGIN, "@").replace(END, BEGIN).replace("@", END)
        self.note().write_text(swapped)
        self.assertEqual(check(self.root), [f"{NOTE}: the end marker comes first"])

    def test_a_missing_note_fails(self):
        self.note().unlink()
        self.assertEqual(check(self.root), [f"missing {NOTE}"])

    def test_a_line_that_is_not_json_fails(self):
        path = self.root / SOURCES["scaling"]
        path.write_text(path.read_text() + "not json\n")
        problems = check(self.root)
        self.assertEqual(len(problems), 1)
        self.assertIn("not JSON", problems[0])


def timing(count, name, sorter, nanoseconds):
    return {"input": name, "manifest": {"count": count}, "sorter": sorter, "elapsed_ns": [nanoseconds]}


class Findings(unittest.TestCase):
    def test_small_sizes_count_only_the_project_sorters_below_one_million(self):
        records = [timing(1_000, "sorted", "std", 10), timing(1_000, "sorted", "parallel-12", 5),
                   timing(1_000, "sorted", "other", 1), timing(1_000_000, "sorted", "std", 10),
                   timing(1_000_000, "sorted", "parallel-12", 20)]
        _, result, _ = small_sizes(records)
        self.assertEqual(result, "Faster than std in 1 of 1 cells from 1,000 to 1,000 keys; "
                                 "12 workers on sorted keys at 1,000,000: speedup 0.50")

    def test_a_tie_with_std_is_not_a_win(self):
        records = [timing(1_000, "sorted", "std", 10), timing(1_000, "sorted", "sequential", 10),
                   timing(1_000_000, "sorted", "std", 10), timing(1_000_000, "sorted", "parallel-12", 10)]
        self.assertIn("in 0 of 1 cells", small_sizes(records)[1])

    def test_a_missing_baseline_is_reported(self):
        with self.assertRaisesRegex(FigureError, "scaling: no 1000 sorted std"):
            small_sizes([timing(1_000, "sorted", "sequential", 10)])

    def test_no_size_below_one_million_is_reported(self):
        with self.assertRaisesRegex(FigureError, "no size below"):
            small_sizes([timing(1_000_000, "sorted", "std", 10)])

    def test_one_thread_counts_only_the_slower_cells(self):
        rows = [{"dtype": "u64", "sorter": "sequential", "verdict": verdict, "speedup": speedup}
                for verdict, speedup in (("slower", 0.5), ("faster", 1.5), ("undecided", 1.0))]
        self.assertEqual(one_thread(rows)[1], "Slower than std on 1 of 3 cells of 1,000,000 keys; speedup 0.50 to 1.50")

    def test_a_size_where_the_gpu_wins_is_not_counted(self):
        records = [{"manifest": {"count": count}, "sorter": sorter, "elapsed_ns": [nanoseconds]}
                   for count, sorter, nanoseconds in ((256, "std", 10), (256, "parallel-12", 30), (256, "gpu", 20),
                                                      (512, "std", 10), (512, "parallel-12", 10), (512, "gpu", 5))]
        self.assertEqual(gpu(records)[1], "GPU slower than std at 1 of 2 sizes and than 12 CPU workers at 0 of 2, "
                                          "from 256 to 512 keys; GPU time over std: 0.50 to 2.00")

    def test_drift_tells_earlier_medians_below_and_above_the_interval(self):
        scaling = [{"input": name, "manifest": {"count": 1_000_000, "dtype": "u64"}, "sorter": "std",
                    "elapsed_ns": [nanoseconds]} for name, nanoseconds in (("a", 5), ("b", 50), ("c", 20))]
        uncertainty = [{"commit": "abc"}] + [
            {"dtype": "u64", "input": name, "sorter": "std", "median_ns": 20, "median_low_ns": 10,
             "median_high_ns": 30} for name in ("a", "b", "c")]
        self.assertEqual(drift(scaling, uncertainty)[1],
                         "Earlier medians inside the intervals of the later run: 1 of 3; outside and faster: 1, "
                         "outside and slower: 1; smallest ratio 0.25")

    def test_twelve_workers_without_a_cell_is_reported(self):
        with self.assertRaisesRegex(FigureError, "no parallel-12 cell"):
            twelve_workers([{"commit": "abc"}])


if __name__ == "__main__":
    unittest.main()
