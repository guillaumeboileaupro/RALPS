#!/bin/sh
# Usage: sh scripts/start-task.sh [TASK], for example P03.1
set -eu
root="$(git rev-parse --show-toplevel)"
cd "$root"
python3 scripts/worktree_guard.py
if [ -n "$(git status --porcelain)" ]; then
  echo "Dirty checkout: preserve existing work before starting" >&2
  exit 1
fi
if [ "$#" -gt 0 ]; then
  python3 scripts/phase_guard.py --start "$1"
else
  python3 scripts/phase_guard.py
fi
echo "Single-checkout gate passed; use git switch, not git worktree add"
