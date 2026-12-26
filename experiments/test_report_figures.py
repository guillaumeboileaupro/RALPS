"""The figures of the report are reproduced from the raw results of P11 (P12.1)."""
import json
import shutil
import statistics
import tempfile
import unittest
from pathlib import Path

import report_figures
from report_figures import FIGURES, SOURCES, FigureError, check, generate


def record(count, name, sorter, times):
    return {"input": name, "manifest": {"count": count, "dtype": "u64"}, "sorter": sorter, "elapsed_ns": times}


class CommittedFigures(unittest.TestCase):
    def test_the_committed_figures_are_reproduced_byte_for_byte(self):
        self.assertEqual(check(), [])

    def test_two_generations_give_the_same_bytes(self):
        self.assertEqual(generate(), generate())

    def test_the_plotted_values_match_an_independent_reading_of_the_raw_files(self):
        root = report_figures.ROOT
        lines = [json.loads(line) for line in (root / SOURCES["uncertainty"]).read_text().splitlines()]
        cell = next(line for line in lines[1:] if line.get("sorter") == "parallel-12" and line["dtype"] == "f64"
                    and line["input"] == "lognormal")
        table = (root / FIGURES / "uncertainty-parallel-12.csv").read_text().splitlines()
        self.assertIn(f"f64,lognormal,{cell['speedup']:.4f},{cell['speedup_low']:.4f},"
                      f"{cell['speedup_high']:.4f},faster", table)
        # Speedup of 12 workers at 10,000,000 keys, from the raw times of the scaling matrix.
        speedups = []
        medians = {}
        for line in (root / SOURCES["scaling"]).read_text().splitlines():
            row = json.loads(line)
            if "elapsed_ns" in row and row["manifest"]["count"] == 10_000_000:
                medians[(row["input"], row["sorter"])] = statistics.median(row["elapsed_ns"])
        for name in {name for name, _ in medians}:
            speedups.append(medians[(name, "std")] / medians[(name, "parallel-12")])
        expected = (f"10000000,13,{statistics.median(speedups):.4f},{min(speedups):.4f},{max(speedups):.4f}")
        self.assertIn(expected, (root / FIGURES / "scaling-speedup.csv").read_text().splitlines())
        # The ablation counts of the matched ablations note: sampled splitters fastest on 14 of 26 inputs.
        ablation = (root / FIGURES / "ablation-grids.csv").read_text()
        self.assertIn("sampled-splitters,26,1.0000,1.0000,1.2641,14", ablation)
        self.assertIn("45 of 91 inside", (root / FIGURES / "run-drift.svg").read_text())


class BrokenInputs(unittest.TestCase):
    def setUp(self):
        self.root = Path(tempfile.mkdtemp())
        for path in list(SOURCES.values()) + [FIGURES]:
            target = self.root / path
            target.parent.mkdir(parents=True, exist_ok=True)
            source = report_figures.ROOT / path
            if source.is_dir():
                shutil.copytree(source, target)
            else:
                shutil.copyfile(source, target)

    def tearDown(self):
        shutil.rmtree(self.root)

    def test_a_copy_of_the_repository_passes(self):
        self.assertEqual(check(self.root), [])

    def test_a_changed_source_fails(self):
        path = self.root / SOURCES["ablation"]
        path.write_text(path.read_text().replace("1", "2", 1))
        self.assertEqual(check(self.root), [f"source {SOURCES['ablation']} differs from the manifest"])

    def test_a_missing_source_fails(self):
        (self.root / SOURCES["scaling"]).unlink()
        self.assertEqual(check(self.root), [f"missing source {SOURCES['scaling']}"])

    def test_an_edited_or_missing_or_extra_figure_fails(self):
        figure = self.root / FIGURES / "run-drift.svg"
        figure.write_text(figure.read_text().replace("45 of 91", "91 of 91"))
        (self.root / FIGURES / "ablation-grids.csv").unlink()
        (self.root / FIGURES / "old.svg").write_text("<svg/>")
        self.assertEqual(check(self.root), [
            f"missing {FIGURES / 'ablation-grids.csv'}",
            f"{FIGURES / 'run-drift.svg'} is not reproduced",
            f"unexpected {FIGURES / 'old.svg'}",
        ])

    def test_a_missing_manifest_fails(self):
        (self.root / FIGURES / "manifest.json").unlink()
        self.assertEqual(check(self.root), [f"missing {FIGURES / 'manifest.json'}"])


