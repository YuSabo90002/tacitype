---
id: T007
title: 読点の「，」を held-out E8 の単体テストに足し、候補表示中から入った編集モードの Esc を候補表示中に戻す（Corrections C4）
wave: 4
deps: []
status: pending
agent: null
base: null
worktree: null
task_branch: null
repo: sekkai
files:
  - crates/input/src/lib.rs
  - crates/input/tests/support/mod.rs
  - crates/input/tests/comma.rs
  - crates/input/tests/escape.rs
  - crates/input/tests/edit_mode.rs
---

# T007 — 読点の「，」を held-out E8 の単体テストに足し、候補表示中から入った編集モードの Esc を候補表示中に戻す（Corrections C4）

## Context

最終レビューの指摘 P001（`.project/review/PATCH-FINDINGS.md`、Source `.project/review/FINAL.md`、Locator SC1）をそのまま写す。

- **Evidence**: insufficient spec evidence: E8 — the held-out test crates/input/tests/comma.rs does not exercise 「，」 under `comma = period`, so that half of E8 rests on code reading only. Also: E4 on the candidate-to-edit path is fixed by `edit_mode_from_candidate_mode` to a pre-Convert restore, which differs from E4's literal text (the preedit just before BackSpace). This needs a user ruling (NEEDS-USER) or an INTENT correction.
- **Fix direction**: Add a 「，」 case to crates/input/tests/comma.rs (`comma = period` decides up to 「，」 and flushes on the next key; `attach` attaches it). For E4, ask the user whether Esc from an edit mode opened in candidate mode returns to the pre-BackSpace preedit (with the chosen candidate) or to the pre-Convert preedit. Then record the ruling through `$gsd-path-define` Corrections, and align `edit_mode_from_candidate_mode` and lib.rs with it.

E4 の裁定は INTENT Corrections C4 に入った: 候補表示中から入った編集モードの Esc は「候補表示中に戻す (recommended)」。今の INTENT E4: 「候補表示中は Ctrl+J（変換）を押す直前の preedit・区切り・カーソルに、編集モード中は BackSpace で入る直前の状態に戻す。候補表示中から BackSpace で入った編集モードの Esc は、候補表示中（BackSpace の直前に選んでいた候補のまま）に戻す（Corrections C4「候補表示中に戻す」）」。今のコードは `crates/input/src/lib.rs` の編集モードの `Key::Escape`（`restore_edit`）で、候補表示中から入ったときは Ctrl+J の前の普段の入力に戻している（T003 の Log「from candidate→edit it restores the pre-Convert state」）。固定しているテストは `crates/input/tests/escape.rs` の `edit_mode_from_candidate_mode`。

「，」について: 句点の扱いは `crates/input/src/lib.rs` の `period_end`（`Comma::Period` のとき `matches!(c, '、' | '，')`）。読みは `head` と `compose(&self.keys)`（`sweet_engine::romaji::Composer`）から作られ、ローマ字の表は `,` を「、」にするだけで（`crates/engine/src/romaji.rs` の `(",", "、")`）、`handle` は ASCII でない `Key::Char` を受け取らず false を返す（`Key::Char(c) if !c.is_ascii_graphic() => false`）。つまり今の打鍵の経路では「，」が読みに入らない見込みが高い（計画の読み。coder が確かめる）。

## Approach

