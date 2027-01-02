import pathlib
import unittest

from scripts.phase_guard import (
    branch_task, document_errors, newly_started, parse_phases, parse_tasks, start_errors,
)

ROOT = pathlib.Path(__file__).resolve().parent.parent
NAMES = {"P02": "Workspace", "P03": "Generators", "P04": "Profiling", "P05": "Scatter"}
NEEDS = {"P02": "none", "P03": "P02", "P04": "P03", "P05": "P04"}
CLASSES = {"done": "done", "in progress": "active", "suspended": "suspended", "not started": "open"}


def todo(checked, needs=None):
    """Build a TODO with six tasks per phase. A task ending in "~" has only its first step checked."""
    lines = []
    for phase, name in NAMES.items():
        lines += [f"## {phase} - {name}", f"Dependencies: {(needs or NEEDS)[phase]}; target x."]
        for number in range(1, 7):
            task = f"{phase}.{number}"
            done = task in checked or phase in checked
            first = done or task + "~" in checked
            lines += [f"- [{'x' if done else ' '}] {task} Name"]
            lines += [f"  - [{'x' if state else ' '}] Step." for state in (first, done)]
    return "\n".join(lines)


def plan(statuses, needs=None, edges=None):
    lines = ["```mermaid", "flowchart TD"]
    for phase, status in zip(NAMES, statuses):
        lines.append(f'    {phase}["{phase} - {NAMES[phase]}<br/>{status}"]:::{CLASSES[status]}')
    for start, end in edges or [("P02", "P03"), ("P03", "P04"), ("P04", "P05")]:
        lines.append(f"    {start} --> {end}")
    lines.append("```")
    for phase, name in NAMES.items():
        needed = (needs or NEEDS)[phase]
        lines += [f"## {phase} - {name}", f"Dependencies: {needed}. Target: x."]
        lines += [f"### {phase}.1 Name", f"- Prerequisite: {needed} evidence reviewed."]
    return "\n".join(lines) + "\n"


EARLY = {"P02", "P04.1", "P04.2", "P04.3", "P04.4"}
NOW = ("done", "not started", "suspended", "not started")


class PhaseGuardTests(unittest.TestCase):
    def start(self, task, checked):
        return start_errors(task, parse_phases(plan(NOW)), parse_tasks(todo(checked)))

    def test_repository_documents_are_consistent(self):
        texts = [(ROOT / name).read_text(encoding="utf-8") for name in ("DEV_PLAN.md", "TODO.md")]
        self.assertEqual(document_errors(*texts), [])
        phases = parse_phases(texts[0])
        self.assertEqual(len(phases), 15)
        self.assertEqual(phases["P04"][1], {"P03"})
        self.assertEqual(phases["P13"][1], {"P12"})
        self.assertEqual(phases["P14"][1], {"P13"})
        self.assertEqual(phases["P15"][1], {"P14"})

    def test_allowed_transitions(self):
        self.assertEqual(self.start("P03.1", EARLY), [])
        self.assertEqual(self.start("P04.5", EARLY | {"P03"}), [])
        self.assertEqual(self.start("P05.1", {"P02", "P03", "P04"}), [])

    def test_forbidden_transitions(self):
        self.assertIn("P03", self.start("P04.5", EARLY)[0])
        self.assertIn("P03", self.start("P04.5", EARLY | {"P03.1", "P03.2", "P03.3", "P03.4", "P03.5", "P03.6~"})[0])
        # P04 alone is not enough: P03 is an indirect prerequisite of P05.
        self.assertIn("P03", self.start("P05.1", {"P02", "P04"})[0])
        self.assertIn("unknown", self.start("P04.9", EARLY)[0])

    def test_prerequisites_must_be_complete_on_main(self):
        # One change checks the rest of P03 and starts P04.5. It is consistent, but P03 is not merged.
        resumed = ("done", "done", "in progress", "not started")
        proposed = todo(EARLY | {"P03", "P04.5~"})
        self.assertEqual(document_errors(plan(resumed), proposed), [])
        phases, tasks = parse_phases(plan(resumed)), parse_tasks(proposed)
        for merged, expected in ((EARLY, 1), (EARLY | {"P03"}, 0)):
            base = parse_tasks(todo(merged))
            self.assertIn("P04.5", newly_started(tasks, base))
            self.assertEqual(len(start_errors("P04.5", phases, tasks, base)), expected)
        # Evidence that is already on main is not a new start.
        self.assertEqual(newly_started(tasks, tasks), [])

    def test_existing_p04_evidence_stays_valid(self):
        self.assertEqual(document_errors(plan(NOW), todo(EARLY)), [])

    def test_new_p04_evidence_is_rejected_while_p03_is_open(self):
        for checked in ("P04.5", "P04.5~"):
            errors = document_errors(plan(NOW), todo(EARLY | {checked}))
            self.assertEqual(errors, ["TODO.md: P04.5: prerequisite phase not complete: P03"])

    def test_statuses_follow_the_checklist(self):
        active = ("done", "in progress", "suspended", "not started")
        checked = todo(EARLY | {"P03.1~"})
        self.assertEqual(document_errors(plan(active), checked), [])
        self.assertEqual(len(document_errors(plan(NOW), checked)), 1)
        resumed = ("done", "done", "in progress", "not started")
        self.assertEqual(document_errors(plan(resumed), todo(EARLY | {"P03"})), [])

    def test_diagram_divergence_is_rejected(self):
        missing = plan(NOW, edges=[("P02", "P03"), ("P04", "P05")])
        self.assertEqual(document_errors(missing, todo(EARLY)), ["Roadmap: missing edge P03 --> P04"])
        extra = plan(NOW).replace("    P02 --> P03\n", "    P02 --> P03\n    P02 --> P04\n")
        self.assertEqual(document_errors(extra, todo(EARLY)), ["Roadmap: unexpected edge P02 --> P04"])
        chained = plan(NOW).replace("    P02 --> P03\n", "    P02 --> P03 --> P05\n")
        self.assertEqual(len(document_errors(chained, todo(EARLY))), 2)
        self.assertTrue(document_errors(plan(NOW).replace("mermaid", "text"), todo(EARLY)))

    def test_document_divergence_is_rejected(self):
        old = dict(NEEDS, P04="P02")
        self.assertIn("TODO.md: name or dependencies of P04", document_errors(plan(NOW), todo(EARLY, old))[0])
        stale = plan(NOW).replace("- Prerequisite: P03", "- Prerequisite: P02")
        self.assertIn("prerequisite of P04.1", document_errors(stale, todo(EARLY))[0])
        broken = plan(NOW).replace("Dependencies: P03.", "Dependencies: P03, maybe.")
        self.assertIn("P04 has no valid Dependencies line", document_errors(broken, todo(EARLY))[0])

    def test_cycles_are_rejected(self):
        needs = dict(NEEDS, P02="P05")
        errors = document_errors(plan(NOW, needs), todo(set(), needs))
        self.assertIn("DEV_PLAN.md: P02 depends on itself", errors)

    def test_branch_names(self):
        self.assertEqual(branch_task("feat/p04-5-union-counts"), "P04.5")
        self.assertEqual(branch_task("fix/P10-2"), "P10.2")
        for branch in ("main", "", "feat/issue-19-phase-order", "docs/p04-notes"):
            self.assertIsNone(branch_task(branch))


if __name__ == "__main__":
    unittest.main()
