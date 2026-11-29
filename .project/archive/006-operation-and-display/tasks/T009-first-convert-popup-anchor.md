---
id: T009
title: 最初の Ctrl+J で fcitx5 の候補窓が先頭の文節の下に出るように、候補表示中に入った更新でカーソルを強調の区間の先頭へ届ける
wave: 4
deps: []
status: done
agent: build_T009
base: c819eb8b686593603230a616d058c194c7b1114c
member_base: f228a7b6e7faa94023aea6f312af5cf33d16ada0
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
- 2026-11-29 — build_T009: root cause (AC1). Sources read: GTK 4.22.5 and 3.24.52 (pinned `nix build --inputs-from . nixpkgs#gtk4.src` / `#gtk3.src`), fcitx5 5.1.24 and Hyprland main (2026-11-26) checkouts already in the session scratchpad (the running versions are fcitx5 5.1.19 and Hyprland 0.57.2; the paths cited below are the ones read). Cause is candidate (b), on the GTK client side:
  - gtk-4.22.5/gtk/gtkimcontextwayland.c:834-848 `gtk_im_context_wayland_set_cursor_location` only stores `cursor_rect`; it never sends it. The rectangle is sent only from `notify_im_change` (:143-160, `notify_cursor_location` + `commit_state`), which the IM path calls from `text_input_done` (:296-320) only when the pending preedit **text** differs from the shown one (`g_strcmp0`, :309-311) — a caret-only change sends nothing. GTK 3.24.52 modules/input/imwayland.c:286-308 and :824 are the same.
  - When it is sent, it is the rectangle of the preedit laid out before: `text_input_done` applies the preedit (preedit-changed → gtktextview.c:8946-8990 `gtk_text_layout_set_preedit_string`, which only invalidates the line, gtktextlayout.c:578-610) and calls `notify_im_change` synchronously, while the text view recomputes the spot only after revalidation, in an idle (gtktextview.c:3174-3190 `queue_update_im_spot_location`, :5171). So every sent rectangle lags one text change.
  - Hyprland places the popup only from the text-input cursor box: InputMethodPopup.cpp:80-125 `updateBox` (popup box = cursorBox + offset), re-run on every text-input commit via TextInput.cpp:231-257 `commitStateToIME` → `updateAllPopups`; TextInputV3.cpp:55-58 keeps the last rectangle. fcitx5 sends the caret correctly: waylandimserverv2.cpp:658-706 sends (cursor, highlightEnd) when the caret is at the single highlight start; classicui ignores `text_input_rectangle`.
  - Observation that matches: on the first Ctrl+J GTK sends the rectangle of normal input (caret at the end of the hiragana preedit before Ctrl+J); the converted head is shorter, so the window sits to the right of the new preedit end. On the next text change (next candidate) GTK sends the rectangle of the caret-0 layout and the window moves under the head, as recorded in walkthrough c-1. sekkai's caret 0 was correct (D-Bus (12)).
