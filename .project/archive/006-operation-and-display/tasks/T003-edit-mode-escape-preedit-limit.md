---
id: T003
title: sekkai の状態機械に編集モードを足し、BackSpace でローマ字に戻す行・Esc の戻し・preedit の上限 4000 バイトを表どおりに固定する
wave: 2
deps: [T001]
status: done
agent: build_T003
base: 696ba7781fbe5558f4ee2e1712c0a4bdf10eb3b2
member_base: 6c0ff75149772e00dac2a3e41f883baed8b40871
worktree: null
task_branch: null
repo: sekkai
files:
  - crates/input/src/lib.rs
  - crates/input/tests/support/mod.rs
  - crates/input/tests/edit_mode.rs
  - crates/input/tests/escape.rs
  - crates/input/tests/preedit_limit.rs
  - crates/input/tests/period.rs
  - crates/input/tests/keys.rs
---

# T003 — sekkai の状態機械に編集モードを足し、BackSpace でローマ字に戻す行・Esc の戻し・preedit の上限 4000 バイトを表どおりに固定する

## Context

INTENT SC1 の残りの行: 普段の入力中の「BackSpace は末尾が変換結果ならローマ字に戻して編集モードへ」、候補表示中の「BackSpace でローマ字に戻して編集モードへ」、編集モード中の表の全行（ROADMAP M006 Scope: in「編集モード中」）。SC7: 編集モードではカーソルのある文節だけがローマ字で出て、preedit に印の文字も色も入らない（E14）。保留が句点まで延びる長い文でも preedit が表示される（E11: 上限 4000 バイト）。E4: Esc は入る前の状態にそのまま戻す。T001 が候補表示中・`Mode`・`SpanKind::Selected`・`Preedit.caret` の意味・`JudgeTicket.fixed` を入れている。状態機械は打鍵列（`keys`）を正とし、読みは `sweet_engine::romaji::Composer` で打鍵列から作る。文節の読みに対応する打鍵の切れ目を探す処理は `drop_reading_prefix` にある（表の 1 行が文節の境界をまたぐときは打鍵で切れないことがある）。

## Approach

