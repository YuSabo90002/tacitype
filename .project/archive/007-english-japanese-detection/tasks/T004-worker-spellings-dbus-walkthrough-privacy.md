---
id: T004
title: worker から judge_spelled に綴りを渡し、D-Bus の確認と手順書に英日の判別の場面を足し、秘匿検査で補正と学習の口がないことを確かめる
wave: 2
deps: [T001, T003]
status: done
agent: build_T004
base: 51f792356ff0a01f9ae17dc065e0088cbc593fd4
member_base: 2c6abceded9c8a278ad9cbe249e270d84f4b1efb
worktree: null
task_branch: null
repo: sekkai
files:
  - crates/fcitx5/src/worker.rs
  - crates/fcitx5/tests/worker.rs
  - crates/fcitx5/tests/dbus_harness.py
  - docs/walkthrough.md
  - README.md
  - scripts/check-privacy.sh
  - scripts/tests/check-privacy-test.sh
---

# T004 — worker から judge_spelled に綴りを渡し、D-Bus の確認と手順書に英日の判別の場面を足し、秘匿検査で補正と学習の口がないことを確かめる

## Context

INTENT SC2: text-input-v3 のアプリで、手順を書いた確認に沿って、日本語の途中に英単語＋空白を打つと英単語がそのまま英語として流れ、その左の保留が決定する。SC3: X11 のアプリで、手順を書いた確認に沿って、英語とも日本語とも読める語が保留中の文節として残り、右の文脈を打つと決まる。SC4: sekkai の秘匿検査が通り、判別の経路から打ち間違いの補正の関数が参照されていない（E11: 範囲は sekkai の追跡されているファイルのうち `crates/input`・`crates/rule`・`crates/fcitx5`、調べ方は `scripts/check-privacy.sh` の検査、合格はその検査が ok）。E10（ユーザーの裁定「IM モジュールだけ」）: 確認のアプリは text-input-v3 が GNOME Text Editor（GTK4）、X11 が IM モジュールの mousepad。起動の行は M006 の手順書の形（`setsid -f … nix shell …`）。T003 が `JudgeTicket.spellings` を、T001 が `Judge::judge_spelled` を足した。worker（`crates/fcitx5/src/worker.rs`）は今は `judge.judge(&ticket.request())` を呼ぶ。D-Bus の確認（`crates/fcitx5/tests/dbus_harness.py`、`type_text`・`check`・`finding:` の形）は私的な fcitx5 で ASCII を打てる。手順書（`docs/walkthrough.md`）は M006 で 5 つの節（`## text-input-v3（GTK4・Qt 6・Firefox）`・`## text-input-v1（Chromium）`・`## IM モジュール`・`## XIM`・`## 候補窓`）と `## 記録欄` を持つ。

## Approach

