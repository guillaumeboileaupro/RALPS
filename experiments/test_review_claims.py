"""The claims of the top documents are checked against the raw files (P12.3)."""
import gzip
import json
import shutil
import statistics
import tempfile
import unittest
from pathlib import Path

import review_claims
from review_claims import BEGIN, END, NOTE, RAW, REGISTER, check, documents, flat, table

ROOT = review_claims.ROOT


def register():
    return json.loads((ROOT / REGISTER).read_text())


def claim(name):
    return next(entry for entry in register() if entry["id"] == name)


class CommittedRegister(unittest.TestCase):
    def test_every_claim_holds_and_the_table_is_reproduced(self):
        self.assertEqual(check(), [])

    def test_the_numbers_match_an_independent_reading_of_the_raw_files(self):
        # C05: the GPU over std on sorted keys, from the raw times of P09.7.
        times = {}
        for line in (ROOT / RAW["baselines"]).read_text().splitlines():
            row = json.loads(line)
            if "elapsed_ns" in row and row["input"] == "sorted":
                times[row["sorter"]] = statistics.median(row["elapsed_ns"])
        self.assertIn(f"{times['gpu'] / times['std']:.0f} times on sorted keys", claim("C05")["text"])
        # C09: the inputs where sampled splitters are the fastest grid, from the raw times of P11.3.
        grids = ["union", "linear", "geometric", "sampled-splitters", "prefix"]
        cells = {}
        for line in (ROOT / RAW["ablation"]).read_text().splitlines():
            row = json.loads(line)
            if "elapsed_ns" in row and row["sorter"] in grids:
                cells.setdefault((row["key"], row["input"]), {})[row["sorter"]] = statistics.median(row["elapsed_ns"])
        sampled = sum(min(grids, key=times.get) == "sampled-splitters" for times in cells.values())
        self.assertIn(f"fastest on {sampled} of {len(cells)} inputs", claim("C09")["text"])

    def test_the_review_note_is_not_a_reviewed_document(self):
        self.assertNotIn(NOTE, documents(ROOT))
        self.assertIn(Path("README.md"), documents(ROOT))

    def test_white_space_and_line_breaks_are_ignored(self):
        self.assertEqual(flat("a  b\n c\t"), "a b c")


