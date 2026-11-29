---
id: T008
title: 候補表示中の文字・数字・Space で選んでいる候補を本文に流し、打った文字を preedit の末尾に入れる（Corrections C4 の E6）
wave: 4
deps: [T007]
status: done
agent: build_T008
base: 8f46965ea3c128d361b147a1a36e9b0c1f165070
member_base: 73aecdfdb97ad0bb02502f1ec66764524a9dab5d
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
- 2026-11-29 — build_T008 (coder): `crates/input/src/lib.rs`: 候補表示中の `Key::Char`（数字を含む）・`Key::Space` は `flush_selected`（Ctrl+K と同じ emit + cut）で選んでいる候補を流し、`type_key` で打った文字（Space は U+3000、残りが空でも preedit に入れる）を末尾に入れて `Mode::Normal` に戻る（sekkai M006 E6、C4）。`Approved`・`approved` の鎖・`approve_in_place`・`is_approved` を削除し、`fixed_spans` はリサイズの `FixedSpan { end, surface: None }` だけ、`reselected` の集合は常に空（E7、C4・C5。コメントで出典）。普段の入力の文字・Space の処理は `type_key` に移しただけで振る舞いは同じ。Interface contract（公開 API）は変えていない。src に新しい unwrap/expect なし。テスト: `candidate.rs` に `e6_character_flushes_the_selected_candidate`・`e6_convert_after_the_flush_targets_the_rest`、`n5_nothing_is_lost` の期待値を「柿を食べたか　」に（流れた順）、`reselected.rs` を C4 後の形（承認で流れ、後ろの同じ読みは保留されない・true と false が同じ・commit_all/reset で持ち越さない）に書き直し、`forced.rs` に `e12_character_and_space_flush_in_candidate_mode_keep_the_log`。`tests/support/mod.rs` は変更不要で触っていない。
- 2026-11-29 — build_T008 Verify: task Verify（オフライン、nix develop）を実行して exit 0。sekkai-input の全テストと sweet-fcitx5 のテストが通過、crates/rule・engine・zenz の差分なし。
- 2026-11-29 — orchestrator Verify (isolate gsd-path-task/tacitype-T008): pass, exit 0; output tail:
  ```
       Running tests/edit_mode.rs (target/release/deps/edit_mode-cd4ed19e42dfe057)
       Running tests/escape.rs (target/release/deps/escape-5b0540f21515fe0c)
       Running tests/flush_rule.rs (target/release/deps/flush_rule-16123f828ea9b5bd)
       Running tests/forced.rs (target/release/deps/forced-a535688af2c6a56e)
       Running tests/keys.rs (target/release/deps/keys-0872ab2856d75624)
       Running tests/pending_romaji.rs (target/release/deps/pending_romaji-2da9f598f5a99e31)
       Running tests/period.rs (target/release/deps/period-42248d9d9907e83d)
       Running tests/preedit_limit.rs (target/release/deps/preedit_limit-e064f97c9fb75c58)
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
- 2026-11-29 — orchestrator regression Verify of T003 (isolate gsd-path-task/tacitype-T008): pass, exit 0; output tail:
  ```
       Running tests/edit_mode.rs (target/release/deps/edit_mode-cd4ed19e42dfe057)
       Running tests/escape.rs (target/release/deps/escape-5b0540f21515fe0c)
       Running tests/flush_rule.rs (target/release/deps/flush_rule-16123f828ea9b5bd)
       Running tests/forced.rs (target/release/deps/forced-a535688af2c6a56e)
       Running tests/keys.rs (target/release/deps/keys-0872ab2856d75624)
       Running tests/pending_romaji.rs (target/release/deps/pending_romaji-2da9f598f5a99e31)
       Running tests/period.rs (target/release/deps/period-42248d9d9907e83d)
       Running tests/preedit_limit.rs (target/release/deps/preedit_limit-e064f97c9fb75c58)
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
- 2026-11-29 — orchestrator regression Verify of T004 (supersedes T001) (isolate gsd-path-task/tacitype-T008): pass, exit 0; output tail:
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
- 2026-11-29 — orchestrator regression Verify of T001 retired: superseded by T004
- 2026-11-29 — orchestrator regression Verify of T006 retired: superseded by T004
