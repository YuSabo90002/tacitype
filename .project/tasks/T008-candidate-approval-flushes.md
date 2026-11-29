---
id: T008
title: 候補表示中の文字・数字・Space で選んでいる候補を本文に流し、打った文字を preedit の末尾に入れる（Corrections C4 の E6）
wave: 4
deps: [T007]
status: pending
agent: null
base: null
worktree: null
task_branch: null
repo: sekkai
files:
  - crates/input/src/lib.rs
  - crates/input/tests/support/mod.rs
  - crates/input/tests/candidate.rs
  - crates/input/tests/reselected.rs
  - crates/input/tests/forced.rs
---

# T008 — 候補表示中の文字・数字・Space で選んでいる候補を本文に流し、打った文字を preedit の末尾に入れる（Corrections C4 の E6）

## Context

最終レビューの指摘 P002（`.project/review/PATCH-FINDINGS.md`、Source `.project/review/FINAL.md`、Locator SC2）をそのまま写す。P002 の候補窓の位置の部分は T009（`crates/fcitx5`）が、E6 の変更の部分はこのタスク（`crates/input`）が受け持つ（分けた理由は PLAN「Wave 4」の Goal）。

- **Evidence**: On text-input-v3 (GNOME Text Editor), the first Ctrl+J places the fcitx5 candidate window at the right of the preedit end instead of under the leading (HighLight) segment. Only after a full cycle does it move under 「きょうは」. So the settled display decision (caret at the start of the HighLight span, SYNTHESIS 表示) does not reach the app on entry to candidate mode, and the author recorded walkthrough step 3 as ng. Also unresolved: E10 Henkan was not observed by hand (no Japanese keyboard), so a NEEDS-USER ruling is needed on whether the machine evidence suffices. The user ruling 「その候補まで流す」 changes E6 and is a pending INTENT correction, not yet applied.
- **Fix direction**: Find out why the first candidate-mode update does not move the app's cursor rectangle. Sekkai sends caret 0, but the preedit text is probably unchanged from normal input, so the client or the frontend may not re-send the cursor. Check this through the fcitx5 Wayland frontend and the GTK4 text-input-v3 path, then make the first Ctrl+J update deliver the caret at the span start: for example, ensure a preedit update that the client re-anchors on, or re-send after the caret change. Then re-run walkthrough step 3 on GNOME Text Editor, KWrite and Firefox. Apply the E6 change through `$gsd-path-define` Corrections before patch planning, since it changes the table row and `e6_digit_approves_and_goes_to_the_end`. Ask the user to rule on E10 (Henkan observed later on a JIS keyboard, or machine evidence accepted).

E6 の裁定は INTENT Corrections C4 に入った。今の INTENT E6: 「候補表示中の数字キーは、文字として扱う（候補の番号選びには使わない）。候補表示中の文字と Space は、選んでいる候補（先頭の文節）を承認してその場で本文に流し、打った文字（Space は全角の空白）を preedit の末尾に入れる（Corrections C4「その候補まで流す」。Ctrl+K と同じく選んだら流れる）」。作者の観察（walkthrough record c-3）: 文字で承認した文節にもう一度 Ctrl+J を押すと、その文節が再変換されて候補が少ない。作者の言葉「その候補を承認されるを流した場合まる2の不具合は無くなる」（承認した文節が流れれば、この場面はなくなる）。E10 は C4「機械の確認で認める」で裁定済み（手順書の記述は T010）。

今のコード: `crates/input/src/lib.rs` の候補表示中の `Key::Char`・`Key::Space` は、選んでいる候補を承認して preedit に決定済みとして残し（`approved` の鎖、以後の判定の依頼で `FixedSpan { end, surface: Some(表記) }`）、打った文字を末尾に入れて `Mode::Normal` に戻る（T001 の Log）。固定しているテストは `crates/input/tests/candidate.rs` の `e6_digit_approves_and_goes_to_the_end` と `n5_nothing_is_lost`（steps に候補表示中の `Key::Char('k')`・`Key::Space`）。選び直し（E7）の `crates/input/tests/reselected.rs` は、この「承認して preedit に残る」経路で `reselected` の保留を固定している（`approved_then_same_reading`）。

## Approach

