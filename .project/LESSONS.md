# Lessons

- 001-commit-rule-simulator — Task Verify runs in a sidecar that carries the task patch uncommitted: never end a task Verify with an unscoped `git status --porcelain` empty check; scope it to generated paths (T001, T009 plan-defect repairs).
- 001-commit-rule-simulator — Forbidden-API `git grep` checks in a Verify must ignore comment-only lines and must not scan files outside the task's own `files` (T003 plan-defect repair).
- 001-commit-rule-simulator — Planner/decider wording "one score call per prompt" conflicted with a definition that needs the zenz top first; check SYNTHESIS definitions for order-of-evaluation contradictions before planning (T003 NEEDS-ORCHESTRATOR, user ruling: two calls on the same prompt).
- 001-commit-rule-simulator — Research briefs must ask for `Questions assigned` without the `[RESEARCH]` tag, single-word Confidence, and one-line `question → answer` rows; run `check_handoffs.py research` once over all files before any redispatch (research blocked once).
- 001-commit-rule-simulator — Final gap briefs: the `Risk:` field repeats the heading identity without the `N: ` number, and Checked evidence holds exactly one Check/Observed/Reference (gap-2 corrected redispatch).
- 001-commit-rule-simulator — Name the real evaluation corpus at define time, not "before ship"; ship cannot route back to define to change a success criterion.
- 002-keystroke-sim-public-corpus — Planner turned an INTENT target (re-evaluation p95 「目安」 50 ms) into a task stop rule, so T005 blocked with NEEDS-ORCHESTRATOR after a 69-minute run; copy INTENT stop rules verbatim and label targets as findings, not stop conditions (T005 escalation, answered from INTENT § Constraints and SYNTHESIS R1).
