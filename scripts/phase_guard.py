"""Read-only guard for the phase order. DEV_PLAN.md "Dependencies:" lines are authoritative.

Checks that TODO.md and the roadmap diagram match them, and that no task starts while a prerequisite
phase is open. With --start or --branch, also checks the task that is about to start. With --base, the
prerequisites of newly started tasks must be complete in the TODO.md of that revision, normally main.
"""
import argparse
import pathlib
import re
import subprocess
import sys

# Issue 19 added the P03 prerequisite after these tasks were done. Their evidence stays valid.
DONE_BEFORE_P03_RULE = frozenset({"P04.1", "P04.2", "P04.3", "P04.4"})

PHASE = re.compile(r"^## (P\d\d) - (.+)$")
DEPENDENCIES = re.compile(r"^Dependencies: (none|P\d\d(?: P\d\d)*)[.;]")
FIRST_TASK = re.compile(r"^### (P\d\d)\.1 ")
PREREQUISITE = re.compile(r"^- Prerequisite: (.+) evidence reviewed\.$")
TASK = re.compile(r"^- \[([ x])\] (P\d\d\.\d+) ")
STEP = re.compile(r"^  - \[([ x])\] ")
NODE = re.compile(r'^\s*(P\d\d)\["(P\d\d - .+)<br/>(.+)"\]:::(\w+)$')
EDGE = re.compile(r"^\s*(P\d\d) --> (P\d\d)$")
BRANCH_TASK = re.compile(r"(?:^|/)p(\d\d)-(\d+)(?:-|$)", re.IGNORECASE)
STATUS_CLASSES = {"done": "done", "in progress": "active", "suspended": "suspended", "not started": "open"}


def parse_phases(text):
    """Return {phase: (name, prerequisite phases)} in document order."""
    phases = {}
    current = None
    for line in text.splitlines():
        heading = PHASE.match(line)
        if heading:
            current = heading.group(1)
            phases[current] = (heading.group(2), None)
            continue
        found = DEPENDENCIES.match(line)
        if found and current and phases[current][1] is None:
            listed = found.group(1)
            needed = frozenset() if listed == "none" else frozenset(listed.split())
            phases[current] = (phases[current][0], needed)
    return phases


def parse_first_prerequisites(plan):
    """Return {phase: prerequisite phases named by its first task}."""
    result = {}
    current = None
    for line in plan.splitlines():
        if line.startswith("#"):
            heading = FIRST_TASK.match(line)
            current = heading.group(1) if heading else None
        found = PREREQUISITE.match(line)
        if found and current:
            listed = found.group(1)
            result[current] = frozenset() if listed == "none" else frozenset(listed.split())
    return result


def parse_tasks(todo):
    """Return {task: [checkbox states]}, with the state of the task itself first."""
    tasks = {}
    current = None
    for line in todo.splitlines():
        task = TASK.match(line)
        step = STEP.match(line)
        if task:
            current = task.group(2)
            tasks[current] = [task.group(1) == "x"]
        elif step and current:
            tasks[current].append(step.group(1) == "x")
    return tasks


def parse_diagram(plan):
    """Return the nodes, the edges and the unrecognized lines of the first Mermaid block."""
    nodes, edges, unknown = {}, set(), []
    block = re.search(r"^```mermaid\n(.*?)^```$", plan, re.MULTILINE | re.DOTALL)
    for line in (block.group(1) if block else "").splitlines():
        node, edge = NODE.match(line), EDGE.match(line)
        if node:
            nodes[node.group(1)] = node.groups()[1:]
        elif edge:
            edges.add(edge.groups())
        elif not re.match(r"^\s*(flowchart TD|classDef .+)?$", line):
            unknown.append(line.strip())
    return nodes, edges, unknown


def is_complete(phase, tasks):
    states = [state for task, states in tasks.items() if task.startswith(phase + ".") for state in states]
    return bool(states) and all(states)


def all_prerequisites(phase, phases):
    """Return every direct or indirect prerequisite of this phase."""
    pending, seen = list(phases[phase][1] or ()), set()
    while pending:
        needed = pending.pop()
        if needed not in seen and needed in phases:
            seen.add(needed)
            pending.extend(phases[needed][1] or ())
    return seen


def open_prerequisites(phase, phases, tasks):
    """Return every direct or indirect prerequisite phase that is not complete."""
    return sorted(needed for needed in all_prerequisites(phase, phases) if not is_complete(needed, tasks))