- 置き場は `crates/input`（`crates/input/src/lib.rs` とテスト）だけ。`crates/rule`・`crates/engine`・`crates/zenz`・`crates/fcitx5` は変えない。T001 の Interface contract（`Key`・`Mode`・`SpanKind::Selected`・`Preedit.caret`・`Candidates`・`candidates()`・`select_candidate()`・`JudgeTicket.fixed`・`commit_all`・`reset`）のシグネチャと意味は変えない（`crates/fcitx5` はそのまま使う）。
- E6（C4）: 候補表示中の文字（数字を含む）と Space は、選んでいる候補を本文に流し（`take_commit` に出る。Ctrl+K と同じ流し）、打った文字（Space は U+3000）を残りの preedit の末尾に入れて `Mode::Normal` に戻る。数字は候補の番号選びに使わない。流した候補の文節は以後の判定の依頼の `fixed` に入らない（もう preedit にない）。ASCII でない `Key::Char` や表にないキーの扱いは今のまま。
- 承認して preedit に残る文節は、この変更でどの経路にもなくなる（Ctrl+K・下矢印・Enter・文字・Space はどれも流す）。`approved` の鎖など、その文節のためだけの状態と判定の固定は、Interface contract を変えない範囲で coder が整理してよい（伸縮の `FixedSpan { end, surface: None }` は残す）。
- E7（裁定 INTENT E7「候補表示中に別の候補を選んで承認した文節は、`reselected` の保留理由として今の preedit の中でだけ使う。流した時点で忘れ、ファイルにもログにも残さない。`reselected = false` のときは使わない」）: 承認がその場で流すので、選び直した文節は承認の時点で流れて忘れられる。つまり C4 の後は、選び直しの読みで後ろの同じ読みが保留される場面はない。`crates/input/tests/reselected.rs` はこの形に書き直す（PLAN「Wave 4 の計画上の解釈」の NEEDS-USER の行。計画の承認で別の裁定が出たときは、この行が変わる）。ファイル・ログ・stderr に何も書かないことと、`commit_all`・`reset` で何も持ち越さないことは今のまま（N2）。
- E12: 文字・Space による承認の流しは、Ctrl+K の流しと同じに確定ログ（左の文脈）を無効にしない（E12 の閉じた一覧「移動キー・フォーカス移動・クリック・IME のオフ」に入らない）。
- N5（judgment）: 状態の切り替え（候補表示中・Esc・強制確定）で打鍵や表記を黙って失わない（Must not: 状態の切り替えで打鍵や表記を黙って失う）。どの遷移でも、遷移の前の preedit の読みが、遷移の後の preedit か流した文字列のどちらかに残っているかを見る。
- N7: M004・M005 と T001〜T004・T006・T007 のテストを通し続ける。意図して変えるのは E6 と E7 の場面と、それを前提にした `n5_nothing_is_lost` の期待値だけ。`InputConfig` などの構造体に項目を足すなら、それを項目をすべて書いて作るテストのファイルを `files` に入れてから直す（LESSONS 005。今の `files` に入っていないファイルが要るなら NEEDS-ORCHESTRATOR）。
- 注釈の出典は `sekkai M006 E6`・`sekkai M006 E7`・`sekkai M006 E12`。src で `unwrap()`/`expect(` を新しく使わない。

## Interface contract

- None

## Intent coverage

- SC1

## Acceptance criteria

1. SC1・E6（held-out、裁定 INTENT E6 と Corrections C4「候補表示中の文字と Space は、選んでいる候補（先頭の文節）を承認してその場で本文に流し、打った文字（Space は全角の空白）を preedit の末尾に入れる」。数字は文字として扱い、候補の番号選びには使わない）: `crates/input/tests/candidate.rs` の `fn e6_character_flushes_the_selected_candidate` が、`Key::Char('1')`・`Key::Char('k')`・`Key::Space` のそれぞれで、Ctrl+J で 2 番目の候補（牡蠣）を選んだ後のキーが食べられ（true）、`take_commit()` がちょうど選んだ候補（「牡蠣」）、`Mode::Normal`・`candidates()` が `None`、preedit が残りの読みの表示に打った文字（「1」・「k」・U+3000）を足したもので `assert_well_formed` を通り、以後の `judge_ticket().fixed` に流した文節が入らないことを固定する。古い `e6_digit_approves_and_goes_to_the_end`（承認して preedit に残る固定）は残っていない。
2. SC1・E7（held-out、裁定 INTENT E7「流した時点で忘れ」）: `crates/input/tests/reselected.rs` が、判定の 1 番目と違う候補を選んで文字で承認すると、その文節がその場で流れ、後ろの同じ読みの文節が `reselected = true` でも `reselected = false` と同じに扱われる（保留されない）こと、判定の 1 番目を選んだときも同じこと、`commit_all`・`reset` の後に何も持ち越さないことを固定する。
3. SC1（E12・N5、作者の観察 c-3）: `crates/input/tests/forced.rs` が、候補表示中の文字・Space による承認の流しの後も確定ログ（`judge_ticket().left_context`）が残る（流した候補を含む）ことを固定する。`crates/input/tests/candidate.rs` が、文字で承認した後の Ctrl+J は流れた文節でなく残りの preedit の先頭の文節に候補を出すこと（残りがなければ preedit が空なのでアプリに渡る）と、`n5_nothing_is_lost` が新しい E6 の下で打った読みを失わないこと（期待値は流れた順の文字列）を固定する。
4. 既存の `crates/input/tests/*.rs` が通り、差分は `crates/input` の中だけで、ワークスペースの `sweet-fcitx5` もコンパイルしてテストが通る（N7）。

## Verify

```bash
test -z "$(git status --porcelain -- crates/rule crates/engine crates/zenz)" && grep -q 'fn e6_character_flushes_the_selected_candidate' crates/input/tests/candidate.rs && ! grep -q 'fn e6_digit_approves_and_goes_to_the_end' crates/input/tests/candidate.rs && test -s crates/input/tests/reselected.rs && CARGO_NET_OFFLINE=true nix develop -c bash -euo pipefail -c 'cargo test --locked --release -p sekkai-input --test candidate --test reselected --test forced && cargo test --locked --release -p sekkai-input -p sweet-fcitx5'
```

Heavy: no

## Log

- 2026-11-29 — created by planner (patch mode, PATCH-FINDINGS P002, E6 part)
