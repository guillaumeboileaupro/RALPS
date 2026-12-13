"""Read-only guard: never delete worktrees or unsaved changes."""
import subprocess
import sys

def git(*args):
    return subprocess.check_output(["git", *args], text=True).strip()

def main():
    records = git("worktree", "list", "--porcelain").split("\n\n")
    failures = []
    for record in records[1:]:
        fields = dict(line.split(" ", 1) for line in record.splitlines() if " " in line)
        path = fields.get("worktree", "")
        branch = fields.get("branch", "")
        head = fields.get("HEAD", "")
        if not head:
            failures.append(f"Unresolved worktree: {path}")
            continue
        merged = subprocess.run(
            ["git", "merge-base", "--is-ancestor", head, "refs/remotes/origin/main"],
            capture_output=True,
        )
        if merged.returncode > 1:
            failures.append("Cannot verify origin/main; fetch and retry")
        elif merged.returncode == 0:
            failures.append(f"Obsolete worktree: {path} ({branch}); inspect status and remove without force")
        else:
            failures.append(f"Additional worktree requires explicit review: {path} ({branch})")
    for failure in failures:
        print(failure, file=sys.stderr)
    return int(bool(failures))

if __name__ == "__main__":
    sys.exit(main())