class Rows(unittest.TestCase):
    def test_scaling_needs_both_sorters_of_every_input(self):
        rows = report_figures.scaling_rows([
            record(10, "a", "std", [4, 4, 4]), record(10, "a", "parallel-12", [2, 2, 2]),
            record(10, "b", "std", [3]), record(10, "b", "parallel-12", [6]),
            {"input": "a", "count": 100, "not_run": {}},
        ])
        self.assertEqual(rows, [{"keys": 10, "inputs": 2, "median": 1.25, "lowest": 0.5, "highest": 2.0}])
        with self.assertRaisesRegex(FigureError, "b at 10 keys has no parallel-12"):
            report_figures.scaling_rows([record(10, "a", "std", [1]), record(10, "a", "parallel-12", [1]),
                                         record(10, "b", "std", [1])])
        with self.assertRaisesRegex(FigureError, "no timing"):
            report_figures.scaling_rows([{"input": "a", "count": 100, "not_run": {}}])

    def test_ablation_ratios_are_over_the_fastest_grid(self):
        times = {"union": 20, "linear": 10, "geometric": 40, "sampled-splitters": 30, "prefix": 50, "ralps": 15,
                 "std": 5}
        records = [{"key": "u64", "input": "a", "sorter": sorter, "elapsed_ns": [time]}
                   for sorter, time in times.items()]
        rows = {row["sorter"]: row for row in report_figures.ablation_rows(records)}
        self.assertEqual(rows["linear"]["median"], 1.0)
        self.assertEqual(rows["linear"]["fastest_on"], 1)
        self.assertEqual(rows["union"]["median"], 2.0)
        self.assertEqual(rows["std"]["median"], 0.5)
        with self.assertRaisesRegex(FigureError, "u64 a has no prefix"):
            report_figures.ablation_rows([row for row in records if row["sorter"] != "prefix"])

    def test_drift_needs_the_earlier_cell(self):
        later = [{"source": "x"},
                 {"dtype": "u64", "input": "a", "sorter": "std", "median_ns": 10.0, "median_low_ns": 9,
                  "median_high_ns": 12},
                 {"dtype": "f64", "input": "a", "sorter": "std", "median_ns": 1.0, "median_low_ns": 1,
                  "median_high_ns": 1}]
        earlier = [record(1_000_000, "a", "std", [8, 8, 8])]
        self.assertEqual(report_figures.drift_rows(earlier, later),
                         [{"sorter": "std", "input": "a", "ratio": 0.8, "inside": False}])
        # An f64 cell of the earlier run is not compared; a median above the interval is outside too.
        f64 = {"input": "a", "manifest": {"count": 1_000_000, "dtype": "f64"}, "sorter": "std", "elapsed_ns": [11]}
        self.assertEqual(report_figures.drift_rows(earlier + [f64], later)[0]["ratio"], 0.8)
        inside = report_figures.drift_rows([record(1_000_000, "a", "std", [11])], later)[0]
        above = report_figures.drift_rows([record(1_000_000, "a", "std", [13])], later)[0]
        self.assertEqual((inside["inside"], above["inside"]), (True, False))
        with self.assertRaisesRegex(FigureError, "no a std at 1000000 keys"):
            report_figures.drift_rows([record(1000, "a", "std", [8])], later)

    def test_a_line_that_is_not_json_is_refused(self):
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "raw.jsonl"
            path.write_text('{"a":1}\n{broken\n')
            with self.assertRaisesRegex(FigureError, "raw.jsonl:2: not JSON"):
                report_figures.read_jsonl(path)


if __name__ == "__main__":
    unittest.main()
