---
id: T002
title: 状態機械が流した文節（打鍵つきの piece）・選び直し・編集モードの出入り・素通りの BackSpace・区切りを起きた順の事象として渡す
wave: 1
deps: []
status: done
agent: build_T002
base: 76438476266179833ec94e70979ffd24ba70ebe4
member_base: bd24d274713f623d7829196019eecdefc63da3f9
worktree: null
task_branch: null
repo: sekkai
files:
  - crates/input/src/lib.rs
  - crates/input/src/log.rs
  - crates/input/tests/log_events.rs
---

# T002 — 状態機械が流した文節（打鍵つきの piece）・選び直し・編集モードの出入り・素通りの BackSpace・区切りを起きた順の事象として渡す

## Context

INTENT SC1 は、区切り・打鍵・流した文節・選び直し・編集モードの出入り・素通りの BackSpace の回数をログに残すことを求める（SYNTHESIS「入力ログの設計」）。流す文字列はすべて `crates/input/src/lib.rs` の `emit()` を通るが、きっかけは記録せず、打鍵は文節ごとに分けて持っていない（`keys` の 1 本の文字列と、表の 1 行が切れた後の打鍵のない仮名 `head`。evidence-codebase「state-machine events」）。このタスクは、状態機械が自分では何も書かずに（この crate はファイル・通信・プロセスの入出力をしない、sekkai M001 N4）、起きたことを事象の列として渡す口 `take_log_events` を作り、流した読みを打鍵つきの piece に分ける写し方を決めて固定する（SYNTHESIS For the planner「Wave-1 blockers」）。区切りはユーザーの裁定で preedit が空でも記録する（INTENT E5、C1「区切りを記録する」）が、流す動きと左の文脈（確定ログ）の扱いは変えない。IME を通らない打鍵（IME がオフ、Ctrl・Alt つき）はそもそも状態機械に届かないので、ここでは扱わない（E19。fcitx5 の層は T003）。

## Approach

- 形と意味は Interface contract「sekkai-input の記録の事象」のとおり。型は新しいモジュール crates/input/src/log.rs に置いて crate root から再公開し、事象をためる場所を `InputMachine` に足す（`with_config` で空）。`emit` の呼び出し元（`flush_all`・`flush_prefix`・`flush_period`・`flush_selected`・`english_space`）に、きっかけ（`FlushTrigger`）と、流した読みの範囲を piece に分けるための情報を渡す形に直す。ためた事象は `take_log_events` だけが取り出す。
- piece の切り方: 流す読み `[0, end)` の中の判定済みの文節の終わりのうち、`clean_cut` で打鍵の位置が決まるところで切る。切れない文節の終わりは次の文節とまとめる。各 piece の `keys` は、その piece の読みの始まりと終わりのきれいな切れ目の間の打鍵（`drop_reading_prefix` が残す打ちかけのローマ字は次の piece と重なってよい）。`head` の仮名の分には打鍵がない。英語の語の piece（`english_space`・`period_english`・`flush_all(true)` の英単語、`flush_selected` の綴り、`is_spelling` で綴りに決まった両方に読める語）は 1 つの piece で `english = true`、後ろの U+0020 を含む。`reading` は打鍵のとおりの綴り。
- 不変条件（`Flush` の `surface` をつなぐと `take_commit` の戻りをつないだものと同じ）をテストの補助関数にして、すべての場面のテストで確かめる。打鍵が失われない（M001 N8）ことは変えない。
- `Reselect` は `flush_selected` で、流す項目の添字が 0 でないときだけ。`EditEnter`・`EditEnd`・`EditCancel` は `enter_edit` の成功・`end_edit`（と `commit_all` の中の編集の終わり）・`restore_edit`。`PassBackspace` は `handle_normal` の `Key::Backspace` で preedit が空のとき。`Boundary` は `handle_normal`（と候補表示中の Enter・編集モードで左端を越えた Left）と `commit_all`・`reset` の公開の呼び出しで、1 つのキーや呼び出しで 1 つだけ（移動キーが中で呼ぶ `commit_all` は `Move` だけを出すように、公開の `commit_all` と中の流しを分ける）。
- 振る舞いを変えない: 何がいつ流れるか、`take_commit` の戻り、preedit、確定ログ（左の文脈）、判定の依頼（`judge_ticket` の `generation` を含む）、候補・編集モードの動きは、事象を足す前と同じ。今のテスト（`crates/input/tests/*.rs`）は変えずに全部通る。`InputConfig`・`JudgeTicket` に項目を足さない（足すとそれを項目をすべて書いて作るテストのファイルが壊れる。LESSONS 005）。
- テストは `crates/input/tests/log_events.rs` に、`mod support;` で今の `crates/input/tests/support/mod.rs`（`Mock` と駆動の関数）を変えずに使って書く。文は作った中立の文だけ。
- 状態機械はファイル・通信・プロセスの入出力をしない（crate の文書の注釈のまま）。`sekkai-log` に依存しない（N2: ログの読み戻しの口が状態機械から届かない）。記録の可否・英語の文字数だけの扱い・時刻・ファイルは fcitx5 の層（T003）の仕事で、ここではしない。

