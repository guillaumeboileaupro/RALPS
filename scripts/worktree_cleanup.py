"""Remove only clean, unlocked, merged secondary worktrees; never force."""
import subprocess
import sys
import os

def git(*args):
    return subprocess.check_output(["git", *args], text=True).strip()

def main():
    subprocess.run(["git", "fetch", "origin", "main"], check=True)
    records = git("worktree", "list", "--porcelain").split("\n\n")
    current = os.path.realpath(git("rev-parse", "--show-toplevel"))
    blocked = False
    for record in records[1:]:
        lines = record.splitlines()
        fields = dict(line.split(" ", 1) for line in lines if " " in line)
        path, head = fields.get("worktree"), fields.get("HEAD")
        if not path or not head:
            blocked = True
            continue
        result = subprocess.run(["git", "merge-base", "--is-ancestor", head, "refs/remotes/origin/main"])
        if result.returncode == 1:
            continue
        if result.returncode != 0:
            blocked = True
            continue
        if os.path.realpath(path) == current or any(line.startswith(("locked", "prunable")) for line in lines):
            print("Manual review required:", path, file=sys.stderr)
            blocked = True
            continue
        if git("-C", path, "status", "--porcelain", "--untracked-files=all", "--ignored"):
            print("Preserving worktree with local files:", path, file=sys.stderr)
            blocked = True
            continue
        subprocess.run(["git", "worktree", "remove", path], check=True)
        print("Removed merged worktree:", path)
    subprocess.run(["git", "worktree", "prune", "--dry-run", "--verbose"], check=True)
    subprocess.run(["git", "worktree", "list"], check=True)
    return int(blocked)

if __name__ == "__main__":
    sys.exit(main())