- worker: 判定を `judge.judge_spelled(&ticket.request(), &ticket.spellings)` で呼ぶように変える（Interface contract）。ほかの worker の振る舞い（最新の依頼だけを残す、`catch_unwind`、判定の差し替え）は変えない。`crates/fcitx5/tests/worker.rs` に、`judge_spelled` を上書きしたテスト用の判定で、`spellings` がそのまま届くことを足す。既存の worker のテストは変えずに通す。`crates/fcitx5/src/keysym.rs` と `crates/fcitx5/tests/keysym.rs` は変えない（E12）。
- D-Bus の確認: 既存の場面を壊さずに、英日の判別の場面を足す。合否はモデルに依らない形にし、モデルに依るものは `finding:` に出す（M006 の約束）: (1) 英単語＋Space（日本語を打った後に `test` と Space。空白なしで日本語に続く `kyouhatest` ＋Space も）: Space の後に確定文字列が `test ` で終わり、その前に左の読み（`kyouhatest` では `kyouha` の日本語）が流れ、preedit が空（E2・C4）。(2) 大文字小文字（`GitHub` ＋Space）: 確定文字列が `GitHub ` で終わる。(3) 句点・Enter の直前の英単語: 空白なしで流れる。(4) 両方に読める語（`made` ＋Space）: Space の時点で確定文字列が増えず preedit が残り、右の文脈を打って Enter で全部が流れる。流れた表記（英字か仮名か）を `finding:` に出す。打鍵の英字が確定文字列か preedit のどちらかに残る（N4）。テストの文は作った中立の文だけ。作者の fcitx5 に触れない（`run-dbus-harness.sh` の私的な D-Bus だけ）。
- 手順書: 新しい節 `## 英日の判別` を足し、その下に `### text-input-v3（GNOME Text Editor）` と `### IM モジュール（mousepad）` を置く。各小節に、起動の行（M006 の手順書の行をそのまま使う。入っていないときの `setsid -f env … nix shell nixpkgs#… -c …` の行を必ず書く）、繋がった方式の確かめ方、確認に使う文（作った中立の文。日本語の途中の英単語＋Space、大文字を含む英単語、大文字で始まる日本語のローマ字、句点・Enter の直前の英単語、両方に読める語＋Space と右の文脈が日本語の場合と英語の場合、保留中の Ctrl+J）、各場面で見えるはずのもの（PLAN の Surface contract の States と Walkthrough のとおり）を書く。`## 記録欄` に書式 `### YYYY-MM-DD 英日の判別 <経路> <アプリ名>`（日付・アプリ名と版・繋がった方式・各場面の ok/ng・保留中に見えた表記・流れた表記・本文に入った英字の部分・気づいた点）を足す。起動の行は作者が最終レビューの前に 1 回走らせて記録を残すことを書く（LESSONS 006）。`## 機械で確かめる部分` に足した D-Bus の場面を書き足す。XIM の経路での英日の判別の確認は書かない（範囲外）。既存の節の見出しは変えない。
- N5（judgment）— Must not: 経路ごとの手で見る確認を、単体テストや D-Bus の自動確認の合格で置き換える。Detail: SC2・SC3 の根拠が、そのアプリで作者が見た記録を挙げているかを見る。手順書に、D-Bus の確認と単体テストは補助の証拠で、SC2・SC3 の証拠は作者が記録欄に残した経路ごとの記録だと書く。
- README: 「まだできないもの」から英日の判別の行（英日の判別と、明らかな英単語＋空白での強制決定）を除き、「できること」に M007 の英日の判別（英単語＋Space で半角の空白を付けて流す、打鍵のとおりの大文字小文字、両方に読める語の保留、候補窓の英語の綴り、半角/全角は IME の切り替えのまま）を足す。打ち間違いの補正と学習はしないことを書く。
- 秘匿検査（SC4・E11・N1・N2）: 検査 3 の禁止の参照（`ref_re`、今は `crates/fcitx5/src/`・`crates/fcitx5/cpp/`・`crates/input/src/`・`crates/rule/src/`）に `note_typed_word`（打った語を入力をまたいで覚える。N2）を足し、見出しの注釈に `sekkai M007 SC4・E11・N1・N2` を書く。`correct_with_gain` などの既存の禁止は残す。`scripts/tests/check-privacy-test.sh` に、`note_typed_word` を置いた仮のソースで検査が落ちる場合を足す。ほかの検査は変えない。

## Interface contract

- 【`JudgeTicket.spellings`（T003 が定義し、T004 が使う）】
- `pub struct JudgeTicket` に `pub spellings: Vec<sekkai_rule::SpanCandidate>` を足す: `reading` の中の英語の語（`classify` が `English` か `Both`）ごとに 1 つ、`start`・`end` は `reading` のバイト位置（文字の境界、昇順、重ならない）、`surface` は打鍵のとおりの大文字小文字の綴り。語がなければ空。`request()` の形は変えない（`spellings` は `Request` に入らない）
- 判定の呼び出し側は `judge.judge_spelled(&ticket.request(), &ticket.spellings)` を呼び、戻りを今までどおり `apply_judgment(&ticket, &resp)` に渡す
- 【`Judge::judge_spelled`（T001 が定義し、T003・T004 が使う）】
- `crates/rule/src/engine.rs` の `pub trait Judge` に足す既定の実装つきのメソッド（`judge`・`draft` はそのまま）: `fn judge_spelled(&mut self, req: &Request<'_>, spellings: &[SpanCandidate]) -> anyhow::Result<Response> { let _ = spellings; self.judge(req) }`
- `spellings`: `req.reading` のバイト位置の範囲 `[start, end)`（文字の境界、昇順、重ならない）と、その範囲の英語の綴り `surface`（ASCII、打鍵のとおりの大文字小文字）。空なら `judge(req)` と同じ。
- `Engine` の上書き: 空なら `judge` と同じ応答（`elapsed` を除く）。空でなければ、各綴りをその範囲の候補にして zenz で順位をつけ、その範囲に重なる文節の `SegmentView.candidates` に綴りが入る（綴りが 1 番目なら `SegmentView.surface` が綴り）。範囲が正しくなければ `Err`。

## Intent coverage

- SC2
- SC3
- SC4

## Acceptance criteria