- 置き場は `crates/input/src/lib.rs`（モジュールに分けてもよい）。`crates/input` の外は変えない。
- 編集モードの表示: カーソルのある文節（編集中の文節）だけをその打鍵のとおり（ローマ字）に出し、ほかの文節は今までの表示（決定済みは表記、保留中はひらがな）のまま。編集中の文節の区間は `SpanKind::Romaji`。`Preedit.caret` は編集中の文節の中の打鍵の位置。印の文字は入れない（N4）。表の 1 行が文節の境界をまたいで打鍵で切れない文節は、打鍵を失わない形で扱う（どう見せるかは coder が決め、テストで固定する）。
- 入る行: 普段の入力中で preedit の最後の区間が `SpanKind::Decided` で、後ろに打ちかけのローマ字がないときの BackSpace は、最後の文節を編集中の文節にしてカーソルをその末尾に置く（何も消さない）。それ以外の普段の入力中の BackSpace は今までどおり一打鍵を消す。候補表示中の BackSpace は、対象（選んでいる候補の範囲）を編集中の文節にしてカーソルをその末尾に置く。PLAN「計画上の解釈」: 句点の後は句点までが決定済みなので、句点の直後の BackSpace は末尾の文節を編集モードにする。`crates/input/tests/period.rs` の `backspace_after_period_undoes_the_forcing` はこの行に合わせて書き直す（INTENT Risks「表の行が優先する」）。`crates/input/tests/keys.rs` の BackSpace のテストは、末尾が読みの行として残す（変える必要がある場合だけ直す）。
- 編集モード中の行（ROADMAP M006 の表と E5）: 文字と Space（U+3000）はカーソルの位置の打鍵として入る。BackSpace はカーソルの左の一打鍵を消す（文節の先頭では前の文節の最後の打鍵、preedit の先頭では何もせず食べる）。左右は一打鍵ずつカーソルを動かし、文節の端を越えると隣の文節が編集中の文節になり、抜けた文節は変換し直す（判定を依頼し直す。境界の固定には `JudgeTicket.fixed` を使ってよい）。先頭を左に越えたら全部流して false を返し（左矢印がアプリに渡る、確定ログは無効、E12）、末尾を右に越えたら普段の入力に戻る。Enter は普段の入力に戻り何も流さず true（何も送らない）。Ctrl+J（`Key::Convert`）は編集を終えて先頭の文節の候補を出す（`Mode::Candidate`）。Esc は E4 のとおり。表にない `Key::Approve`・`Up`・`Down`・`Move` は、編集を終えてから普段の入力中と同じに扱う（`Approve` は先頭を流す、ほかは移動キーとして全部流して false）。
- 編集モード中に反映された判定は何も流さない（T001 の Interface contract）。`commit_all`・`reset` は編集中の文節を打鍵のかなとして（打ちかけのローマ字は最後の規則で、M001 E8 と同じ）流して `Mode::Normal` に戻る。
- E4: Esc の戻しは、入る直前の状態の写し（打鍵列・文節・カーソル・保留理由の集合）に戻すことで作る。候補表示中は Ctrl+J（変換）を押す直前に、編集モード中は BackSpace で入る直前に戻す。普段の入力中で preedit があるときの Esc は移動キーと同じ（T001）。
- E11: preedit の文字列が 4000 バイト（`pub const PREEDIT_MAX_BYTES: usize = 4000`）を超えるときは、左の文節から（判定の表記か、なければひらがなで）決定して流し、上限の中に収める。打鍵は失わない。上限の手前までは、句点まで保留が延びても preedit はそのまま全部出る。M001 の「preedit の長さでは流さない」（N3）はこの上限だけを例外にし、モジュールの注釈を直す。
- N5（judgment）: 状態の切り替え（編集モード・Esc・強制確定）で打鍵や表記を黙って失わない。どの遷移でも、遷移の前の preedit の読みが、遷移の後の preedit か流した文字列のどちらかに残っているかを見る（Must not: 状態の切り替えで打鍵や表記を黙って失う）。Esc は E4 の状態に正確に戻るかを見る。
- `crates/input/tests/support/mod.rs` の `assert_well_formed` を、編集モード（カーソルが編集中の文節の中、ローマ字の区間は編集中の文節と末尾の打ちかけだけ）でも使えるように広げる。E14 の単体テストの側: preedit の文字列が各区間の表記（決定済み・保留中・選んでいる候補・編集中のローマ字）をつないだものと一致し、区間の種類が `Decided`・`Pending`・`Romaji`・`Selected` だけで、印の文字がないことを、このタスクのテストの全場面で確かめる。
- N7: T001 と M004・M005 のテストを通し続ける（period.rs の 1 件は上のとおり意図して書き直す）。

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
- SC7

## Acceptance criteria

1. SC1（入る行）: `crates/input/tests/edit_mode.rs` が、普段の入力中で末尾が決定済みのときの BackSpace が最後の文節をローマ字に戻して `Mode::Edit` にし（何も消さず、カーソルは末尾）、末尾が読みや打ちかけのローマ字のときは今までどおり一打鍵を消すこと、候補表示中の BackSpace が対象をローマ字に戻して `Mode::Edit` にすることを固定する。`crates/input/tests/period.rs` の句点の直後の BackSpace のテストは、末尾の文節が編集モードになる形に書き直されて通る。
2. SC1（編集モード中、E5）: `crates/input/tests/edit_mode.rs` が、文字と Space がカーソルの位置に入る、BackSpace がカーソルの左の一打鍵を消す、左右で一打鍵ずつ動き文節の端を越えると隣の文節がローマ字になり抜けた文節の判定が依頼し直される、先頭を左に越えると全部流して false（確定ログが空になる）、末尾を右に越えると `Mode::Normal`、Enter は `Mode::Normal` に戻り何も流さず true、Ctrl+J（`Key::Convert`）は `Mode::Candidate` で先頭の候補を出す、編集モード中に反映された判定は何も流さない、を固定する。
3. SC1・E4（held-out）: `crates/input/tests/escape.rs` が、裁定（INTENT E4）「Esc は入る前の状態にそのまま戻す。候補表示中は Ctrl+J（変換）を押す直前の preedit・区切り・カーソルに、編集モード中は BackSpace で入る直前の preedit に戻し、普段の入力に戻る。普段の入力中で preedit があるときの Esc は、移動キーと同じに扱う（全部流してからアプリに渡す）」を固定する。候補を巡回・伸縮した後の Esc、編集モードで打鍵を足し消しした後の Esc を含む。
4. SC7（E14 の単体テストの側）: `crates/input/tests/edit_mode.rs` が、編集モードでは編集中の文節だけがローマ字で、ほかの文節は決定済みの表記か保留中のひらがなのまま、カーソルが編集中の文節の中にあり、preedit の文字列が区間の表記をつないだものと一致し、区間の種類が `Decided`・`Pending`・`Romaji`・`Selected` だけで印の文字がないことを固定する。
5. SC7・E11（held-out）: `crates/input/tests/preedit_limit.rs` が、裁定（INTENT E11）「preedit の上限 4000 バイト。preedit が上限を超えそうなときは、左の文節から決定して流し、上限の中に収める。打鍵は失わない。保留が句点まで延びる長い文（上限の手前まで）は、そのまま全部表示される」を固定する: 長い打鍵列のどの時点でも preedit が 4000 バイト以下、流した文字列と preedit をつなぐと打った読みが失われていない、上限の手前の長い文は何も流れずに全部 preedit に出る。
6. SC1（N5）: どの遷移（普段の入力 → 編集モード → 候補表示中 → Esc・強制確定）でも、遷移の前の読みが遷移の後の preedit か流した文字列に残ることを `crates/input/tests/edit_mode.rs` が確かめる。既存の `crates/input/tests/*.rs` と T001 のテストが通る（N7）。差分は `crates/input` の中だけで、ワークスペースの `sweet-fcitx5` もコンパイルしてテストが通る。

