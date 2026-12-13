#!/bin/sh
# Run from primary worktree after confirming the PR is merged or abandoned.
set -eu
root="$(git rev-parse --show-toplevel)"
cd "$root"
python3 scripts/worktree_cleanup.py
python3 scripts/worktree_guard.py
git worktree prune
git worktree list
echo "Worktree gate passed"