1. worker が `judge_spelled(&ticket.request(), &ticket.spellings)` で判定を呼び、`crates/fcitx5/tests/worker.rs` の新しいテストが `spellings` がそのまま判定に届くことを固定して通る。既存の worker のテストは変えずに通る。
2. README の「まだできないもの」に英日の判別の行がなく、「できること」に M007 の英日の判別の振る舞い（英単語＋Space、大文字小文字、両方に読める語の保留、候補窓の英語の綴り、半角/全角は IME の切り替えのまま、補正と学習はしない）が「半角の空白」の語を含めて書かれている。
3. SC2・SC3・E10（criterion SC2）: `docs/walkthrough.md` に `## 英日の判別` と、その下の `### text-input-v3（GNOME Text Editor）`・`### IM モジュール（mousepad）` があり、各小節に `setsid -f … nix shell …` の起動の行（`setsid -f env -u GTK_IM_MODULE -u QT_IM_MODULE nix shell nixpkgs#gnome-text-editor -c gnome-text-editor`、`setsid -f env GDK_BACKEND=x11 GTK_IM_MODULE=fcitx XMODIFIERS=@im=fcitx nix shell nixpkgs#xfce.mousepad -c mousepad`）、繋がった方式の確かめ方、確認に使う文、Surface contract の場面ごとに見えるはずのものが書かれ、`## 記録欄` に書式 `### YYYY-MM-DD 英日の判別 <経路> <アプリ名>` があり、D-Bus の確認と単体テストが SC2・SC3 の記録の代わりにならないこと（N5）が書かれている。M006 の 5 つの節の見出しはそのまま。
4. SC2（自動の補助）: D-Bus の確認の英単語＋Space・大文字小文字・句点と Enter の直前の英単語の場面が、私的な fcitx5 で ok で終わる（確定文字列が `test `・`GitHub ` で終わる、左の読みが先に流れる、句点・Enter の直前の英単語は空白なし）。
5. SC3（自動の補助）: D-Bus の確認の両方に読める語の場面が、`made` ＋Space の時点で確定文字列を増やさず preedit を残し、右の文脈と Enter で全部が流れて、打鍵の英字が失われない形で ok で終わり、流れた表記を `finding:` に出す。
6. SC4・E11・N1・N2（criterion SC4）: `scripts/check-privacy.sh` の検査 3 の禁止の参照に `note_typed_word` があり、注釈に `sekkai M007` があり、`CHECK_PRIVACY_SCOPE=generated bash scripts/check-privacy.sh` が全部 ok で通り（`crates/fcitx5`・`crates/input`・`crates/rule` のソースに `correct_with_gain`・`with_history`・`with_user_dict`・`note_typed_word` とファイルへの書き込みの API がない）、`scripts/tests/check-privacy-test.sh` が `note_typed_word` の落ちる場合を含めて通る。
7. 差分に `crates/input`・`crates/rule`・`crates/engine`・`crates/zenz`・`crates/fcitx5/src/keysym.rs`・`crates/fcitx5/tests/keysym.rs` が含まれず（E12）、ワークスペース全体のテストと keysym のテストが通る。

## Verify

```bash
git add -A && test -z "$(git status --porcelain -- crates/input crates/rule crates/engine crates/zenz crates/fcitx5/src/keysym.rs crates/fcitx5/tests/keysym.rs)" && grep -q 'judge_spelled' crates/fcitx5/src/worker.rs && grep -qxF '## 英日の判別' docs/walkthrough.md && grep -qxF '### text-input-v3（GNOME Text Editor）' docs/walkthrough.md && grep -qxF '### IM モジュール（mousepad）' docs/walkthrough.md && grep -qF 'setsid -f env -u GTK_IM_MODULE -u QT_IM_MODULE nix shell nixpkgs#gnome-text-editor -c gnome-text-editor' docs/walkthrough.md && grep -qF 'setsid -f env GDK_BACKEND=x11 GTK_IM_MODULE=fcitx XMODIFIERS=@im=fcitx nix shell nixpkgs#xfce.mousepad -c mousepad' docs/walkthrough.md && grep -qF 'YYYY-MM-DD 英日の判別' docs/walkthrough.md && ( for h in '## text-input-v3（GTK4・Qt 6・Firefox）' '## text-input-v1（Chromium）' '## IM モジュール' '## XIM' '## 候補窓' '## 記録欄'; do grep -qxF "$h" docs/walkthrough.md || exit 1; done ) && grep -q 'note_typed_word' scripts/check-privacy.sh && grep -q 'sekkai M007' scripts/check-privacy.sh && grep -q 'note_typed_word' scripts/tests/check-privacy-test.sh && grep -qF '半角の空白' README.md && ! grep -qxF -- '- 英日の判別と、明らかな英単語＋空白での強制決定。' README.md && out="$(nix build --no-link --print-out-paths .#default)" && bash scripts/check-nix-output.sh "$out" && CARGO_NET_OFFLINE=true nix develop -c bash -euo pipefail -c "cargo test --workspace --locked --release && cargo test --locked --release -p sweet-fcitx5 --test keysym --test worker && sh crates/fcitx5/tests/run-dbus-harness.sh '$out' && CHECK_PRIVACY_SCOPE=generated bash scripts/check-privacy.sh && bash scripts/tests/check-privacy-test.sh"; s=$?; git reset -q; test "$s" -eq 0
```