## Verify

```bash
test -z "$(git status --porcelain -- crates/rule crates/engine crates/zenz crates/fcitx5)" && test -s crates/input/tests/edit_mode.rs && test -s crates/input/tests/escape.rs && test -s crates/input/tests/preedit_limit.rs && CARGO_NET_OFFLINE=true nix develop -c cargo test --locked --release -p sekkai-input -p sweet-fcitx5
```

Heavy: no

## Log

- 2026-11-29 — created by planner
- 2026-11-29 — build_T003 implemented: `Mode::Edit` in crates/input/src/lib.rs (edited segment = keystroke range [ks,ke) with clean cuts; ends grow to the nearest clean cut when a table row crosses the boundary, e.g. `ki|tte` edits 「tte」 with 「き」 left as hiragana; caret = keystroke position). Entry rows: normal BackSpace with a Decided last span (no romaji after) edits the last segment/trailing decided unit; candidate BackSpace edits the selected range (replaces T001's Esc stopgap). Edit rows per E5: chars/Space insert at caret, BackSpace left keystroke (segment start: previous segment's last keystroke; preedit start: eaten no-op), Left/Right one keystroke, crossing drops the left segment's judged seg and bumps generation so it is re-judged with `edit_fixed` (other segments pinned with surfaces, edited range fixed None); Left past start = commit_all + false (log cleared); Right past end / Enter = normal, nothing flushed; Convert = end edit + candidate on first segment; Approve/Up/Down/Move = end edit then normal row. Edit-mode judgments flush nothing. commit_all flushes edited segment as kana. Esc (E4) restores snapshot (head, keys, reading, segs, approved, judged) in normal input; from candidate→edit it restores the pre-Convert state (reading chosen so E4's 「普段の入力に戻る」 holds). E11: `PREEDIT_MAX_BYTES = 4000`, `enforce_limit` after every handle/apply in Normal/Edit (edit ends first, then leftmost seg surface or hiragana flushes); module notes updated (N3 exception). No new `.unwrap()` in src. Tests: new edit_mode.rs (14), escape.rs (5), preedit_limit.rs (5); period.rs `backspace_after_period_undoes_the_forcing` rewritten as `backspace_after_period_edits_the_last_segment`; support `assert_well_formed` widened for edit caret + E14 joins/kinds, new `assert_mode_well_formed`; keys.rs unchanged (its BackSpace rows stay reading-at-end).
- 2026-11-29 — build_T003 Verify: `test -z "$(git status --porcelain -- crates/rule crates/engine crates/zenz crates/fcitx5)" && test -s … && CARGO_NET_OFFLINE=true nix develop -c cargo test --locked --release -p sekkai-input -p sweet-fcitx5` → exit 0, all test results ok (0 failed).
- 2026-11-29 — orchestrator Verify (isolate gsd-path-task/tacitype-T003): pass, exit 0; output tail:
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
- 2026-11-29 — orchestrator regression Verify of T001 (isolate gsd-path-task/tacitype-T003): pass, exit 0; output tail:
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