class Copy(unittest.TestCase):
    """A copy of the documents, the register and the raw files, to change one at a time."""

    def setUp(self):
        self.directory = tempfile.TemporaryDirectory()
        self.root = Path(self.directory.name)
        claims = register()
        paths = {Path(entry["file"]) for entry in claims} | set(RAW.values()) | {REGISTER, NOTE}
        paths |= {Path(path) for entry in claims for path in entry["evidence"]} | set(documents(ROOT))
        for path in paths:
            (self.root / path).parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(ROOT / path, self.root / path)

    def tearDown(self):
        self.directory.cleanup()

    def edit(self, path, old, new):
        full = self.root / path
        text = full.read_text()
        self.assertIn(old, text)
        full.write_text(text.replace(old, new, 1))

    def change_register(self, change):
        claims = register()
        change(claims)
        (self.root / REGISTER).write_text(json.dumps(claims, indent=1) + "\n")
        note = self.root / NOTE
        before, _, after = review_claims.split(note.read_text())
        note.write_text(before + table(claims) + after)

    def test_an_unchanged_copy_passes(self):
        self.assertEqual(check(self.root), [])

    def test_an_edited_claim_fails(self):
        self.edit("METHOD.md", "This does not prove novelty.", "This proves novelty.")
        self.assertEqual(check(self.root), ["C11: the claim no longer occurs in METHOD.md"])

    def test_a_claim_wrapped_on_another_line_passes(self):
        self.edit("METHOD.md", "This does not prove novelty.", "This does not\nprove novelty.")
        self.assertEqual(check(self.root), [])

    def test_a_replaced_text_that_comes_back_fails(self):
        self.edit("docs/research/14-worker-scaling.md", "\n", "\nThe GPU engine is not implemented.\n")
        self.assertEqual(check(self.root),
                         ["C04: the replaced text still occurs in docs/research/14-worker-scaling.md"])

    def test_a_number_the_raw_files_do_not_give_fails(self):
        self.edit("README.md", "by up to 1.71 times", "by up to 1.81 times")
        self.change_register(lambda claims: claims[7].update(text=claims[7]["text"].replace("1.71", "1.81")))
        self.assertEqual(check(self.root), ["C08: the raw files give '1.71 times', not in the claim"])

    def test_a_failed_correctness_cell_refutes_the_claims(self):
        path = self.root / RAW["correctness"]
        with gzip.open(str(path), "rt") as stream:
            lines = stream.read().splitlines()
        index = next(number for number, line in enumerate(lines) if '"valid":true' in line)
        lines[index] = lines[index].replace('"valid":true', '"valid":false')
        with gzip.open(str(path), "wt") as stream:
            stream.write("\n".join(lines) + "\n")
        self.assertEqual(check(self.root), ["C07: correctness: 1 of 22176 cells failed",
                                            "C17: correctness: 1 of 22176 cells failed"])

    def test_a_gpu_faster_at_one_size_refutes_the_crossover_claims(self):
        path = self.root / RAW["crossover"]
        rows = [json.loads(line) for line in path.read_text().splitlines()]
        for row in rows:
            if "elapsed_ns" in row and row["sorter"] == "gpu" and row["manifest"]["count"] == 256:
                row["elapsed_ns"] = [1] * len(row["elapsed_ns"])
        path.write_text("".join(json.dumps(row) + "\n" for row in rows))
        problems = check(self.root)
        self.assertIn("C04: crossover: the GPU is not slower at every size", problems)
        self.assertIn("C06: crossover: the GPU is not slower at every size", problems)

    def rewrite(self, name, change):
        path = self.root / RAW[name]
        rows = [json.loads(line) for line in path.read_text().splitlines()]
        for row in rows:
            change(row)
        path.write_text("".join(json.dumps(row) + "\n" for row in rows))

    def test_a_gpu_faster_than_only_one_cpu_sorter_refutes_the_crossover(self):
        # 256 keys: std 0.003 ms, 12 workers 0.010 ms; 1,048,576 keys: std 23.6 ms, 12 workers 14.5 ms.
        for count, gpu_ns in ((256, 6_000), (1_048_576, 19_000_000)):
            with self.subTest(count=count):
                self.tearDown()
                self.setUp()
                self.rewrite("crossover", lambda row: row.update(elapsed_ns=[gpu_ns] * 10)
                             if "elapsed_ns" in row and row["sorter"] == "gpu"
                             and row["manifest"]["count"] == count else None)
                self.assertIn("C06: crossover: the GPU is not slower at every size", check(self.root))

    def test_the_inputs_that_win_and_the_size_they_win_from_are_checked(self):
        # Codex, PR #87: the claim said spread inputs only, but constant keys win at 10,000,000 keys.
        def slow(row):
            if "elapsed_ns" in row and row["sorter"] == "parallel-12" and row["input"] == "constant":
                row["elapsed_ns"] = [10 ** 12] * len(row["elapsed_ns"])
        self.rewrite("scaling", slow)
        problems = check(self.root)
        winners = "'five inputs (exponential, log-uniform, lognormal, normal and uniform keys)'"
        self.assertIn(f"C03: the raw files give {winners}, not in the claim", problems)
        self.assertIn(f"C08: the raw files give {winners}, not in the claim", problems)

    def test_a_win_below_the_stated_size_is_reported(self):
        def fast(row):
            if "elapsed_ns" in row and row["sorter"] == "parallel-12" and row["manifest"]["count"] == 100_000:
                row["elapsed_ns"] = [1] * len(row["elapsed_ns"])
        self.rewrite("scaling", fast)
        self.assertEqual(check(self.root), ["C03: the raw files give 'only from 100,000 keys', not in the claim"])

    def test_no_win_of_twelve_workers_refutes_the_scaling_claims(self):
        def slow(row):
            if "elapsed_ns" in row and row["sorter"] == "parallel-12":
                row["elapsed_ns"] = [10 ** 12] * len(row["elapsed_ns"])
        self.rewrite("scaling", slow)
        problems = check(self.root)
        self.assertIn("C03: scaling: 12 workers never beat std", problems)
        self.assertIn("C08: scaling: 12 workers never beat std", problems)

    def test_a_gpu_faster_than_std_on_one_input_refutes_the_baselines(self):
        self.rewrite("baselines", lambda row: row.update(elapsed_ns=[1] * 10)
                     if row.get("sorter") == "gpu" and row.get("input") == "uniform" else None)
        self.assertIn("C05: baselines: no sorted input, or the GPU is not slower everywhere", check(self.root))

    def test_a_union_grid_as_fast_as_sampled_splitters_refutes_the_ablation(self):
        self.rewrite("ablation", lambda row: row.update(elapsed_ns=[1] * 10)
                     if row.get("sorter") == "union" else None)
        self.assertIn("C18: ablation: sampled splitters do not beat the union grid", check(self.root))

    def test_no_drift_refutes_the_claim_on_intervals(self):
        self.rewrite("uncertainty", lambda row: row.update(median_low_ns=0, median_high_ns=10 ** 15)
                     if "median_ns" in row else None)
        self.assertEqual(check(self.root), ["C12: drift: every earlier median lies inside the later interval"])

    def test_a_missing_evidence_file_fails(self):
        (self.root / "docs/research/13-prior-art.md").unlink()
        self.assertEqual(check(self.root), ["C11: missing evidence docs/research/13-prior-art.md"])

    def test_a_missing_raw_file_fails(self):
        (self.root / RAW["baselines"]).unlink()
        missing = f"missing raw file {RAW['baselines']}"
        self.assertEqual(check(self.root), [f"C05: {missing}", f"C13: {missing}",
                                            f"C14: missing evidence {RAW['baselines']}", f"C14: {missing}",
                                            f"C16: {missing}"])

    def test_an_unknown_verdict_fails(self):
        self.change_register(lambda claims: claims[0].update(verdict="plausible"))
        self.assertEqual(check(self.root), ["C01: verdict 'plausible' is not one of ['supported', 'corrected']"])

    def test_a_replaced_text_on_a_supported_claim_fails(self):
        self.change_register(lambda claims: claims[0].update(old="no such text"))
        self.assertEqual(check(self.root), ["C01: only a corrected claim replaces a text"])

    def test_an_unknown_or_missing_field_fails(self):
        self.change_register(lambda claims: claims[0].update(source="x"))
        self.assertEqual(check(self.root), ["C01: unknown fields ['source'], missing fields []"])

    def test_a_missing_field_fails(self):
        self.change_register(lambda claims: claims[0].pop("reason"))
        self.assertEqual(check(self.root), ["C01: unknown fields [], missing fields ['reason']"])

    def test_a_repeated_id_fails(self):
        self.change_register(lambda claims: claims[1].update(id="C01"))
        self.assertEqual(check(self.root), ["C01: repeated id"])

    def test_a_check_without_facts_fails(self):
        self.change_register(lambda claims: claims[2].pop("facts"))
        self.assertEqual(check(self.root), ["C03: a check needs its facts, and facts their check"])

    def test_an_unknown_check_or_fact_fails(self):
        def change(claims):
            claims[2].update(check="speed")
            claims[3].update(facts=["sizes", "speed"])
        self.change_register(change)
        self.assertEqual(check(self.root), ["C03: unknown check speed",
                                            "C04: the raw files give '256 to 2,097,152 keys', not in the claim",
                                            "C04: check crossover has no fact speed"])

    def test_an_edited_table_fails(self):
        self.edit(str(NOTE), "| supported |", "| corrected |")
        self.assertEqual(check(self.root), [f"the table of {NOTE} is not reproduced"])

    def test_a_missing_or_repeated_marker_fails(self):
        for old, new in ((END, ""), (BEGIN, BEGIN + "\n" + BEGIN)):
            with self.subTest(new=new):
                self.tearDown()
                self.setUp()
                self.edit(str(NOTE), old, new)
                self.assertEqual(check(self.root), [f"{NOTE} needs each marker once"])

    def test_markers_in_the_wrong_order_fail(self):
        text = (self.root / NOTE).read_text()
        (self.root / NOTE).write_text(text.replace(BEGIN, "@").replace(END, BEGIN).replace("@", END))
        self.assertEqual(check(self.root), [f"{NOTE}: the end marker comes first"])

    def test_a_register_that_is_not_json_fails(self):
        (self.root / REGISTER).write_text("[")
        self.assertEqual(len(check(self.root)), 1)
        self.assertIn("not JSON", check(self.root)[0])


if __name__ == "__main__":
    unittest.main()