Heavy: yes

## Log

- 2026-11-29 — created by planner
- 2026-11-29 — build_T004: worker は `judge.judge_spelled(&job.ticket.request(), &job.ticket.spellings)` を呼ぶ（ほかの振る舞いは不変）。tests/worker.rs に `judge_spelled` を上書きした判定で `Made` の綴り（0..6）と空の綴りがそのまま届くテストを追加。dbus_harness.py に場面 (28)〜(32)（kyouha→test＋Space と kyouhatest＋Space、GitHub＋Space、句点・Enter の直前の英単語、made＋Space の保留→ikimasu＋Enter、Made の Ctrl+J に綴り）を追加。所見: made は Space の時点で `まで　` と表示、右の文脈の後に `made　いきます` に変わり、`made いきます` として流れた。walkthrough.md に `## 英日の判別`（text-input-v3（GNOME Text Editor）・IM モジュール（mousepad）の小節、起動の行、確認に使う文、N5、実物のモデルの所見）、機械で確かめる部分の追記、記録欄の書式 `### YYYY-MM-DD 英日の判別 <経路> <アプリ名>` を追加。README の「まだできないもの」から英日の判別の行を除き、「できること」に M007 を追加。check-privacy.sh の検査 3 に `note_typed_word` を追加（注釈 sekkai M007 SC4・E11・N1・N2）、自己テストに correct_with_gain・note_typed_word の落ちる場合を追加（33 件）。Verify（task の Verify をそのまま実行、オフライン）: exit 0 — cargo test --workspace ok、keysym・worker ok、D-Bus の確認 ALL PASSED、check-privacy すべて ok、check-privacy-test 33 件すべて期待どおり。git reset -q 済み。
- 2026-11-29 — orchestrator Verify (isolate gsd-path-task/tacitype-T004): pass, exit 0; output tail:
  ```
    |
  5 | pub(crate) fn bracket_candidate(reading: &str) -> Option<&'static str> {
    |               ^^^^^^^^^^^^^^^^^
  
  warning: `sweet-engine` (lib) generated 11 warnings
      Finished `release` profile [optimized + debuginfo] target(s) in 0.01s
       Running tests/keysym.rs (target/release/deps/keysym-d65670c2a6c0ff8c)
       Running tests/worker.rs (target/release/deps/worker-a678c491f564f602)
  check-privacy: ok tree: git status --untracked-files=all に生成物・辞書・モデルのパスはない（CHECK_PRIVACY_SCOPE=generated）
  check-privacy: ok index: git ls-files に *.dict *.dic *.safetensors *.swz *.gguf *.jsonl *.log はない
  check-privacy: ok index: 追跡している *.tsv は名指しした同梱データと許可リストだけ
  check-privacy: ok index: 範囲外のクレート・android/・macos/・simeji・reports.rs・更新確認・旧 Session のパスに追跡ファイルはない
  check-privacy: ok code: crates/ のソースに curl・simeji・std::net・ソケット・HTTP クライアント・surrounding text の語はない
  check-privacy: ok code: crates/ のソースの Command::new は許可（0 件）の外にない
  check-privacy: ok code: fcitx5 クレート・状態機械・規則のクレートに ZenzReranker・with_reranker・with_history・with_user_dict・correct_with_gain・note_typed_word・UndoCommit・ファイルへの書き込みの API の参照はない
  check-privacy: ok code: crates/ のソースに窓を作る API（GTK・Qt・Wayland の surface・layer shell・xcb・Xlib）はない
  check-privacy: ok code: crates/fcitx5/cpp の候補は CommonCandidateList だけを通り、ほかの候補の列と fcitx::UserInterface の継承はない
  check-privacy: ok crates: 依存の木に reqwest・ureq・hyper・curl・isahc・eframe はない
  check-privacy: ok deps: 依存のソースの外部コマンド・通信・動的ロードの箇所は許可リストと一致（7 件）
  check-privacy: すべて ok
  ```
