"""The commands and the manifest of the raw results describe the files of docs/validation (P12.4)."""
import gzip
import hashlib
import json
import shutil
import subprocess
import tempfile
import unittest
from pathlib import Path

import raw_manifest
from raw_manifest import BEGIN, END, MANIFEST, NOTE, RAW, build, check, history, raw_files, table

ROOT = raw_manifest.ROOT


def manifest():
    return json.loads((ROOT / MANIFEST).read_text())


def entry(name):
    return next(item for item in manifest() if item["path"] == f"{RAW}/{name}")


def full_history():
    result = subprocess.run(["git", "-C", str(ROOT), "rev-parse", "--is-shallow-repository"],
                            capture_output=True, text=True)
    return result.stdout.strip() == "false"


class CommittedManifest(unittest.TestCase):
    def test_the_manifest_and_the_table_hold(self):
        self.assertEqual(check(), [])

    def test_every_raw_file_has_one_entry(self):
        self.assertEqual(sorted(item["path"] for item in manifest()), raw_files(ROOT))
        self.assertEqual(len(raw_files(ROOT)), 22)

    def test_two_entries_match_an_independent_reading_of_the_files(self):
        data = (ROOT / RAW / "p11-1-correctness-matrix.jsonl.gz").read_bytes()
        lines = gzip.decompress(data).decode().splitlines()
        gz = entry("p11-1-correctness-matrix.jsonl.gz")
        self.assertEqual((gz["sha256"], gz["bytes"], gz["lines"]), (hashlib.sha256(data).hexdigest(), len(data),
                                                                    len(lines)))
        self.assertEqual(gz["commit"], json.loads(lines[0])["commit"])
        derived = entry("p11-5-uncertainty.jsonl")
        header = json.loads((ROOT / derived["path"]).read_text().splitlines()[0])
        self.assertEqual(header["source"], derived["source"])
        self.assertEqual(header["source_commit"], entry("p11-4-raw-timings.jsonl")["commit"])

    def test_a_rebuild_gives_the_committed_manifest(self):
        self.assertEqual(build(ROOT, manifest()), manifest())

    @unittest.skipUnless(full_history(), "needs a full clone; CI clones one commit")
    def test_each_commit_holds_its_program(self):
        self.assertEqual(history(), [])