- 2026-11-29 — build_T009: fix (AC2, sekkai only, `crates/fcitx5/cpp/engine.cpp`). `updateUI` marks the first update of candidate mode (candidates shown now and not in the previous update, or shown with a commit in the same update = Ctrl+K/Down to the next segment; covers Ctrl+J/Henkan in normal input and in edit mode). For a client-preedit context it arms a per-context one-shot timer (100 ms, `EventSourceTime` owned by `SweetState`). When it fires, if the context is still focused, on sekkai and in candidate mode, the shown client preedit is sent once empty and once again unchanged, then the input panel is updated again. The empty update is a text change, so GTK sends the rectangle it has by then laid out for the caret at the head, and Hyprland moves the window under the head. State, caret, formats and candidates are untouched (E14); no new window, no surrounding text. No FFI change was needed (sweet_ime.h, ffi.rs, lib.rs, run-dbus-harness.sh unchanged). Panel-preedit contexts (XIM over-the-spot) are skipped.
- 2026-11-29 — build_T009: D-Bus scene (27) added to `crates/fcitx5/tests/dbus_harness.py` (records the order of preedit updates; pass/fail does not depend on the model). Checks named `first Ctrl+J: …` cover normal-input Ctrl+J, Henkan, edit-mode Ctrl+J, Ctrl+K and Down to the next segment, and that cycling (the second Ctrl+J) is not repeated. Run of the new harness on the pre-fix build /nix/store/lfh62gygj2i2f0xhq7np5nz8r5csjsba-sekkai-0.1.0: 5 FAILED, exactly the five `… shown again after an empty update …` checks; all 134 other checks ok.
- 2026-11-29 — build_T009: Verify (offline, ends with `git reset -q`) exit 0. Fixed build /nix/store/1qfpi0m487i654b5wsmc8wkhqg8a5b33-sekkai-0.1.0; check-nix-output ok; `cargo test --locked --release -p sweet-fcitx5` all ok; run-dbus-harness ALL PASSED (the new `first Ctrl+J:` checks ok, `format_violations` []); check-privacy (generated) all ok. Diff: crates/fcitx5/cpp/engine.cpp, crates/fcitx5/tests/dbus_harness.py.
- 2026-11-29 — build_T009: for the author to check by hand (N6; the D-Bus scene is supporting evidence only). Walkthrough step 3 on GNOME Text Editor, KWrite and Firefox: on the first Ctrl+J (also Henkan, Ctrl+J in edit mode, Ctrl+K/Down to the next segment) the window may first appear at the old place and must move under the leading segment within about 0.1 s; the preedit must not visibly flicker or be inserted into the document. Firefox is the risk to watch: the refresh makes the client see preedit-changed(empty) then preedit-end, then a new preedit-start; nothing may be committed into the page by that. If something looks wrong, record `fcitx5 -rd` and `WAYLAND_DEBUG=1 gnome-text-editor 2>&1 | grep -oE 'set_cursor_rectangle\([^)]*\)|preedit_string|done'` (`-o` keeps the protocol names and rectangle numbers only, never the typed text).
- 2026-11-29 — orchestrator Verify (isolate gsd-path-task/tacitype-T009): pass, exit 0; output tail:
  ```
  
  warning: `sweet-engine` (lib) generated 11 warnings
      Finished `release` profile [optimized + debuginfo] target(s) in 0.01s
       Running unittests src/lib.rs (target/release/deps/sweet_fcitx5-22ee83e4d62df899)
       Running tests/config_txt.rs (target/release/deps/config_txt-9c5acc0a7cf1a09e)
       Running tests/keysym.rs (target/release/deps/keysym-d65670c2a6c0ff8c)
       Running tests/worker.rs (target/release/deps/worker-a678c491f564f602)
     Doc-tests sweet_fcitx5
  check-privacy: ok tree: git status --untracked-files=all に生成物・辞書・モデルのパスはない（CHECK_PRIVACY_SCOPE=generated）
  check-privacy: ok index: git ls-files に *.dict *.dic *.safetensors *.swz *.gguf *.jsonl *.log はない
  check-privacy: ok index: 追跡している *.tsv は名指しした同梱データと許可リストだけ
  check-privacy: ok index: 範囲外のクレート・android/・macos/・simeji・reports.rs・更新確認・旧 Session のパスに追跡ファイルはない
  check-privacy: ok code: crates/ のソースに curl・simeji・std::net・ソケット・HTTP クライアント・surrounding text の語はない
  check-privacy: ok code: crates/ のソースの Command::new は許可（0 件）の外にない
  check-privacy: ok code: fcitx5 クレート・状態機械・規則のクレートに ZenzReranker・with_reranker・with_history・with_user_dict・correct_with_gain・UndoCommit・ファイルへの書き込みの API の参照はない
  check-privacy: ok code: crates/ のソースに窓を作る API（GTK・Qt・Wayland の surface・layer shell・xcb・Xlib）はない
  check-privacy: ok code: crates/fcitx5/cpp の候補は CommonCandidateList だけを通り、ほかの候補の列と fcitx::UserInterface の継承はない
  check-privacy: ok crates: 依存の木に reqwest・ureq・hyper・curl・isahc・eframe はない
  check-privacy: ok deps: 依存のソースの外部コマンド・通信・動的ロードの箇所は許可リストと一致（7 件）
  check-privacy: すべて ok
  ```
- 2026-11-29 — orchestrator regression Verify of T004 (supersedes T002) (isolate gsd-path-task/tacitype-T009): pass, exit 0; output tail:
  ```
   --> crates/engine/src/special.rs:5:15
    |
  5 | pub(crate) fn bracket_candidate(reading: &str) -> Option<&'static str> {
    |               ^^^^^^^^^^^^^^^^^
  
  warning: `sweet-engine` (lib) generated 11 warnings
      Finished `release` profile [optimized + debuginfo] target(s) in 0.01s
       Running tests/config_txt.rs (target/release/deps/config_txt-9c5acc0a7cf1a09e)
  check-privacy: ok tree: git status --untracked-files=all に生成物・辞書・モデルのパスはない（CHECK_PRIVACY_SCOPE=generated）
  check-privacy: ok index: git ls-files に *.dict *.dic *.safetensors *.swz *.gguf *.jsonl *.log はない
  check-privacy: ok index: 追跡している *.tsv は名指しした同梱データと許可リストだけ
  check-privacy: ok index: 範囲外のクレート・android/・macos/・simeji・reports.rs・更新確認・旧 Session のパスに追跡ファイルはない
  check-privacy: ok code: crates/ のソースに curl・simeji・std::net・ソケット・HTTP クライアント・surrounding text の語はない
  check-privacy: ok code: crates/ のソースの Command::new は許可（0 件）の外にない
  check-privacy: ok code: fcitx5 クレート・状態機械・規則のクレートに ZenzReranker・with_reranker・with_history・with_user_dict・correct_with_gain・UndoCommit・ファイルへの書き込みの API の参照はない
  check-privacy: ok code: crates/ のソースに窓を作る API（GTK・Qt・Wayland の surface・layer shell・xcb・Xlib）はない
  check-privacy: ok code: crates/fcitx5/cpp の候補は CommonCandidateList だけを通り、ほかの候補の列と fcitx::UserInterface の継承はない
  check-privacy: ok crates: 依存の木に reqwest・ureq・hyper・curl・isahc・eframe はない
  check-privacy: ok deps: 依存のソースの外部コマンド・通信・動的ロードの箇所は許可リストと一致（7 件）
  check-privacy: すべて ok
  ```
- 2026-11-29 — orchestrator regression Verify of T002 retired: superseded by T004
