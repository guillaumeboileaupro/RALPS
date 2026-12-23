# RALPS agent contract

## Mission
Implement and scientifically evaluate the algorithm in METHOD.md. Do not substitute generic sorting for the dual-coordinate research method.

## Workflow
- One agent per PR, one task branch, no direct main commits, no force push, no AI attribution, no sprints.
- Read METHOD.md, ALGORITHM.md, ARCHITECTURE.md, DEV_PLAN.md and TODO.md before editing.
- Identify requirement IDs, dependencies, expected evidence and stop conditions before implementation.
- Use exactly one primary checkout. Never create additional worktrees for agent tasks. Use git switch on task branches. Serialize agents sharing a checkout.
- On merge or abandonment inspect git status in the worktree, preserve unsaved work, remove without force, delete merged local branch when safe, run git worktree prune, verify git worktree list. The responsible agent owns cleanup.
- Never bypass hooks or quality gates. Hooks are versioned and explicitly activated with git config core.hooksPath .githooks.
- Use conventional commits; no AI author, committer or coauthor attribution.

## Scientific integrity
- Separate hypothesis, analytical prediction, simulation and measurement.
- Preserve exact ordering and bitwise multiplicity.
- No fabricated results, citations, hardware tests or speedups.
- Report negative findings and unsupported configurations.
- Changes to the algorithm require a documented rationale and updated proofs.

## Required checks
cargo fmt --all -- --check; cargo clippy --all-targets -- -D warnings; cargo test --all; python3 -m unittest discover -s experiments.
GPU checks require an actual GPU adapter: the Intel UHD Graphics through Vulkan, or an NVIDIA device for CUDA. A result on a software adapter such as llvmpipe is simulated or CI evidence, never a hardware result. Report unavailable checks as NOT RUN.
Review dependency provenance, unsafe blocks, checked arithmetic, scratch ownership, secrets and lockfiles.

## Skills
Use .agents/skills for architecture, quality gates, completion, package verification, security, numeric correctness, scatter, benchmarking and MCP selection. Record which procedures were applied.

## Definition of done
Requirement traceability, reviewed code, passing mandatory tests, raw evidence, updated documentation, clean diff, PR review and cleanup. Stop and report blockers rather than claiming success.

## Worktree enforcement
Run python3 scripts/worktree_guard.py before committing or pushing. Additional worktrees block the default workflow. The guard is read-only and cannot delete data. Fetch origin/main before checking merged ancestry. After remote PR merge, the responsible agent must explicitly inspect and remove obsolete worktrees, including squash-merged branches whose ancestry cannot establish merge status. The post-merge hook reports violations but cannot undo a merge. Never bypass the guard; an approved exceptional worktree requires a reviewed policy change.

## Task execution
Select exactly one task ID from TODO.md. Record baseline, files, invariants, negative tests, expected outputs and dependencies before implementation. Stop on failing prerequisite. Update task evidence only after actual execution. Use the simulations as analytical illustrations, not benchmark evidence.

## Mandatory cleanup after PR merge or abandonment
Run .githooks/worktree-cleanup after verifying remote PR state, from the primary worktree. The post-merge hook invokes the same cleanup after local merges. Remote GitHub merges do not trigger local hooks. Clean unlocked secondary worktrees whose HEAD is an ancestor of origin/main are removed without force. Dirty, ignored-file, locked, current, squash-merged and abandoned worktrees require manual verification and safe removal. Review prune dry-run, then run git worktree prune and git worktree list. Delete merged local branches with git branch -d only after review. Never delete uncommitted work. Cleanup is mandatory before task closure.

## Mandatory terminal task gate
The agent must execute scripts/finish-task.sh from the primary worktree after PR merge or abandonment, before reporting task completion. If a squash merge or abandoned branch is not recognized by ancestry, verify the PR status and inspect the worktree and its commits before removing it without force; preserve any unpublished work. Re-run the gate. A nonzero exit blocks completion. Do not delegate cleanup to the user. GitHub remote merges cannot invoke local hooks by themselves.

## Single-checkout workflow (normative)
This policy supersedes earlier worktree exceptions. Before any task, run scripts/start-task.sh with its task ID, for example `sh scripts/start-task.sh P03.1`. If extra worktrees remain, inspect and safely clean them before proceeding; never force removal. Use git switch -c for a new task branch from updated main. Do not switch with uncommitted changes. Do not run concurrent agents in the same checkout. After PR closure, run scripts/finish-task.sh. No new worktree may be created by an agent.

## Phase order
The `Dependencies:` lines of DEV_PLAN.md are authoritative. Do not start a task while a prerequisite phase is open.
P04.5 and later tasks require P03 to be implemented, tested and reviewed. A phase is complete when every box is
checked on main, so record the evidence of its last task in a merged PR before starting the next phase.
When a phase changes status, update the roadmap in DEV_PLAN.md. `python3 scripts/phase_guard.py` checks this in CI.
Put the task ID in the branch name, for example `feat/p03-1-uniform`, so that CI can check the started task.

## Enforcement boundary
Claude Bash commands are checked by the project PreToolUse hook. Git hooks and start/finish gates apply to ordinary local workflows. These controls are not a sandbox: agents with unrestricted shell or configuration access can bypass them. Codex requires a separately configured execution policy. Never claim universal enforcement until external permissions and protected branch checks are configured and tested.

## Source readability gate
Reject minified source and source lines longer than 120 characters. HTML, CSS and JavaScript must be readable, indented and multiline. Never submit compressed one-line simulations. Run the source layout guard and language-specific formatters before commit. Do not silently rewrite original scientific simulations; recover their original source first. Failed checks block delivery.
