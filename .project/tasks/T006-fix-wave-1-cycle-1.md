---
id: T006
title: Fix wave 1 cycle 1 review findings in T001
wave: 3
deps: [T001]
status: pending
agent: null
base: null
worktree: null
task_branch: null
repo: sekkai
files:
  - crates/input/src/lib.rs
  - crates/input/tests/candidate.rs
  - crates/input/tests/forced.rs
  - crates/input/tests/reselected.rs
  - crates/input/tests/support/mod.rs
---

# T006 — Fix wave 1 cycle 1 review findings in T001

## Context

Repair task created from the wave 1 cycle 1 review of T001.
The failed criteria and every reviewer observation are recorded verbatim under Review findings.
The source task contracts are unchanged; read them and .project/intent/INTENT.md before editing.

## Approach

- Fix only what the Review findings name, inside the listed files; do not change the source
  tasks' acceptance criteria or interface contracts.
- Re-run the source tasks' Verify commands after the fix and record the result in the Log.

## Interface contract

- None

## Intent coverage

- None

## Acceptance criteria

1. SC1（候補表示中、BackSpace を除く）: `crates/input/tests/candidate.rs` が次を固定する。候補の列が Interface contract の並びで、`SegmentView.candidates` の先頭から始まる区切りの違う候補を含み、それを選ぶと `Selected` の区間と `range` がその範囲になる。`Approve` と `Down` は選んだ候補を流し、残りがあれば次の文節を対象に `Mode::Candidate` のまま、なければ `Mode::Normal`。`Enter` は選んだ候補を採用して全部を流し false を返す。`Escape` は Ctrl+J の直前の preedit（文字列・区間・カーソル）に戻して `Mode::Normal`。`select_candidate` は選ぶだけで流さない。候補表示中に反映された判定は何も流さない。どの遷移でも打った読みが失われない（N5）。

## Verify

```bash
set -e
(
test -z "$(git status --porcelain -- crates/rule crates/engine crates/zenz crates/fcitx5)" && test -s crates/input/tests/candidate.rs && test -s crates/input/tests/forced.rs && test -s crates/input/tests/reselected.rs && CARGO_NET_OFFLINE=true nix develop -c cargo test --locked --release -p sekkai-input -p sweet-fcitx5
)
```

Heavy: no

## Review findings

### t001_ac7
Criterion: SC1（候補表示中、BackSpace を除く）: `crates/input/tests/candidate.rs` が次を固定する。候補の列が Interface contract の並びで、`SegmentView.candidates` の先頭から始まる区切りの違う候補を含み、それを選ぶと `Selected` の区間と `range` がその範囲になる。`Approve` と `Down` は選んだ候補を流し、残りがあれば次の文節を対象に `Mode::Candidate` のまま、なければ `Mode::Normal`。`Enter` は選んだ候補を採用して全部を流し false を返す。`Escape` は Ctrl+J の直前の preedit（文字列・区間・カーソル）に戻して `Mode::Normal`。`select_candidate` は選ぶだけで流さない。候補表示中に反映された判定は何も流さない。どの遷移でも打った読みが失われない（N5）。
- SC1（候補表示中、BackSpace を除く）: `crates/input/tests/candidate.rs` が次を固定する。候補の列が Interface contract の並びで、`SegmentView.candidates` の先頭から始まる区切りの違う候補を含み、それを選ぶと `Selected` の区間と `range` がその範囲になる。`Approve` と `Down` は選んだ候補を流し、残りがあれば次の文節を対象に `Mode::Candidate` のまま、なければ `Mode::Normal`。`Enter` は選んだ候補を採用して全部を流し false を返す。`Escape` は Ctrl+J の直前の preedit（文字列・区間・カーソル）に戻して `Mode::Normal`。`select_candidate` は選ぶだけで流さない。候補表示中に反映された判定は何も流さない。どの遷移でも打った読みが失われない（N5）。 — found: the listed rows are fixed (`candidate_list_order`, `other_boundary_moves_the_range`, `approve_and_down_flush_and_go_on`, `approve_other_boundary`, `enter_flushes_everything_with_the_selection`, `escape_restores_the_preedit`, `select_candidate_needs_candidate_mode`, `judgment_in_candidate_mode_flushes_nothing`), but the N5 test `n5_nothing_is_lost` (`crates/input/tests/candidate.rs:375-409`) sends `Key::Backspace` in candidate mode (line 395) and then asserts the exact total output after a final Enter (line 409). That expected string holds only because the interim candidate-mode BackSpace restores like Escape and leaves `Mode::Normal` (`crates/input/src/lib.rs:433`). This pins the row the task Approach reserves for T003 (「固定しない行 … 候補表示中の BackSpace は T003 の行。このタスクのテストはこの 2 つの振る舞いを固定しない」; PLAN Dependency notes, LESSONS 005), contrary to this criterion's own scope 「BackSpace を除く」. T003's required row (candidate-mode BackSpace enters `Mode::Edit`; edit-mode Enter sends nothing) makes line 409 fail, and `crates/input/tests/candidate.rs` is not in T003's `files`, so wave 2 cannot land T003 without a contract change. fix: in `crates/input/tests/candidate.rs` `n5_nothing_is_lost`, remove `Key::Backspace` from the `steps` list (or replace it with a key whose candidate-mode row is fixed, e.g. `Key::Escape`) and update the expected output string accordingly; do not assert any candidate-mode BackSpace behavior anywhere in T001's test files. No product-code change is needed.

## Log

- 2026-11-29 — created by dispatch_driver.py fix-tasks from wave 1 cycle 1