## Interface contract

- 【sekkai-input の記録の事象（T002 が定義し、T003 が使う）】
- `sekkai-input`（lib `sekkai_input`）の crate root から次を公開する。`sekkai-input` は `sekkai-log` に依存せず、ファイル・通信・プロセスの入出力をしない。既存の公開名（`InputMachine` の既存のメソッド、`Key`・`Mode`・`SpanKind`・`Preedit`・`Candidates`・`JudgeTicket`・`InputConfig`・`Comma`・`Punct` ほか）は名前・シグネチャ・振る舞いを変えない:

```rust
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LogEvent {
    Flush(FlushPiece),
    /// A candidate other than item 0 (the judged surface) was flushed; emitted right
    /// before that Flush.
    Reselect { before: String, after: String, english: bool },
    EditEnter,
    EditEnd,
    EditCancel,
    /// BackSpace in normal input with an empty preedit (the application gets it).
    PassBackspace,
    Boundary(BoundaryCause),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FlushPiece {
    pub surface: String,
    pub reading: String,
    pub keys: String,
    pub english: bool,
    pub trigger: FlushTrigger,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FlushTrigger { Judgment, Period, Punct, EnglishSpace, Enter, Move, CommitAll, Approve, Candidate, Limit }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BoundaryCause { Enter, Move, CommitAll }

impl InputMachine {
    /// The events since the last call, in the order they happened (drains).
    pub fn take_log_events(&mut self) -> Vec<LogEvent>;
}
```

- 不変条件: ある期間の `Flush` の `surface` を順につなぐと、同じ期間の `take_commit` の戻りを順につないだものと同じ。事象は起きた順で、`take_log_events` は取り出した分を消す（2 回続けて呼ぶと 2 回目は空）
- piece: 1 回の流しの読みを、判定済みの文節の終わりのうちきれいな打鍵の切れ目（その左右の打鍵をそれぞれだけで組むと読みになる位置）で分けた 1 つ。表の 1 行が文節の境をまたぐときは、またいだ文節どうしを 1 つの piece にする。英語の語（打鍵のとおりの綴りで流れた語、英語の綴りの候補で流れた語、綴りに決まった両方に読める語）は 1 つの piece で `english = true`、その後ろに一緒に流れた U+0020 はその piece の `surface` に入る。英語の語の前に一緒に流れた日本語は、その前の別の piece
- `surface`: その piece として本文に流れた文字列。`reading`: その piece の読み（状態機械の読みのとおり。U+3000・句読点を含む）。英語の piece の `reading` は打鍵のとおりの綴り（後ろの空白を含まない）。`keys`: その piece の読みを作った打鍵（打った順、印字できる ASCII と U+3000）。最後の打ちかけのローマ字（`kitt|e` の 2 つ目の `t`）は次の piece の `keys` と重なってよい。打鍵に対応しない仮名（流しで表の 1 行が切れた後に残った仮名）の分は入らない。preedit の中の BackSpace で消した打鍵は入らない
- `trigger`: 判定による流し → `Judgment`、句点の後の打鍵での句点までの流し → `Period`、前の文節のない句読点のすぐの流し（打鍵の時と判定の時の両方）→ `Punct`、英単語＋Space（その前の日本語の piece も）→ `EnglishSpace`、Enter（普段の入力と候補表示中）→ `Enter`、移動キーと普段の入力の Escape（編集モードで左端を越えた Left を含む）→ `Move`、`commit_all`・`reset` → `CommitAll`、普段の入力の Ctrl+K → `Approve`、候補表示中の Ctrl+K・Down・文字・Space での選んだ候補の流し → `Candidate`、preedit の上限 → `Limit`
- `Reselect`: 候補表示中に流した候補が 1 番目（判定の表記）でないとき、その `Flush` の直前に 1 つ。`before` は 1 番目の候補の表記、`after` は流した候補の表記、`english` はどちらかが英語の綴りなら真
- `EditEnter`: 編集モードに入ったとき。`EditEnd`: Escape 以外で編集モードを終えたとき（`commit_all` で流したときも、流す事象の前に）。`EditCancel`: Escape で BackSpace の直前に戻したとき
- `Boundary`: 普段の入力と候補表示中の Enter ごとに `Boundary(Enter)`（preedit が空でも。流す事象の後）、移動キー・普段の入力の Escape ごとに `Boundary(Move)`（preedit が空でも。流す事象の後）、`commit_all`・`reset` の呼び出しごとに `Boundary(CommitAll)`（preedit が空でも。流す事象の後）。1 つのキーや呼び出しで出る区切りは 1 つだけ（移動キーの中の `commit_all` は `Move` だけを出す）。編集モードの Enter（何も流さず食べる）は区切りを出さない
- `PassBackspace`: 普段の入力で preedit が空のときの BackSpace（`handle` が false を返す）ごとに 1 つ。消えた内容は持たない

