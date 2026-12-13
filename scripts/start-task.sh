#!/bin/sh
set -eu
root="$(git rev-parse --show-toplevel)"
cd "$root"
python3 scripts/worktree_guard.py
if [ -n "$(git status --porcelain)" ]; then
  echo "Dirty checkout: preserve existing work before starting" >&2
  exit 1
fi
echo "Single-checkout gate passed; use git switch, not git worktree add"