- 置き場は `crates/input`（`crates/input/src/lib.rs` とテスト）だけ。`crates/rule`・`crates/engine`・`crates/zenz`・`crates/fcitx5` は変えない（ローマ字の表に「，」を足すことは Scope: out「規則のクレートは変えない」に当たるのでしない）。
- 「，」: まず、どの打鍵の経路でも「，」が読みに入らないかを確かめ、Log に書く。入る経路があれば、`comma = period` で「，」までが決定済みになり次の打鍵で流れること、`attach` では前の文節に付いて流れないことを、その経路の打鍵で `crates/input/tests/comma.rs` に固定する。入る経路がなければ、(a) `period_end` が使う「句点と同じに扱う文字か」の判定を `crates/input/src/lib.rs` の公開の関数（名前と形は coder が決める。`Comma` を引数に取る）にして `period_end` がそれを使い、`comma.rs` がその関数で「，」「、」が `Comma::Period` では句点と同じ、`Comma::Attach` では違うことを固定し、(b) `Key::Char('，')` が両方の設定で `handle` が false を返し preedit も確定文字列も変えないこと（読みに入らないこと）を `comma.rs` に固定する。どちらの場合も、テストの注釈に `sekkai M006 E8` と、どちらの形にしたかの理由を書く。
- E4（C4）: 候補表示中の BackSpace で編集モードに入るとき、BackSpace の直前の候補表示中の状態（選んでいる候補・候補の列・範囲・preedit・Ctrl+J の前に戻すための写し）を残し、その編集モードの Esc はその候補表示中に戻す（編集中に足し消しした打鍵は捨てる）。戻った候補表示中の Esc は、E4 の候補表示中の行のとおり Ctrl+J の直前の preedit・区切り・カーソルに戻して普段の入力になる。普段の入力中の BackSpace で入った編集モードの Esc は今のまま（BackSpace の直前の普段の入力に戻る）。`crates/input/tests/escape.rs` の `edit_mode_from_candidate_mode` はこの裁定の形に置き換える（古い「Ctrl+J の前に戻る」の固定は残さない）。`crates/input/tests/edit_mode.rs` の場面（`e14_every_scene_is_well_formed`・`n5_no_transition_loses_the_reading` など）が候補表示中から入った編集モードの Esc の後を普段の入力として前提にしているときだけ、新しい行に合わせて直す（意味の検査は弱めない）。
- 判定の扱い: 候補表示中に戻った後も「候補表示中に反映された判定は何も流さない」（T001 の Interface contract）は同じ。戻ったときに打鍵列が編集の前と同じなので、判定の依頼は前の候補表示中の状態と食い違わないこと。
- N5（judgment）: 状態の切り替え（候補表示中・編集モード・Esc・強制確定）で打鍵や表記を黙って失わない（Must not: 状態の切り替えで打鍵や表記を黙って失う）。どの遷移でも、遷移の前の preedit の読みが、遷移の後の preedit か流した文字列のどちらかに残っているかを見る。Esc は E4 の状態（C4 の行を含む）に正確に戻るかを見る。
- N7: M004・M005 と T001〜T004・T006 のテストを通し続ける。`InputConfig` などの構造体に項目を足すなら、それを項目をすべて書いて作るテストのファイルを `files` に入れてから直す（LESSONS 005。今の `files` に入っていないファイルが要るなら NEEDS-ORCHESTRATOR）。
- 注釈の出典は `sekkai M006 E4`・`sekkai M006 E8`。src で `unwrap()`/`expect(` を新しく使わない。

## Interface contract

- None

## Intent coverage

- SC1

## Acceptance criteria

1. SC1・E8（held-out、裁定 INTENT E8「`comma = period` のとき「、」「，」は句点と同じに、そこまでを強制的に決定して流す。`attach` は M005 の扱い（前の文節に付けて数えない）」）: `crates/input/tests/comma.rs` に「，」の場面がある。「，」が打鍵で読みに入る経路があれば、その経路で `comma = period` は「，」までが決定済みになり次の打鍵で流れ、`attach` は流れないことを固定する。経路がなければ、`period_end` が使う公開の判定の関数で「，」「、」が `Comma::Period` では句点と同じで `Comma::Attach` では違うこと、`Key::Char('，')` が両方の設定で false を返し preedit と確定文字列を変えないことを固定する。どちらにしたかと確かめた根拠が Log にある。
2. SC1・E4（held-out、裁定 INTENT E4 と Corrections C4「候補表示中から BackSpace で入った編集モードの Esc は、候補表示中（BackSpace の直前に選んでいた候補のまま）に戻す」）: `crates/input/tests/escape.rs` の `fn e4_edit_from_candidate_returns_to_candidate` が、Ctrl+J で候補表示中にして別の候補（2 番目）を選び（伸縮した後の場合も含む）、BackSpace で編集モードに入って打鍵を足し消しし判定を反映した後の Esc で、`Mode::Candidate` に戻り、`candidates()`（items・cursor・range）と `preedit()`（文字列・区間・カーソル 0）が BackSpace の直前と同じで、何も確定しないことを固定する。続く Esc で Ctrl+J の直前の preedit に戻り `Mode::Normal` になることも固定する。古い `edit_mode_from_candidate_mode`（Ctrl+J の前に戻る固定）は残っていない。普段の入力中の BackSpace で入った編集モードの Esc は BackSpace の直前に戻る（既存の `edit_mode_after_adding_and_removing_keystrokes` などがそのまま通る）。
3. SC1（N5・N7）: どの遷移でも打った読みが失われないことを `crates/input/tests/edit_mode.rs` の N5 の場面が新しい E4 の行の下でも確かめて通る。既存の `crates/input/tests/*.rs` が通り、差分は `crates/input` の中だけで、ワークスペースの `sweet-fcitx5` もコンパイルしてテストが通る。

## Verify

```bash
test -z "$(git status --porcelain -- crates/rule crates/engine crates/zenz)" && grep -qF '，' crates/input/tests/comma.rs && grep -q 'fn e4_edit_from_candidate_returns_to_candidate' crates/input/tests/escape.rs && ! grep -q 'fn edit_mode_from_candidate_mode' crates/input/tests/escape.rs && CARGO_NET_OFFLINE=true nix develop -c bash -euo pipefail -c 'cargo test --locked --release -p sekkai-input --test comma --test escape --test edit_mode && cargo test --locked --release -p sekkai-input -p sweet-fcitx5'
```

Heavy: no

## Log

- 2026-11-29 — created by planner (patch mode, PATCH-FINDINGS P001)
