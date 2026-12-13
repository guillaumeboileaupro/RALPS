"""Claude PreToolUse hook: deny prohibited shell commands."""
import json
import re
import sys
import subprocess

def main():
    event = json.load(sys.stdin)
    command = event.get("tool_input", {}).get("command", "")
    if re.search(
        r"\bworktree\b[\s\S]*\badd\b|\b(?:--no-verify|"
        r"--force-with-lease)\b|\bpush\b[^\n]*\s(?:--force|-f)(?:\s|$)|core\.hooksPath",
        command,
    ):
        print("RALPS policy: prohibited command", file=sys.stderr)
        return 2
    result = subprocess.run(["git", "worktree", "list", "--porcelain"], capture_output=True, text=True)
    if result.returncode or sum(line.startswith("worktree ") for line in result.stdout.splitlines()) != 1:
        print("RALPS policy: single checkout required; inspect and clean existing worktrees", file=sys.stderr)
        return 2
    return 0

if __name__ == "__main__":
    sys.exit(main())