class Copy(unittest.TestCase):
    """A copy of the raw files, notes, programs and manifest, to change one at a time."""

    def setUp(self):
        self.directory = tempfile.TemporaryDirectory()
        self.root = Path(self.directory.name)
        paths = {Path(MANIFEST), Path(NOTE)} | {Path(name) for name in raw_files(ROOT)}
        for item in manifest():
            paths |= {Path(item["program"]), Path(item["note"])}
        for path in paths:
            (self.root / path).parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(ROOT / path, self.root / path)

    def tearDown(self):
        self.directory.cleanup()

    def change(self, change):
        """Change the manifest and write the table it gives, so only the change is checked."""
        entries = manifest()
        change(entries)
        (self.root / MANIFEST).write_text(json.dumps(entries, indent=1) + "\n")
        note = self.root / NOTE
        before, _, after = raw_manifest.split(note.read_text())
        note.write_text(before + table(entries) + after)

    def at(self, entries, name):
        return next(item for item in entries if item["path"] == f"{RAW}/{name}")

    def test_an_unchanged_copy_passes(self):
        self.assertEqual(check(self.root), [])

    def test_a_raw_file_without_an_entry_fails(self):
        shutil.copyfile(self.root / RAW / "p10-5-gpu-crossover.jsonl", self.root / RAW / "p12-9-extra.jsonl")
        self.assertEqual(check(self.root), [f"{RAW}/p12-9-extra.jsonl: no entry in the manifest"])

    def test_an_entry_without_a_file_fails(self):
        (self.root / RAW / "p08-5-cache-bandwidth.jsonl").unlink()
        self.assertEqual(check(self.root), [f"{RAW}/p08-5-cache-bandwidth.jsonl: no such raw file"])

    def test_a_repeated_entry_fails(self):
        self.change(lambda entries: entries.append(dict(entries[0])))
        self.assertEqual(check(self.root), [f"{RAW}/p07-6-scaling-1m.jsonl: repeated entry"])

    def test_a_changed_raw_file_fails(self):
        path = self.root / RAW / "p10-5-gpu-crossover.jsonl"
        path.write_text(path.read_text() + "{}\n")
        problems = check(self.root)
        self.assertEqual([problem.split(" is ")[0] for problem in problems],
                         [f"{RAW}/p10-5-gpu-crossover.jsonl: {key}" for key in ("sha256", "bytes", "lines")])

    def test_a_commit_that_differs_from_the_header_fails(self):
        self.change(lambda entries: self.at(entries, "p11-3-ablation-matrix.jsonl").update(commit="0" * 40))
        self.assertEqual(len(check(self.root)), 1)
        self.assertIn("ablation-matrix.jsonl: commit is '0000", check(self.root)[0])

    def test_a_wrong_tree_change_fails(self):
        self.change(lambda entries: self.at(entries, "p08-3-cells-after-1m.jsonl").update(changes=False))
        self.assertEqual(check(self.root), [f"{RAW}/p08-3-cells-after-1m.jsonl: changes is False, the file gives True"])

    def test_a_missing_program_fails(self):
        (self.root / "crates/ralps-bench/src/bin/cache_profile.rs").unlink()
        self.assertEqual(check(self.root), [f"{RAW}/p08-5-cache-bandwidth.jsonl: missing program "
                                            "crates/ralps-bench/src/bin/cache_profile.rs"])

    def test_a_command_of_another_program_or_without_release_fails(self):
        for old, new in (("--bin gpu_crossover", "--bin gpu_costs"), ("--release ", ""), ("--locked ", "")):
            with self.subTest(old=old):
                self.tearDown()
                self.setUp()
                self.change(lambda entries: self.at(entries, "p10-5-gpu-crossover.jsonl").update(
                    command=self.at(entries, "p10-5-gpu-crossover.jsonl")["command"].replace(old, new)))
                self.assertEqual(check(self.root), [f"{RAW}/p10-5-gpu-crossover.jsonl: the command does not run "
                                                    "gpu_crossover with --release and --locked"])

    def test_a_command_that_writes_another_file_fails(self):
        self.change(lambda entries: self.at(entries, "p08-1-profile-1m.jsonl").update(
            command=self.at(entries, "p08-1-profile-1m.jsonl")["command"].replace("profile-1m", "profile-10m")))
        self.assertEqual(check(self.root), [f"{RAW}/p08-1-profile-1m.jsonl: the command does not write "
                                            f"{RAW}/p08-1-profile-1m.jsonl"])

    def test_a_compressed_file_is_written_before_it_is_compressed(self):
        self.change(lambda entries: self.at(entries, "p11-1-correctness-matrix.jsonl.gz").update(
            command="cargo run --release --locked -p ralps-bench --bin correctness_matrix -- other.jsonl"))
        self.assertEqual(check(self.root), [f"{RAW}/p11-1-correctness-matrix.jsonl.gz: the command does not write "
                                            f"{RAW}/p11-1-correctness-matrix.jsonl"])

    def test_a_note_that_does_not_link_the_file_fails(self):
        note = self.root / "docs/research/25-scaling-matrix.md"
        note.write_text(note.read_text().replace("validation/p11-2-default-allocator-1m.jsonl)", "x)"))
        self.assertEqual(check(self.root), [f"{RAW}/p11-2-default-allocator-1m.jsonl: "
                                            "docs/research/25-scaling-matrix.md does not link it"])

    def test_a_missing_note_fails(self):
        (self.root / "docs/research/18-cache-bandwidth.md").unlink()
        self.assertEqual(check(self.root), [f"{RAW}/p08-5-cache-bandwidth.jsonl: missing note "
                                            "docs/research/18-cache-bandwidth.md"])

    def test_a_derived_file_needs_its_source(self):
        name = f"{RAW}/p11-5-uncertainty.jsonl"
        cases = [
            (lambda entries: self.at(entries, "p11-5-uncertainty.jsonl").pop("source"),
             f"{name}: the header names the source '{RAW}/p11-4-raw-timings.jsonl', the entry None"),
            (lambda entries: self.at(entries, "p11-5-uncertainty.jsonl").update(
                source=f"{RAW}/p11-3-ablation-matrix.jsonl"),
             f"{name}: the header names the source '{RAW}/p11-4-raw-timings.jsonl', the entry "
             f"'{RAW}/p11-3-ablation-matrix.jsonl'"),
            (lambda entries: entries.remove(self.at(entries, "p11-4-raw-timings.jsonl")),
             f"{name}: its source {RAW}/p11-4-raw-timings.jsonl is not in the manifest"),
            (lambda entries: self.at(entries, "p11-4-raw-timings.jsonl").update(commit="1" * 40),
             f"{name}: the source commit of the header differs from the manifest"),
        ]
        for change, problem in cases:
            with self.subTest(problem=problem):
                self.tearDown()
                self.setUp()
                self.change(change)
                self.assertIn(problem, check(self.root))

    def test_a_measured_file_has_no_source(self):
        self.change(lambda entries: self.at(entries, "p11-3-ablation-matrix.jsonl").update(source="x"))
        self.assertEqual(check(self.root), [f"{RAW}/p11-3-ablation-matrix.jsonl: a measured file has no source"])

    def test_an_unknown_or_missing_field_fails(self):
        self.change(lambda entries: entries[0].update(seed=1))
        self.assertEqual(check(self.root), [f"{RAW}/p07-6-scaling-1m.jsonl: unknown fields ['seed'], "
                                            "missing fields []"])

    def test_a_missing_field_fails(self):
        self.change(lambda entries: entries[0].pop("command"))
        self.assertEqual(check(self.root), [f"{RAW}/p07-6-scaling-1m.jsonl: unknown fields [], "
                                            "missing fields ['command']"])

    def test_a_short_program_commit_fails(self):
        self.change(lambda entries: entries[0].update(program_commit="d592a04"))
        self.assertEqual(check(self.root), [f"{RAW}/p07-6-scaling-1m.jsonl: program_commit is not a full commit id"])

    def test_an_edited_table_fails(self):
        note = self.root / NOTE
        note.write_text(note.read_text().replace("| clean |", "| changed |", 1))
        self.assertEqual(check(self.root), [f"the table of {NOTE} is not reproduced"])

    def test_a_missing_or_repeated_marker_fails(self):
        for old, new in ((END, ""), (BEGIN, BEGIN + "\n" + BEGIN)):
            with self.subTest(new=new):
                self.tearDown()
                self.setUp()
                note = self.root / NOTE
                note.write_text(note.read_text().replace(old, new, 1))
                self.assertEqual(check(self.root), [f"{NOTE} needs each marker once"])

    def test_markers_in_the_wrong_order_fail(self):
        note = self.root / NOTE
        note.write_text(note.read_text().replace(BEGIN, "@").replace(END, BEGIN).replace("@", END))
        self.assertEqual(check(self.root), [f"{NOTE}: the end marker comes first"])

    def test_a_missing_manifest_fails(self):
        (self.root / MANIFEST).unlink()
        self.assertEqual(check(self.root), [f"missing {MANIFEST}"])

    def test_a_raw_file_without_a_header_fails(self):
        path = self.root / RAW / "p08-5-cache-bandwidth.jsonl"
        path.write_text("[]\n" + path.read_text())
        problems = check(self.root)
        self.assertIn(f"{RAW}/p08-5-cache-bandwidth.jsonl: no header", problems)


