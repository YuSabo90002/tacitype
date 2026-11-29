---
id: T001
title: sekkai の状態機械に候補表示中を足し、Ctrl+J・Ctrl+K・移動キー・Esc と強制確定の場面、確定ログの無効化、選び直しを表どおりに固定する
wave: 1
deps: []
status: done
agent: build_T001
base: ea593d14c7e1c9c4a8b590a558a50dc28d8e64c6
member_base: 5abb6b6583708e200ab174809c82f4cdd9839094
worktree: null
task_branch: null
repo: sekkai
files:
  - crates/input/src/lib.rs
  - crates/input/tests/support/mod.rs
  - crates/input/tests/candidate.rs
  - crates/input/tests/forced.rs
  - crates/input/tests/reselected.rs
---

# T001 — sekkai の状態機械に候補表示中を足し、Ctrl+J・Ctrl+K・移動キー・Esc と強制確定の場面、確定ログの無効化、選び直しを表どおりに固定する

## Context

INTENT SC1: 状態機械の単体テストが、設計メモ「操作体系」の普段の入力中・候補表示中・編集モード中の表と強制確定の場面の表を一行ずつ固定して通る。このタスクは候補表示中の表（BackSpace を除く）、普段の入力中の Ctrl+J（変換）・Ctrl+K・矢印・Home・End・Tab・Esc、強制確定の場面（Enter・Ctrl+K・移動キー・フォーカス移動・クリック）、確定ログの無効化（SC8・E12）、選び直し（E7）を受け持つ。今の `sekkai_input::Key` は `Char`・`Space`・`Enter`・`Backspace` だけで、候補表示中の状態はない（evidence-codebase「The input machine knows only four keys」、`crates/input/src/lib.rs:72-79`）。エンジンは各文節に `SegmentView.candidates`（n-best の全候補から、その文節に重なる (start,end,surface) を重複なく集めたもの。同じ範囲の別表記と区切りの違う候補を含む、`crates/rule/src/logic.rs` の `overlapping`）を返し、`Request.fixed: &[FixedSpan]` で境界と表記を固定した再判定ができるが、`InputMachine` は捨てている（`Seg` に候補がない、`JudgeTicket::request` は常に `fixed: &[]`）。SYNTHESIS「表示」: 状態は preedit の文字列で表し、全区間に下線、候補表示中の対象（常に先頭の文節）だけを一つの連続した強調の区間にし、カーソルをその先頭に置く。範囲と候補は fcitx5 の候補窓に出す（T002 が C ABI と C++ を受け持つ）。

## Approach