def phase_status(phase, phases, tasks):
    if is_complete(phase, tasks):
        return "done"
    if not any(any(states) for task, states in tasks.items() if task.startswith(phase + ".")):
        return "not started"
    return "suspended" if open_prerequisites(phase, phases, tasks) else "in progress"


def start_errors(task, phases, tasks, merged=None):
    """Return the reasons why this task must not start. Prerequisites are read from merged when given."""
    if task not in tasks or task.split(".")[0] not in phases:
        return [f"{task}: unknown task"]
    if task in DONE_BEFORE_P03_RULE:
        return []
    blocking = open_prerequisites(task.split(".")[0], phases, tasks if merged is None else merged)
    return [f"{task}: prerequisite phase not complete: {' '.join(blocking)}"] if blocking else []


def newly_started(tasks, merged):
    """Return the tasks with a checked box that have none in the merged checklist."""
    return [task for task, states in tasks.items() if any(states) and not any(merged.get(task, []))]


def branch_task(branch):
    """Return the task named by a branch such as feat/p04-5-union-counts, or None."""
    found = BRANCH_TASK.search(branch)
    return f"P{found.group(1)}.{int(found.group(2))}" if found else None


def document_errors(plan, todo):
    phases, listed, tasks = parse_phases(plan), parse_phases(todo), parse_tasks(todo)
    if not phases:
        return ["DEV_PLAN.md: no phase found"]
    errors = []
    for phase, (_, needed) in phases.items():
        if needed is None:
            errors.append(f"DEV_PLAN.md: {phase} has no valid Dependencies line")
        for other in sorted((needed or frozenset()) - set(phases)):
            errors.append(f"DEV_PLAN.md: {phase} depends on unknown phase {other}")
        if phase in all_prerequisites(phase, phases):
            errors.append(f"DEV_PLAN.md: {phase} depends on itself")
    if phases != listed:
        for phase in sorted(set(phases) | set(listed)):
            if phases.get(phase) != listed.get(phase):
                errors.append(f"TODO.md: name or dependencies of {phase} differ from DEV_PLAN.md")
    first = parse_first_prerequisites(plan)
    for phase, (_, needed) in phases.items():
        if first.get(phase) != needed:
            errors.append(f"DEV_PLAN.md: prerequisite of {phase}.1 differs from the phase dependencies")
    for task, states in tasks.items():
        if any(states):
            errors.extend(f"TODO.md: {error}" for error in start_errors(task, phases, tasks))
    return errors + diagram_errors(plan, phases, tasks)


def diagram_errors(plan, phases, tasks):
    nodes, edges, unknown = parse_diagram(plan)
    errors = [f"Roadmap: unrecognized line: {line}" for line in unknown]
    for phase in sorted(set(nodes) - set(phases)):
        errors.append(f"Roadmap: unknown phase {phase}")
    for phase, (name, _) in phases.items():
        status = phase_status(phase, phases, tasks)
        expected = (f"{phase} - {name}", status, STATUS_CLASSES[status])
        if nodes.get(phase) != expected:
            errors.append(f'Roadmap: expected {phase}["{expected[0]}<br/>{status}"]:::{expected[2]}')
    expected_edges = {(needed, phase) for phase, (_, deps) in phases.items() for needed in deps or ()}
    errors.extend(f"Roadmap: missing edge {a} --> {b}" for a, b in sorted(expected_edges - edges))
    errors.extend(f"Roadmap: unexpected edge {a} --> {b}" for a, b in sorted(edges - expected_edges))
    return errors


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--start", metavar="TASK", help="task about to start, such as P03.1")
    parser.add_argument("--branch", default="", help="branch whose name can contain a task, such as feat/p03-1-x")
    parser.add_argument("--base", metavar="REVISION", help="Git revision that holds the merged TODO.md")
    args = parser.parse_args()
    root = pathlib.Path(__file__).resolve().parent.parent
    plan = (root / "DEV_PLAN.md").read_text(encoding="utf-8")
    todo = (root / "TODO.md").read_text(encoding="utf-8")
    errors = document_errors(plan, todo)
    tasks = parse_tasks(todo)
    starting = {task for task in (args.start, branch_task(args.branch)) if task}
    merged = None
    if args.base:
        shown = subprocess.check_output(["git", "show", f"{args.base}:TODO.md"], cwd=str(root))
        merged = parse_tasks(shown.decode("utf-8"))
        starting.update(newly_started(tasks, merged))
    for task in sorted(starting):
        errors.extend(start_errors(task, parse_phases(plan), tasks, merged))
    for error in errors:
        print(error, file=sys.stderr)
    return int(bool(errors))


if __name__ == "__main__":
    sys.exit(main())