## Intent coverage

- SC1

## Acceptance criteria

1. crate root に Interface contract の `LogEvent`・`FlushPiece`・`FlushTrigger`・`BoundaryCause` と `InputMachine::take_log_events` があり、2 回続けて呼ぶと 2 回目は空。`crates/input/Cargo.toml` の依存は変わらない（`sekkai-log` を含まない）。
2. SC1・M008 E5（criterion SC1）: `crates/input/tests/log_events.rs` が、同じ機械の事象が起きた順に並ぶことと、裁定（INTENT E5）「入力コンテキストの区切り（Enter・移動キー・確定ログの無効化）は preedit が空でも記録する。流す動きと左の文脈の扱いは変えない」を固定して通る: 判定による流し・句点の後の打鍵・前の文節のない句読点・英単語＋Space・Enter・移動キー・Escape・`commit_all`・`reset`・Ctrl+K・候補表示中の Ctrl+K と文字と Space と Enter・preedit の上限の各場面で、`Flush` の `surface` をつなぐと `take_commit` の戻りをつないだものと同じで、`trigger` が Interface contract の対応のとおり。preedit が空の Enter・移動キー・`commit_all` はそれぞれ `Boundary(Enter)`・`Boundary(Move)`・`Boundary(CommitAll)` を 1 つだけ出し、preedit があるときは流す事象の後に 1 つだけ出す。事象を取り出しても取り出さなくても、流れる文字列・preedit・次の `judge_ticket` の `left_context` が同じ（左の文脈の扱いを変えない）。
3. SC1: 打鍵の写し方（`crates/input/tests/log_events.rs`）: 判定で 2 つの文節がきれいな切れ目で流れると `Flush` が 2 つで、それぞれの `reading`・`surface`・`keys`（例: `kyou` と `ha`）が文節ごとに分かれる。表の 1 行が文節の境をまたぐ場面では、またいだ文節が 1 つの piece になる。打ちかけのローマ字が残る場面（`kitt|e`）で、流した piece の `keys` が流した読みを作る打鍵で始まり、残りの打鍵が失われない。preedit の中の BackSpace で消した打鍵は `keys` に入らない。`keys` の文字は印字できる ASCII と U+3000 だけ。
4. SC1: 英語の piece（`crates/input/tests/log_events.rs`）: 日本語の後の英単語＋Space（`kyouha` の後の `test`、空白なしの `kyouhatest`）で、日本語の piece（`english = false`、`trigger = EnglishSpace`）の後に英語の piece（`surface` が `test `、`reading` と `keys` が `test`、`english = true`）が来る。大文字を含む語（`GitHub`）は `surface` が `GitHub `。句点・Enter の直前の英単語、候補表示中の英語の綴りの流し、綴りに決まって流れた両方に読める語も `english = true` の 1 つの piece。
5. 選び直し: Ctrl+J の後に Ctrl+J（次の候補）で Ctrl+K を押すと `Reselect { before: 1 番目の表記, after: 流した表記 }` が、その `Flush`（`trigger = Candidate`）の直前に 1 つ出る。1 番目のまま流すと `Reselect` は出ない。英語の綴りが前か後なら `english = true`。
6. 編集モード: 決定済みの末尾での BackSpace で `EditEnter`、編集モードの Enter で `EditEnd`（`Boundary` は出ない）、Escape で `EditCancel`、編集中の `commit_all` で `EditEnd` が流す事象の前に出る。
7. SC1・M008 E19（criterion SC1）: 普段の入力で preedit が空の BackSpace ごとに `PassBackspace` が 1 つ出て、ほかの事象（`Flush` など）は出ず、事象は消えた内容を持たない。preedit がある BackSpace は `PassBackspace` を出さない。
8. `crates/input/tests` の今のテストが変えずに全部通り、`crates/rule`・`crates/engine`・`crates/zenz` に差分がなく、`CHECK_PRIVACY_SCOPE=generated bash scripts/check-privacy.sh` が ok で終わる（状態機械にファイルへの書き込みの API がない）。