- 置き場は `crates/input/src/lib.rs`（モジュールに分けてもよいが、`crates/input` の外は変えない）。`crates/rule`・`crates/engine`・`crates/zenz`・`crates/fcitx5` は変えない（sweet-fcitx5 は Interface contract の名前で T002 が合わせる。このタスクの変更で sweet-fcitx5 のコンパイルとテストが壊れないこと）。
- 状態は `Mode::Normal`・`Mode::Candidate`・`Mode::Edit` の 3 つ。`Mode::Edit` に入る行（BackSpace）は T003 が足す。このタスクでは `Mode::Edit` に入らない。
- 候補の列（Interface contract の並び）は、反映された判定の先頭の文節の `SegmentView.candidates` のうち `start == 0` のものから作る。`Seg` に候補を持たせ、流しで座標をずらす。左右の伸縮（E3）は新しい範囲の終わりで `FixedSpan { end, surface: None }` を固定した判定を依頼し、戻った判定の先頭の文節の、その範囲とちょうど同じ候補で列を作り直して、選択を最初の候補に戻す。戻るまでは範囲のひらがなだけの列にする。区切りの違う候補を選ぶと、対象の範囲（強調の区間と `range`）がその候補の範囲になり、その後ろの読みはひらがな（保留中）で出る。
- 承認したが流していない文節（文字・Space による承認）は、以後の判定の依頼で `FixedSpan { end, surface: Some(表記) }` として固定し、その文節は決定済みとして表示する。
- 候補表示中に反映された判定は、何も流さない（対象が動かない）。判定の流し・句点の扱い・句読点の付け方（M004・M005）は普段の入力中だけで今までどおりに働く。
- 確定ログ（左の文脈、`log`）を無効にするのは、移動キー（`Key::Left`・`Right`・`Up`・`Down`・`Move`、普段の入力中の `Escape`）・`commit_all`（フォーカス移動・IME のオフ）・`reset`（クリック）だけ（E12）。移動キーは preedit が空でもアプリに渡したうえで無効にする（PLAN「計画上の解釈」）。Enter・句点の流し・Ctrl+K の流し・判定による流しでは無効にしない。
- 選び直し（E7）: 判定の 1 番目と違う候補を選んで承認した文節が preedit に残っている間、その読みの集合を `hold_reasons(&judged, &cfg.rule, &reselected, &none)` の 3 番目の引数に渡す（`Conditions.reselected = false` なら `hold_reasons` 自身が使わない）。その文節が流れたら集合から除き、`commit_all`・`reset` で空にする。ファイル・ログ・stderr に書かず、次の入力に持ち越さない（憲章の拒否「履歴の学習」、N2）。
- `crates/input/tests/support/mod.rs`: `Mock` が `req.fixed` を受け付けて従う（固定した終わりで必ず区切り、`surface: Some` ならその表記）ように直し、先頭から始まる別表記・区切りの違う候補を `SegmentView.candidates` に入れられるようにする。`assert_well_formed` は、`SpanKind::Selected` がなければカーソルが末尾、あれば `Selected` がちょうど 1 区間でカーソルがその先頭、と確かめるように広げる。既存のテストの意味は変えない。
- N5（judgment）: 状態の切り替え（候補表示中・Esc・強制確定）で打鍵や表記を黙って失わない。どの遷移でも、遷移の前の preedit の読みが、遷移の後の preedit か流した文字列のどちらかに残っているかを見る（Must not: 状態の切り替えで打鍵や表記を黙って失う）。Esc は Ctrl+J の直前の preedit・区切り・カーソルに正確に戻る。
- N7: M004・M005 の動作（暗黙確定、句点、句読点の attach、`set_config`、区切りの安定 K）を壊さない。既存の `crates/input/tests/*.rs` は support の広げた helper のほかは変えずに通す。
- 固定しない行: 普段の入力中で末尾が決定済みのときの BackSpace と、候補表示中の BackSpace は T003 の行。このタスクのテストはこの 2 つの振る舞いを固定しない（打鍵を失わない限り、どう動いてもよい）。

## Interface contract

- 【sekkai-input の M006 の口（T001 が定義し、T002・T003・T004 が使う）】
- `pub enum Key`（`#[derive(Clone, Copy, Debug, PartialEq, Eq)]`）に足す値: `Convert`（Ctrl+J と変換キー）、`Approve`（Ctrl+K）、`Left`・`Right`・`Up`・`Down`（矢印）、`Escape`、`Move`（Home・End・Tab・Delete・Page Up・Page Down）。既存の `Char(char)`・`Space`・`Enter`・`Backspace` はそのまま
- `pub fn handle(&mut self, key: Key) -> bool`: true = sekkai がキーを食べる、false = アプリがキーを受け取る。どちらの場合も、流れた文字列は `take_commit` で取る（呼び出し側は false のときも先に確定文字列を送ってからキーをアプリに渡す）
- `pub enum Mode { Normal, Candidate, Edit }`（`#[derive(Clone, Copy, Debug, PartialEq, Eq)]`）と `pub fn mode(&self) -> Mode`。`Mode::Edit` に入る行は T003 が足す
- `pub enum SpanKind` に `Selected` を足す: 候補表示中の対象（先頭の文節、選んでいる候補の範囲）。表示は選んでいる候補の表記。fcitx5 では下線と強調で描く。ほかの区間は `Decided`・`Pending`・`Romaji` のまま下線だけ
- `Preedit.caret`（バイト位置）: `Mode::Normal` では `text.len()`、`Mode::Candidate` では `Selected` の区間の先頭（常に 0）、`Mode::Edit` では編集中の文節の中のカーソル（T003）
- `pub struct Candidates { pub items: Vec<String>, pub cursor: usize, pub range: String }`（`#[derive(Clone, Debug, PartialEq, Eq)]`）と `pub fn candidates(&self) -> Option<Candidates>`: `Mode::Candidate` のときだけ `Some`。`items` は 1 つ以上の表記で、並びは (1) 先頭の文節の判定の表記、(2) 同じ範囲の別表記、(3) 先頭から始まり終わりが違う候補（n-best の順）、(4) 範囲のひらがな（まだなければ）。表記と範囲の両方が同じものは 1 つ。`cursor < items.len()` は選んでいる候補。`range` は選んでいる候補の範囲の読み（ひらがな、印なし）で、fcitx5 の `setAuxDown` にそのまま出す
- `pub fn select_candidate(&mut self, index: usize) -> bool`: `Mode::Candidate` で `index < items.len()` なら、その候補を選んでいる候補にして（巡回と同じ。流さない）true。ほかは何もせず false
- `pub struct JudgeTicket` に `pub fixed: Vec<sekkai_rule::FixedSpan>` を足し、`request()` は `fixed: &self.fixed` を渡す。普段の入力中で固定がなければ空
- `commit_all`・`reset` はどの状態でも、preedit に見えているもの（候補表示中は選んでいる候補）を流して `Mode::Normal` に戻り、確定ログを空にする。候補表示中・編集モード中に反映された判定は何も流さない
- 既存の `InputConfig`・`new`・`with_config`・`config`・`set_config`・`judge_ticket`・`apply_judgment`・`preedit`・`take_commit`・`is_active` のシグネチャは変えない

