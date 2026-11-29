---
id: T006
title: Fix wave 1 cycle 1 review findings in T001
wave: 3
deps: [T001]
status: done
agent: build_T006
base: cac710e236b9999fdc9cad449e8d46f78f8c7258
member_base: f5b1d211b2aa59ffba8f287609cd832d366e3758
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
- 2026-11-29 — build_T006: t001_ac7 fixed in test only. `crates/input/tests/candidate.rs` `n5_nothing_is_lost`: candidate-mode `Key::Backspace` (line 395) replaced by `Key::Escape` (fixed SC1 row: restore preedit, `Mode::Normal`); expected output `牡蠣を食べたか{SPACE}` unchanged since the replaced step followed Convert and Escape yields the same state the interim BackSpace did. No candidate-mode BackSpace asserted in T001 test files (remaining `Key::Backspace` uses in forced.rs are empty-preedit/normal-mode rows). No product code changed.
- 2026-11-29 — build_T006: Verify ran (`CARGO_NET_OFFLINE=true nix develop -c cargo test --locked --release -p sekkai-input -p sweet-fcitx5`): exit 0, all test results ok, 0 failed.
- 2026-11-29 — orchestrator Verify (isolate gsd-path-task/tacitype-T006): pass, exit 0; output tail:
  ```
       Running unittests src/lib.rs (target/release/deps/sekkai_input-33d4454034e6cd45)
       Running tests/candidate.rs (target/release/deps/candidate-20c4a581ca2c64e3)
       Running tests/counting.rs (target/release/deps/counting-532ded6740c6501c)
       Running tests/flush_rule.rs (target/release/deps/flush_rule-16123f828ea9b5bd)
       Running tests/forced.rs (target/release/deps/forced-a535688af2c6a56e)
       Running tests/keys.rs (target/release/deps/keys-0872ab2856d75624)
       Running tests/pending_romaji.rs (target/release/deps/pending_romaji-2da9f598f5a99e31)
       Running tests/period.rs (target/release/deps/period-42248d9d9907e83d)
       Running tests/punct.rs (target/release/deps/punct-3c234a592d6a0ce1)
       Running tests/reload.rs (target/release/deps/reload-2c644f8debb820aa)
       Running tests/reselected.rs (target/release/deps/reselected-8d824f4c741a1ae4)
       Running tests/short_sentence.rs (target/release/deps/short_sentence-e262360d5164023d)
       Running tests/stable_k.rs (target/release/deps/stable_k-d9790d2ff5fca2a7)
       Running tests/stale.rs (target/release/deps/stale-e3daa8cc011e76a2)
       Running unittests src/lib.rs (target/release/deps/sweet_fcitx5-22ee83e4d62df899)
       Running tests/config_txt.rs (target/release/deps/config_txt-9c5acc0a7cf1a09e)
       Running tests/keysym.rs (target/release/deps/keysym-d65670c2a6c0ff8c)
       Running tests/worker.rs (target/release/deps/worker-a678c491f564f602)
     Doc-tests sekkai_input
     Doc-tests sweet_fcitx5
  ```
