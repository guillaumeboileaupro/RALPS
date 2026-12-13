---
name: definition-of-done
description: RALPS definition-of-done procedure and evidence gates.
---

# definition-of-done

1. Map every changed requirement to a test and evidence.
2. Inspect diff for unrelated edits, secrets and attribution violations.
3. Record PASS, FAIL or NOT RUN for every gate.
4. Verify PR status and clean obsolete worktrees without force.
5. Never claim completion while mandatory evidence is missing.

## Exit criterion
All applicable checks have explicit evidence in the PR; failures and unavailable checks are reported.