## Intent coverage

- SC1
- SC8

## Acceptance criteria

1. SC1・E1（criterion SC1）: preedit が空のとき、`Key::Convert`・`Approve`・`Left`・`Right`・`Up`・`Down`・`Escape`・`Move`・`Backspace`・`Enter`・`Space` はどれも `handle` が false を返し、確定文字列も preedit も変わらず `Mode::Normal` のままであることを `crates/input/tests/forced.rs` が固定する。
2. SC1（普段の入力中）: `Key::Convert` で `Mode::Candidate` になり、先頭の文節が `SpanKind::Selected` の 1 区間で、カーソルがその先頭、ほかの区間は今までの種類のままであること。`Left`・`Right`・`Up`・`Down`・`Move`・`Escape` が全部を流して false を返すこと。E9: `Approve` が先頭の文節の判定の表記をその場で流し、残りは普段の入力のままであること（判定が戻っていなければ食べて何も流さない）。既存の文字・Space（U+3000）・Enter・読みの BackSpace の行は今までどおり。`crates/input/tests/forced.rs` と `crates/input/tests/candidate.rs` が固定する。
3. SC1・E2（held-out）: `crates/input/tests/candidate.rs` が、裁定（INTENT E2）「候補の巡回は両端で折り返す。最後の候補で Ctrl+J（変換）を押すと最初の候補に、最初の候補で上矢印を押すと最後の候補に戻る。候補が 1 つだけのときは、どちらも変わらない」を固定する。`Key::Convert` で次の候補、`Key::Up` で前の候補。
4. SC1・E3（held-out）: `crates/input/tests/candidate.rs` が、裁定（INTENT E3）「左右の伸縮の端。先頭の文節が読み 1 文字のときの左（縮める）と、先頭の文節が preedit の残り全部のときの右（伸ばす）は、何も変えず候補窓もそのまま。伸縮したら、新しい範囲で候補を作り直し、選択は最初の候補に戻す」を固定する。伸縮の後の判定の依頼の `JudgeTicket.fixed` が新しい範囲の終わりを固定していることも見る。
5. SC1・E6（held-out）: `crates/input/tests/candidate.rs` が、裁定（INTENT E6）「候補表示中の数字キーは、文字として扱う（候補の番号選びには使わない）。選んだ候補を承認して、その数字を末尾に入れる」を固定する。数字以外の文字と Space も同じ（承認して末尾に入り、`Mode::Normal` に戻る）。
6. SC1・E7（held-out）: `crates/input/tests/reselected.rs` が、裁定（INTENT E7）「選び直しは、その入力中だけ使う。候補表示中に別の候補を選んで承認した文節は、`reselected` の保留理由として今の preedit の中でだけ使う。流した時点で忘れ、ファイルにもログにも残さない。`reselected = false` のときは使わない」を固定する: 判定の 1 番目と違う候補を承認した文節と同じ読みの文節が、`reselected = true` では保留（流れない）、`reselected = false` では保留されない。承認した文節が流れた後と `commit_all` の後は保留されない。
7. SC1（候補表示中、BackSpace を除く）: `crates/input/tests/candidate.rs` が次を固定する。候補の列が Interface contract の並びで、`SegmentView.candidates` の先頭から始まる区切りの違う候補を含み、それを選ぶと `Selected` の区間と `range` がその範囲になる。`Approve` と `Down` は選んだ候補を流し、残りがあれば次の文節を対象に `Mode::Candidate` のまま、なければ `Mode::Normal`。`Enter` は選んだ候補を採用して全部を流し false を返す。`Escape` は Ctrl+J の直前の preedit（文字列・区間・カーソル）に戻して `Mode::Normal`。`select_candidate` は選ぶだけで流さない。候補表示中に反映された判定は何も流さない。どの遷移でも打った読みが失われない（N5）。
8. SC8・E12（criterion SC8）: `crates/input/tests/forced.rs` が、確定ログ（`judge_ticket().left_context`）が `Left`・`Right`・`Up`・`Down`・`Move`・普段の入力中の `Escape`（preedit が空のときも）・`commit_all`・`reset` の後に空になり、`Enter`・句点の後の流し・`Approve` の流し・判定による流しの後には残ることを固定する。
9. 既存の `crates/input/tests/*.rs`（M004・M005）が、support の helper の変更のほかは変えずに通る（N7）。差分は `crates/input` の中だけで、ワークスペースの `sweet-fcitx5` もコンパイルしてテストが通る。

