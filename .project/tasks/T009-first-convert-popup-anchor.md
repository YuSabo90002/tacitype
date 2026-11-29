---
id: T009
title: 最初の Ctrl+J で fcitx5 の候補窓が先頭の文節の下に出るように、候補表示中に入った更新でカーソルを強調の区間の先頭へ届ける
wave: 4
deps: []
status: pending
agent: null
base: null
worktree: null
task_branch: null
repo: sekkai
files:
  - crates/fcitx5/cpp/engine.cpp
  - crates/fcitx5/cpp/sweet_ime.h
  - crates/fcitx5/src/ffi.rs
  - crates/fcitx5/src/lib.rs
  - crates/fcitx5/tests/dbus_harness.py
  - crates/fcitx5/tests/run-dbus-harness.sh
---

# T009 — 最初の Ctrl+J で fcitx5 の候補窓が先頭の文節の下に出るように、候補表示中に入った更新でカーソルを強調の区間の先頭へ届ける

## Context

最終レビューの指摘 P002（`.project/review/PATCH-FINDINGS.md`、Source `.project/review/FINAL.md`、Locator SC2）をそのまま写す。P002 の候補窓の位置の部分はこのタスク（`crates/fcitx5`）が、E6 の変更の部分は T008（`crates/input`）が受け持つ（分けた理由は PLAN「Wave 4」の Goal）。

- **Evidence**: On text-input-v3 (GNOME Text Editor), the first Ctrl+J places the fcitx5 candidate window at the right of the preedit end instead of under the leading (HighLight) segment. Only after a full cycle does it move under 「きょうは」. So the settled display decision (caret at the start of the HighLight span, SYNTHESIS 表示) does not reach the app on entry to candidate mode, and the author recorded walkthrough step 3 as ng. Also unresolved: E10 Henkan was not observed by hand (no Japanese keyboard), so a NEEDS-USER ruling is needed on whether the machine evidence suffices. The user ruling 「その候補まで流す」 changes E6 and is a pending INTENT correction, not yet applied.
- **Fix direction**: Find out why the first candidate-mode update does not move the app's cursor rectangle. Sekkai sends caret 0, but the preedit text is probably unchanged from normal input, so the client or the frontend may not re-send the cursor. Check this through the fcitx5 Wayland frontend and the GTK4 text-input-v3 path, then make the first Ctrl+J update deliver the caret at the span start: for example, ensure a preedit update that the client re-anchors on, or re-send after the caret change. Then re-run walkthrough step 3 on GNOME Text Editor, KWrite and Firefox. Apply the E6 change through `$gsd-path-define` Corrections before patch planning, since it changes the table row and `e6_digit_approves_and_goes_to_the_end`. Ask the user to rule on E10 (Henkan observed later on a JIS keyboard, or machine evidence accepted).

E10 は INTENT Corrections C4「機械の確認で認める」で裁定済み（このタスクでは扱わない。手順書は T010）。作者の記録（walkthrough record c-1）: 「最初のCtrl-Jを押すと候補窓がpreedit末尾の右の位置に出てしまう。一周すると[きょうは]の下に出る」。KWrite・Firefox では候補表示中の項目を別に報告していない（GNOME Text Editor の既知の項目として繰り返さなかった）。SYNTHESIS「表示」: 候補表示中の対象（常に先頭の文節）だけを一つの連続した `HighLight` 区間にし、カーソルをその区間の先頭に置く（input-method-v2 で強調が届く唯一の条件）。範囲と候補は fcitx5 の `CommonCandidateList`（classicui、Hyprland では input popup surface）に出す。研究の記録（M004 evidence-domain.md）: 作者の Hyprland では IME から届くのは preedit の文字列とカーソルの始点・終点だけで、fcitx5 の input-method-v2 のフロントエンドは連続した一区間の HighLight を「カーソルがその先頭にあるときだけ」cursor の範囲として送る。候補窓の位置を決めるのは compositor と text-input のカーソル矩形（出典: fcitx5 waylandimserverv2.cpp:658-706、gtkimcontextwayland.c、Hyprland TextInput.cpp:258-295）。

今のコード: `crates/fcitx5/cpp/engine.cpp` の `SweetEngine::updateUI` が、毎回 `panel.reset()` の後に preedit（`text.setCursor(sweet_preedit_caret(ctx))`、`setClientPreedit`）と候補の列（`setGlobalCursorIndex`・`setAuxDown`）を作り、`ic->updatePreedit()` と `ic->updateUserInterface(InputPanel)` を 1 回ずつ呼ぶ。D-Bus の確認（`crates/fcitx5/tests/dbus_harness.py` の (12)）は最初の Ctrl+J で `cursor` が 0 になることを確かめて通っているので、sekkai の出すカーソルは正しく、アプリまでの途中で最初の更新の位置が使われていない見込み。

## Approach