@unittest.skipUnless(full_history(), "needs a full clone; CI clones one commit")
class History(unittest.TestCase):
    def check_with(self, change):
        directory = tempfile.TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        root = Path(directory.name)
        subprocess.run(["git", "clone", "-q", "--no-checkout", str(ROOT), str(root)], check=True)
        (root / MANIFEST).parent.mkdir(parents=True)
        entries = manifest()
        change(entries)
        (root / MANIFEST).write_text(json.dumps(entries, indent=1) + "\n")
        return history(root)

    def test_a_clone_of_the_history_passes(self):
        self.assertEqual(self.check_with(lambda entries: None), [])

    def test_a_program_absent_from_its_commit_fails(self):
        problems = self.check_with(lambda entries: entries[0].pop("program_commit"))
        self.assertEqual(problems, [f"{RAW}/p07-6-scaling-1m.jsonl: commit 16207e3 has no "
                                    "crates/ralps-bench/src/bin/worker_scaling.rs"])

    def test_an_unknown_commit_fails(self):
        problems = self.check_with(lambda entries: entries[0].update(commit="f" * 40))
        self.assertEqual(problems, [f"{RAW}/p07-6-scaling-1m.jsonl: commit {'f' * 40} is not in the history"])

    def test_a_program_commit_that_does_not_descend_fails(self):
        # p08-1 ran on 70a8f96; d592a04 is older.
        problems = self.check_with(lambda entries: entries[2].update(program_commit=entries[0]["program_commit"]))
        self.assertIn(f"{RAW}/p08-1-profile-1m.jsonl: program commit d592a04 does not descend from 70a8f96",
                      problems)

    def test_a_program_commit_that_changes_the_sort_code_fails(self):
        later = subprocess.run(["git", "-C", str(ROOT), "rev-parse", "cf6d171"], capture_output=True, text=True)
        problems = self.check_with(lambda entries: entries[0].update(program_commit=later.stdout.strip()))
        self.assertEqual(problems, [f"{RAW}/p07-6-scaling-1m.jsonl: the sort code changed between 16207e3 and "
                                    "cf6d171"])

    def test_a_shallow_clone_is_reported(self):
        directory = tempfile.TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        root = Path(directory.name)
        subprocess.run(["git", "clone", "-q", "--depth", "1", f"file://{ROOT}", str(root)], check=True)
        self.assertEqual(history(root), ["the history is shallow or missing: --history needs a full clone"])

if __name__ == "__main__":
    unittest.main()