## Verify

```bash
test -z "$(git status --porcelain -- crates/rule crates/engine crates/zenz crates/fcitx5)" && test -s crates/input/tests/candidate.rs && test -s crates/input/tests/forced.rs && test -s crates/input/tests/reselected.rs && CARGO_NET_OFFLINE=true nix develop -c cargo test --locked --release -p sekkai-input -p sweet-fcitx5
```

Heavy: no

## Log

- 2026-11-29 — created by planner
- 2026-11-29 — build_T001 (coder): implemented in crates/input/src/lib.rs — Key gains Convert/Approve/Left/Right/Up/Down/Escape/Move; Mode {Normal, Candidate, Edit} + mode(); SpanKind::Selected; Candidates + candidates()/select_candidate(); JudgeTicket.fixed (approved chain as FixedSpan{end, Some(surface)}, after a resize FixedSpan{new_end, None} first). Candidate mode: list built from the first segment's SegmentView.candidates with start == 0 (judged, same range, other ends, hiragana; deduped by range+surface); Convert/Up cycle with wrap; Approve/Down flush selection and open the next segment; Left/Right resize by one char, no-op at the E3 ends, rebuild from the fixed-end judgment with exact-range candidates; Char/Space approve in place (fixed, shown Decided) then type; Enter flushes all with the selection; Escape restores segs/approved/judged saved at Convert (after Approve/Down, saved at the post-flush state); judgments in candidate mode flush nothing and do not update survival counts. Normal: Approve flushes the first judged segment (nothing if none); moving keys and Escape call commit_all (flush + log clear, also on empty preedit) and return false. E7: readings of segments approved with cursor != 0 go to hold_reasons' reselected set while still in the preedit; approved segments themselves count as met. Interim (T003 owns it): Backspace in candidate mode behaves like Escape (restores, deletes nothing); Move in candidate mode = commit_all + false; Convert with only romaji (empty reading) is eaten and does nothing; Convert before any judgment opens a provisional hiragana target over the unjudged reading, rebuilt from the next reflected judgment. support/mod.rs: Mock honours req.fixed (records it in Mock.fixed), with_alts() adds SegmentView.candidates (top first, then alts by position, exact-range only for fixed segments); assert_well_formed checks the Selected/caret rule. Existing tests unchanged.
- 2026-11-29 — build_T001 Verify: pass (exit 0) — sekkai-input all test files ok (candidate 14, forced 6, reselected 5, M004/M005 files unchanged and passing), sweet-fcitx5 lib 1 + config_txt 11 + worker 9 ok; git status clean for crates/rule, crates/engine, crates/zenz, crates/fcitx5.
- 2026-11-29 — orchestrator Verify (isolate gsd-path-task/tacitype-T001): pass, exit 0; output tail:
  ```
      Finished `release` profile [optimized + debuginfo] target(s) in 0.01s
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
       Running tests/worker.rs (target/release/deps/worker-a678c491f564f602)
     Doc-tests sekkai_input
     Doc-tests sweet_fcitx5
  ```