- まず原因を確かめて Log に書く。固定した Nix の入力（`nix develop` の fcitx5・GTK4 と、作者の機の Hyprland の版）のソースを読む（固定済みの Nix の取得のほかネットワークは使わない）。候補: (a) fcitx5 の input-method-v2 のフロントエンドと classicui の popup surface（`waylandinputwindow.cpp`）が、候補窓を出した時点のカーソル矩形で置き、クライアントが新しいカーソルで送り直した矩形（text_input_rectangle）では置き直さない。(b) GTK4 の text-input-v3（`gtkimcontextwayland.c`）が、preedit の文字列が変わらずカーソルだけが変わったときに `set_cursor_rectangle` を送り直さない、または compositor が popup の次の commit まで位置を変えない。どれが原因かを、ソースの file:line と、作者の機で読めるログ（`fcitx5 -rd`、`WAYLAND_DEBUG=1` のプロトコルの名前と矩形の数値だけ。打った文字は出さない）で示す。作者の機で手で確かめる必要がある点は、Log に手順として書き、orchestrator に返す（作者に頼む）。
- 直し方は coder が決める。sekkai の側（`crates/fcitx5` の C++ と FFI）で、候補表示中に入った最初の更新から、アプリが強調の区間の先頭（カーソル 0）に候補窓を置き直す形にする。例: 候補表示中に入った更新の直後にカーソルの変化が確実に届く preedit の更新を足す、`fcitx::EventType::InputContextCursorRectChanged` を候補表示中に受けて `updateUserInterface(InputPanel)` を出し直す、など。候補表示中に入る経路（普段の入力中の Ctrl+J と変換キー、編集モードの Ctrl+J、候補表示中の Ctrl+K・下矢印で次の文節へ）のどれでも同じに効くこと。
- 変えないもの: sekkai 独自の窓を作らない（N3、E13。`scripts/check-privacy.sh` の検査 3 が通り続ける）。surrounding text を読まず書き換えない（N1、E15）。preedit の書式は下線と先頭の 1 区間の強調だけ（E14。`format_violations` が空のまま）。`crates/input`・`crates/rule`・`crates/engine`・`crates/zenz` は変えない。状態機械の `Preedit.caret` の意味（候補表示中は 0）は変えない。原因が sekkai の外だけにあり、この制約の中で sekkai の側から直せないと分かったときは、証拠を添えて NEEDS-ORCHESTRATOR で止まる（黙って手順書の注記だけにしない）。
- D-Bus の確認: 直した仕組みのうち私的な D-Bus で見える部分（例: 最初の Ctrl+J の後に、カーソル 0 の preedit の更新や `UpdateClientSideUI` がもう一度届く、`SetCursorRect` の後に候補窓の更新が届く、など）を見る場面を `crates/fcitx5/tests/dbus_harness.py` に足し、その `check` の名前を `first Ctrl+J:` で始める。その場面は直す前の build（bound tip の出力）では失敗することを一度走らせて Log に書く。合否は実物のモデルに依らない形にする。既存の場面と書式の検査はそのまま通す。
- N6（judgment）: 経路ごとの手で見る確認を、単体テストや D-Bus の自動確認の合格で置き換えない（Must not: 経路ごとの手で見る確認を、単体テストや D-Bus の自動確認の合格で置き換える）。D-Bus の場面は補助の証拠で、SC2 の根拠は作者の手で見る再確認（PLAN「Wave 4 の作者の再確認」）。
- 注釈の出典は `sekkai M006 SC2`・`sekkai M006 SC6`。識別子とコードの注釈は英語。

## Interface contract

- None

## Intent coverage

- SC2

## Acceptance criteria

1. SC2: Log に、最初の Ctrl+J の候補窓が preedit の末尾の右に出て、巡回の後に先頭の文節の下へ動く原因が、読んだソースの file:line（fcitx5 のフロントエンドか classicui、GTK4 の text-input-v3、Hyprland のどれか）と観察で書かれている。作者の機でしか確かめられない点があれば、その手順が Log にある。
2. SC2: `crates/fcitx5` の変更で、候補表示中に入る各経路（普段の入力中の Ctrl+J・変換キー、編集モードの Ctrl+J、Ctrl+K・下矢印で次の文節へ）の最初の更新から、アプリに届くカーソルが強調の区間の先頭になり、アプリが候補窓を置き直せる形になる。`crates/fcitx5/tests/dbus_harness.py` に名前が `first Ctrl+J:` で始まる `check` があり、直す前の build では失敗し（Log に一度の実行の結果）、直した build では ok になる。`sh crates/fcitx5/tests/run-dbus-harness.sh "$out"` が既存の場面とあわせてすべて ok で終わり、`format_violations` が空。
3. 差分に sekkai の `crates/input`・`crates/rule`・`crates/engine`・`crates/zenz` が含まれない。sekkai 独自の窓を作らず（`CHECK_PRIVACY_SCOPE=generated bash scripts/check-privacy.sh` が 5 検査とも ok）、`nix build` の出力が `scripts/check-nix-output.sh` を通り、`sweet-fcitx5` のテストが通る。

## Verify

```bash
git add -A && test -z "$(git status --porcelain -- crates/rule crates/engine crates/zenz)" && grep -q 'first Ctrl+J:' crates/fcitx5/tests/dbus_harness.py && out="$(nix build --no-link --print-out-paths .#default)" && bash scripts/check-nix-output.sh "$out" && CARGO_NET_OFFLINE=true nix develop -c bash -euo pipefail -c "cargo test --locked --release -p sweet-fcitx5 && sh crates/fcitx5/tests/run-dbus-harness.sh '$out' && CHECK_PRIVACY_SCOPE=generated bash scripts/check-privacy.sh"; s=$?; git reset -q; test "$s" -eq 0
```

Heavy: yes

## Log

- 2026-11-29 — created by planner (patch mode, PATCH-FINDINGS P002, candidate-window anchoring part)