## Verify

```bash
test -s crates/input/tests/log_events.rs && test -s crates/input/src/log.rs && grep -q 'take_log_events' crates/input/src/lib.rs && ! grep -q 'sekkai-log' crates/input/Cargo.toml && test -z "$(git status --porcelain -- crates/rule crates/engine crates/zenz)" && CARGO_NET_OFFLINE=true nix develop -c bash -euo pipefail -c 'cargo test --locked --release -p sekkai-input && cargo test --locked --release -p sekkai-input --test log_events && CHECK_PRIVACY_SCOPE=generated bash scripts/check-privacy.sh'
```

Heavy: no

## Log

- 2026-11-30 — created by planner
- 2026-11-30 — build_T002: added `crates/input/src/log.rs` (`LogEvent`, `FlushPiece`, `FlushTrigger`, `BoundaryCause`, re-exported at the crate root) and `InputMachine::take_log_events`. In `lib.rs`, every flush now builds its text as units (`text_units`, which replaces `text_of`/`prefix_text`; the joined text is unchanged). The units are grouped into pieces at judged-segment ends and English-word edges that have a clean keystroke cut (`key_marks`/`key_at`). The last piece ends at the cut that `drop_reading_prefix` uses, now shared through `drop_cut`/`drop_ke`. Triggers are passed down from the callers. `commit_all` is split into `commit_with` plus a boundary, so a moving key (and Left past the start in edit mode) emits only `Boundary(Move)`. Added the EditEnter/EditEnd/EditCancel/PassBackspace/Reselect events. `InputConfig`, `JudgeTicket`, `Cargo.toml` and the existing tests are unchanged. One choice the contract leaves open: a both-ways word flushed as its spelling has the U+3000 keystroke after it in its `keys`; the space appears in its surface as U+0020.
- 2026-11-30 — Verify (task command, run in the sidecar): exit 0. All 24 `sekkai-input` test binaries pass, including `log_events` (17 tests), and `check-privacy: すべて ok`. `crates/rule`, `crates/engine` and `crates/zenz` have no diff.
- 2026-11-30 — orchestrator Verify (isolate gsd-path-task/tacitype-T002): pass, exit 0; output tail:
  ```
   --> crates/engine/src/special.rs:5:15
    |
  5 | pub(crate) fn bracket_candidate(reading: &str) -> Option<&'static str> {
    |               ^^^^^^^^^^^^^^^^^
  
  warning: `sweet-engine` (lib) generated 11 warnings
      Finished `release` profile [optimized + debuginfo] target(s) in 0.01s
       Running tests/log_events.rs (target/release/deps/log_events-099014396d2bb5d2)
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
