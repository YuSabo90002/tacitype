---
id: T003
title: 暗黙確定の最小の状態機械 sekkai-input を作り、M001 のキー動作と端の裁定を模擬の判定器で固定する
wave: 1
deps: [T002]
status: done
agent: build_T003
base: d4148c7f8cca7d25e51bca9545f2f55be0237825
member_base: 8238d94edc7087814d7f8b775b0efd3d22d9da85
worktree: null
task_branch: null
repo: sekkai
files:
  - Cargo.toml
  - Cargo.lock
  - crates/input/Cargo.toml
  - crates/input/src
  - crates/input/tests/support/mod.rs
  - crates/input/tests/keys.rs
  - crates/input/tests/counting.rs
  - crates/input/tests/pending_romaji.rs
  - crates/input/tests/short_sentence.rs
  - crates/input/tests/period.rs
  - crates/input/tests/flush_rule.rs
  - crates/input/tests/stale.rs
---

# T003 — 暗黙確定の最小の状態機械 sekkai-input を作り、M001 のキー動作と端の裁定を模擬の判定器で固定する

## Context

SYNTHESIS「入力セッション」: 旧 `sweet_engine::Session`（Space で変換・Enter で確定の従来型）は改造せず、新しい暗黙確定の状態機械を書き起こして `SweetContext.session` に差し込む（差し込みは T004）。このタスクはその状態機械を fcitx5 から独立したクレート `crates/input`（`sekkai-input`）として作る。IME が正として持つのは打鍵（ローマ字）の列で、読みと表示はそこから計算する（設計メモ「操作体系」）。判定は T002 の `sekkai_rule::Judge` に頼むが、状態機械は判定器を直接呼ばず、判定の依頼（`JudgeTicket`）を出して、戻った結果（`Response`）を当てる。こうすると T004 は判定を作業スレッドで回せ、テストは模擬の判定器で判定の完了を待ってから状態を確かめられる（SYNTHESIS「判定は非同期なので、テストは判定の完了を待ってから状態を確かめる」）。規則は M003 の新規則（数え方 `eng`、既定は閾値 3.0・hold 3）。M001 のキーは、文字・Space・Enter・BackSpace と、フォーカス移動（`commit_all`）だけ（候補表示中・編集モード・Ctrl+J・Ctrl+K・移動キーは M003）。旧 `Session` のテスト（1,914 行）は引き継げないので、M001 の範囲のキー動作を 1 つずつテストにする（SYNTHESIS「Pitfalls → tasks」）。

## Approach

- 打鍵の列と読み: 打鍵（ASCII の文字・空白）を正として持ち、読みは `sweet_engine::romaji`（`Composer`・`to_hiragana`。既定のローマ字表）で計算する。句読点は既定の表のとおりかなの句読点（`.` → 「。」、`,` → 「、」など）になる。打ちかけのローマ字（`Composer::pending` に残る `k`・`ky`・末尾の `n` など）は読みに入れず、判定に渡さない（E6）。`n` は次の打鍵で「ん」か「な」行かが決まるまで未変換のまま。
- 流したときに打鍵の列から流した分を取り除く対応（かなのバイト位置 ↔ 打鍵の位置）を持つ。促音（`tt` の前の `t` が「っ」になる）など、1 つのかなが次の文節の打鍵とまたがる場合の扱いは実装が決めてよいが、どの場合も「流した読み＋残りの読み＝打った読み」が成り立ち、打った文字を失わず二重にも流さない（N8）。
- 判定の依頼: 読み（打ちかけを除く）が空でなく、その読みに当たった判定がないとき `judge_ticket()` が `Some` を返す。読みが変わるたびに `generation` を増やす（打ちかけのローマ字が増えるだけで読みが変わらない打鍵では増やさない）。`left_context` は自分が流した文字列（確定ログ）の末尾（sweet-zenz が 40 文字に切るので、それ以上を持ってもよい）。surrounding text は使わない。判定の要求は `Request { left_context, reading, fixed: &[], right_context: RuleConfig.right_context, detect: false, cut: Some(reading.len()) }`（tacitype M003 の `right_reading = "preedit"` と同じ、切り詰めない preedit 全体）。
- 判定の適用（M003 の新規則、tacitype `judge_and_flush` と同じ考え方）: `ticket.generation` が現在と違えば何もせず `false`（読みが変わっていれば結果を捨てる、SYNTHESIS「入力セッション」）。同じなら、各文節の表記をこの判定の表記に置き換え（流すまで表記も区切りも変わってよい）、`sekkai_rule::hold_reasons`（`reselected`・`instant` は M001 では空の集合）で決定の条件を満たした文節を「決定済み」、満たさない文節を「保留中」とし、`sekkai_rule::right_counts(n, Counting::Eng)` を `right_done` として `sekkai_rule::flush_count` で先頭から流す数を決め、その文節を流す（`take_commit` に積み、確定ログに足す）。数え方は `eng` だけを使い、`engall` を使わない（SYNTHESIS「数え方」）。
- 表示（SYNTHESIS「表示」、SC4）: `preedit()` は、判定が当たっている文節のうち決定済みはその表記（漢字かな交じり）、保留中はその読み（ひらがな）、判定がまだ当たっていない読みの残りはひらがな、末尾に打ちかけのローマ字を英字のまま並べる。印の文字（▽・▼・`[`・`]`・`|` など、打っていない文字）を入れない。`spans` は各部分を `SpanKind::Decided`・`Pending`・`Romaji` で左から隙間なく覆い、`caret` は末尾。下線はすべての区間に C++ 側が付ける（T004）。
- 句点類（設計メモ「強制的に決定・切り離す場面」、SC6）: 読みの中に `sekkai_rule::is_period` の文字が入ったら、その句点までの文節は判定の結果にかかわらずすべて決定し、流すのは次の打鍵（Char か Space）。その打鍵の文字は流したものの後ろの新しい preedit に入る。句点より後ろに打った文字は句点の強制の対象にしない。句点の直後の BackSpace は句点を消して強制の決定を取り消す（読みが変わるので判定し直す）。読点は特別扱いしない（設定は M002）。
- Enter（SC6・E7・E8）: preedit が空でなければ、打ちかけのローマ字をローマ字表の最後の規則でかなにし（`Composer::flush`、末尾の `n` は「ん」）、残った英字はそのまま、全部をその時点の表記（判定が当たっている文節は判定の表記、当たっていない読みはひらがな）で流し、`handle` は `false` を返す（Return はアプリに渡り、アプリが改行を入れる）。preedit が空なら何も流さず `false`。
- Space（SC6・E7）: preedit が空なら `false`（アプリが空白を入れる）。空でなければ preedit の末尾に空白 1 字を入れて `true`。Space だけを理由に流さない（N3）。空白の幅（半角か全角か）と、空白が読みに入るかどうかは実装が決め、Log に書く（sweet-zenz の `Zenz::prompt` は空白を全角にする）。
- BackSpace（SC6・E7）: preedit が空なら `false`（アプリが 1 字消す）。空でなければ末尾の一打鍵（いちばん後ろに打ったローマ字の 1 文字）を消して `true`。流した文字には触れない（流れた文節の呼び戻しは憲章の拒否）。表記（決定済み）の文節を読みに戻す・編集モードは M003。
- フォーカス移動（SC5・SC6・E8）: `commit_all()` は Enter と同じく全部（打ちかけのローマ字は最後の規則でかなにし、残った英字はそのまま）を流し、確定ログ（左の文脈）を空にする（設計メモ「フォーカス移動 … 確定ログは無効にする」）。`reset()` は preedit も確定ログも捨てずに `commit_all()` と同じでよい（fcitx5 の `reset` は T004 が `sweet_commit_all` に当てる）か、その違いを Log に書く。
- judgment の禁止 N3（INTENT Prohibitions、judgment）: Must not「閾値に届かない文節を、preedit の長さや文節数を理由に強制でなく流す」。Detail「強制の流しは句点類・Enter・フォーカス移動だけで、それ以外の流しは閾値・一致・保留条件を満たした判定でだけ起きるかを、状態機械のコードと単体テストで見る」。preedit の長さ・文字数・文節数・時間・打鍵数を理由にした流しを作らない。強制の流しのきっかけは句点類・Enter・`commit_all` の 3 つだけにし、`crates/input/tests/flush_rule.rs` で、決定の条件を満たさない先頭の文節は右に何文節あっても流れないことを固定する。
- judgment の禁止 N4（INTENT Prohibitions、judgment）: Must not「打った内容を、学習の記録などとしてディスクに書く」。Detail「M001 の sekkai が入力の内容をファイルに書かないこと（学習・利用者辞書・報告の書き込みに呼び出し元がない）を見る」。このクレートはファイル・ネットワーク・プロセスの入出力を持たない（`std::fs`・`std::net`・`std::process` を使わない）。
- テスト（`crates/input/tests/support/mod.rs` に模擬の判定器）: 読みを決まった区切りで切り、文節ごとに表記と margin・agree などを返す `sekkai_rule::Judge` の模擬を作る。テストは打鍵を入れるたびに `judge_ticket()` を取り、模擬で判定して `apply_judgment` で当て（判定の完了を待ってから状態を見る）、`take_commit()` と `preedit()` を確かめる。古い判定を捨てることは、依頼を出した後に打鍵して読みを変えてから古い結果を当てる手順で確かめる（`crates/input/tests/stale.rs`）。資産（辞書・モデル）は使わない。
- 仕様参照は `sekkai M001 SC6`・`sekkai M001 E5` などの接頭辞で書く。依存は `sekkai-rule`・`sweet-engine`（path）だけ。workspace の `members` に `crates/input` を足す。

## Interface contract

- 【判定の型（sekkai-rule、T002 が定義、T003・T004 が使う）】
- クレート `crates/rule`（package `sekkai-rule`、lib `sekkai_rule`、`version`・`edition`・`license` は workspace から）。依存は `sweet-engine`（path `../engine`）・`sweet-zenz`（path `../zenz`）・`anyhow`・`serde`（derive）
- crate root から公開する型（tacitype `/home/yuta/Documents/tacitype/tacitype-gsd-path/src/engine/mod.rs` と同じフィールド・同じ derive）: `SpanCandidate { pub start: usize, pub end: usize, pub surface: String }`、`FixedSpan { pub end: usize, pub surface: Option<String> }`、`Request<'a> { pub left_context: &'a str, pub reading: &'a str, pub fixed: &'a [FixedSpan], pub right_context: usize, pub detect: bool, pub cut: Option<usize> }`、`SegmentView { pub start: usize, pub end: usize, pub reading: String, pub surface: String, pub margin: f64, pub agree: bool, pub homophone_gap: f64, pub unknown: bool, pub candidates: Vec<SpanCandidate>, pub unconstrained_differs: Option<bool> }`、`Response { pub segments: Vec<SegmentView>, pub draft: Vec<SpanCandidate>, pub fallback_used: bool, pub surviving_candidates: usize, pub memo: bool, pub elapsed: std::time::Duration }`
- `pub trait Judge { fn judge(&mut self, req: &Request<'_>) -> anyhow::Result<Response>; fn draft(&mut self, reading: &str) -> anyhow::Result<Vec<SpanCandidate>>; }`。`Response.segments` は `req.reading` を左から隙間なく覆い、`start`・`end` は `req.reading` のバイト位置
- `pub struct EngineOptions { pub nbest: usize, pub segment_k: usize }`（`Default` は 10・5）、`pub struct EngineStats`（tacitype と同じフィールド）、`pub struct Engine`、`impl Judge for Engine`、`Engine: Send`
- `Engine::load(dict: &std::path::Path, model: &std::path::Path, opts: EngineOptions) -> anyhow::Result<Engine>`: `Dictionary::open(dict)`・`Converter::new`・`configure(false, false)`・`set_english_words(false, false)`・`Zenz::load(model)`（`model` は Hugging Face 形式のディレクトリか `.swz`）
- `sekkai_rule::logic`: tacitype `/home/yuta/Documents/tacitype/tacitype-gsd-path/src/engine/logic.rs` の公開関数と `Cand` を同じ名前・同じシグネチャで置く
- 【規則の中心（sekkai-rule、T002 が定義、T003 が使う）】
- `pub struct Conditions { pub homophones: bool, pub reselected: bool, pub disagreement: bool, pub unknown_word: bool }`（`#[derive(Clone, Copy, Debug, PartialEq, Eq)]`、`Default` はすべて `true`）
- `pub struct RuleConfig { pub threshold_nats: f64, pub strong_nats: f64, pub hold: usize, pub right_context: usize, pub conditions: Conditions }`（`#[derive(Clone, Copy, Debug, PartialEq)]`、`Default` は `3.0`・`1.39`・`3`・`3`・`Conditions::default()`）
- `pub enum HoldReason { Threshold, Homophones, Reselected, Disagreement, UnknownWord }`（`#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]`）
- `pub fn hold_reasons(resp: &Response, cfg: &RuleConfig, reselected: &std::collections::BTreeSet<String>, instant: &std::collections::BTreeSet<String>) -> Vec<Vec<HoldReason>>`: `resp.segments` と同じ数・同じ順。空の Vec はその判定で決定の条件を満たした文節。`reselected`・`instant` は文節の読みで引く。式は tacitype `judge_and_flush` の判定条件の節と同じ
- `pub enum Counting { Eng, EngAll }`（`#[derive(Clone, Copy, Debug, PartialEq, Eq)]`）と `pub fn right_counts(n_segments: usize, counting: Counting) -> Vec<usize>`: 長さ `n_segments`。`Eng` の i 番目は `n_segments.saturating_sub(i + 2)`（i より右のエンジン文節のうち、いちばん右（入力中）を除いた数）、`EngAll` の i 番目は `n_segments - 1 - i`
- `pub fn flush_count(ready: &[bool], right_done: &[usize], hold: usize) -> usize`: 先頭から `ready[i] && right_done[i] >= hold` が続く文節の数（最初に満たさない i で止まり、それより右は流さない。長さが違えば短い方まで）。`right_done` は呼び出し側が数えて渡す「右の入力済み文節の数」
- `pub const PERIODS: &[char] = &['。', '．', '？', '！', '?', '!'];`、`pub const COMMAS: &[char] = &['、', '，', ','];`、`pub fn is_period(c: char) -> bool`（`PERIODS` に含まれるか）
- 【状態機械 sekkai-input の口（T003 が定義、T004 が使う）】
- クレート `crates/input`（package `sekkai-input`、lib `sekkai_input`、`version`・`edition`・`license` は workspace から）。依存は `sekkai-rule`（path `../rule`）と `sweet-engine`（path `../engine`、`romaji` だけを使う）
- `#[derive(Clone, Copy, Debug, PartialEq, Eq)] pub enum Key { Char(char), Space, Enter, Backspace }`。`Char` は空白を除く ASCII の印字可能文字（英字・数字・記号）
- `#[derive(Clone, Copy, Debug, PartialEq, Eq)] pub enum SpanKind { Decided, Pending, Romaji }`（決定済みの表記・保留中のひらがな・未変換のローマ字。空白は直前の区間か `Pending` に含める）
- `#[derive(Clone, Debug, Default, PartialEq, Eq)] pub struct Preedit { pub text: String, pub caret: usize, pub spans: Vec<(usize, usize, SpanKind)> }`: `text` に印の文字を入れない。`spans` は `text` のバイト位置 `(start, end, kind)` で左から隙間なく覆う（`text` が空なら空）。`caret` は `text.len()`
- `#[derive(Clone, Debug, PartialEq, Eq)] pub struct JudgeTicket { pub generation: u64, pub reading: String, pub left_context: String, pub right_context: usize }` と `impl JudgeTicket { pub fn request(&self) -> sekkai_rule::Request<'_> }`（`Request { left_context: &self.left_context, reading: &self.reading, fixed: &[], right_context: self.right_context, detect: false, cut: Some(self.reading.len()) }`）。`reading` は空でない（打ちかけのローマ字を含まない）
- `pub struct InputMachine`（`Send`）と `impl InputMachine`:
- `pub fn new(cfg: sekkai_rule::RuleConfig) -> InputMachine`
- `pub fn handle(&mut self, key: Key) -> bool`: `true` は IME が受け取った、`false` はキーをアプリに渡す。preedit が空のときの `Space`・`Enter`・`Backspace` は何もせず `false`。preedit が空でないときの `Enter` は全部を流したうえで `false`（改行はアプリが受け取った Return で入る）。それ以外は `true`
- `pub fn take_commit(&mut self) -> String`: 前回の呼び出しから流した文字列を、流した順につないで返し、空にする
- `pub fn preedit(&self) -> Preedit`
- `pub fn commit_all(&mut self)`: フォーカス移動のとき。未変換のローマ字は最後の規則でかなにし（末尾の `n` は「ん」）、残った英字はそのまま、全部を流す（`take_commit` に積む）。確定ログ（左の文脈）を空にする
- `pub fn reset(&mut self)`
- `pub fn is_active(&self) -> bool`: preedit が空でない
- `pub fn judge_ticket(&self) -> Option<JudgeTicket>`: 読みが空でなく、いまの読みに当たった判定がないとき `Some`。`generation` は読みが変わるたびに増える
- `pub fn apply_judgment(&mut self, ticket: &JudgeTicket, resp: &sekkai_rule::Response) -> bool`: `ticket.generation` がいまの値と違えば何もせず `false`（古い結果を捨てる）。同じなら判定を当て、規則（数え方 `eng`、`flush_count`）で先頭から流し、`true`。流した文字列は `take_commit` で取り出す

## Intent coverage

- SC4
- SC5
- SC6

## Acceptance criteria

1. SC6: `crates/input/tests/keys.rs` が、文字の打鍵が preedit の末尾に入る（ローマ字はかなになり、打ちかけは末尾に英字のまま出る）ことを固定して通る
2. SC6: `crates/input/tests/keys.rs` が、preedit が空でないときの Space が preedit の末尾に空白 1 字を入れて何も流さないこと、Enter が preedit を全部流して `handle` が `false`（Return をアプリに渡す）を返し、その後の `take_commit()` が流した全部を左から順に返し preedit が空になることを固定して通る
3. SC6: `crates/input/tests/period.rs` が、句点類（「。」「？」「！」）の打鍵の後、その句点までの文節が判定の条件にかかわらずすべて決定済みの表記で preedit に出て、その時点では流れず、次の Char の打鍵で全部が流れ、その打鍵の文字は新しい preedit に入ることと、句点の直後の BackSpace が強制の決定を取り消すことを固定して通る
4. SC6: `crates/input/tests/keys.rs` が、`commit_all()`（フォーカス移動）で preedit が全部流れて確定ログが空になること、preedit が空でないときの BackSpace が末尾の一打鍵（ローマ字 1 文字）だけを消して流した文字に触れないことを固定して通る
5. SC4・E4: `crates/input/tests/flush_rule.rs` が、決定済みの文節は漢字かな交じり・保留中はひらがなで `preedit().text` に出て印の文字が入らず、`spans` が `Decided`・`Pending`・`Romaji` で隙間なく覆い、決定の条件を満たし右に入力済み（いちばん右を除く）の文節が 3 つそろった先頭の文節から左から流れ、条件を満たさない先頭の文節があればその右は流れないこと（N3）を固定して通る。`crates/input/tests/short_sentence.rs` が E4 の裁定「右に入力済みの文節が 3 つそろわない短い文は、閾値に届いても自動では流れない。M001 で流れるのは、句点で保留が決定して次の入力で流れるときと、Enter で全部流れるとき」（Ctrl+J で先頭から候補を選んで承認する経路は M003）を、全文節が閾値に届く 2〜4 文節の文で何も流れず、句点＋次の打鍵と Enter でだけ流れることで固定して通る
6. SC6・E5: `crates/input/tests/counting.rs` が E5 の裁定「数え方 `eng`: 流す候補より右のエンジン文節のうち、いちばん右（入力中）を除いた数がちょうど `hold` なら流せる、`hold - 1` なら流さない。`engall`（いちばん右も数える）とは数が 1 違う場面をテストで固定する」を、全文節が条件を満たす 4 文節の判定では先頭が流れず（`eng` は 2、`right_counts(4, Counting::EngAll)[0]` は 3 で `engall` なら流れる場面）、5 文節の判定では先頭が流れる（`eng` がちょうど 3）ことで固定して通る
7. SC6・E6・E7: `crates/input/tests/pending_romaji.rs` が E6 の裁定「打ちかけのローマ字（例 `k`、`ky`、末尾の `n`）は読みに含めず判定しない。`n` は次の打鍵で決まるまで未変換」を、`k`・`ky`・末尾の `n` だけを足した打鍵では `JudgeTicket.reading` が変わらず `generation` も増えないことで固定し、`crates/input/tests/keys.rs` が E7 の裁定「preedit が空のときの BackSpace・Enter・Space はアプリにそのまま渡す」を、空の preedit でそれぞれ `handle` が `false` を返し何も流さないことで固定して、どちらも通る
8. SC5・E8: `crates/input/tests/pending_romaji.rs` が E8 の裁定「フォーカス移動（と Enter）のとき、末尾に未変換のローマ字が残っていれば、ローマ字表の最後の規則（末尾の `n` は「ん」）でかなにしたうえで、残った英字はそのまま流す。打った文字は失わない」を、末尾が `n` のとき `commit_all()` と Enter の流しの末尾が「ん」、末尾が `k`・`ky` のとき英字のまま流れ、流した読みと残りの合計が打った読みと一致することで固定して通る
9. `crates/input/tests/stale.rs` が、判定の依頼の後に読みを変える打鍵をすると古い `JudgeTicket` での `apply_judgment` が `false` を返して表示も流しも変えないこと、同じ `generation` の結果は当たることを固定して通る
10. `crates/input/src` に `std::fs`・`std::net`・`std::process`・`ZenzReranker`・`with_reranker`・`with_history`・`with_user_dict`・`correct_with_gain`・`UndoCommit`・`Session` の参照がない（コメントを除く。N4、SC8 の検査 3 の準備）

## Verify

```bash
for t in crates/input/tests/keys.rs crates/input/tests/counting.rs crates/input/tests/pending_romaji.rs crates/input/tests/short_sentence.rs crates/input/tests/period.rs crates/input/tests/flush_rule.rs crates/input/tests/stale.rs; do test -s "$t" || { echo "missing $t" >&2; exit 1; }; done && CARGO_NET_OFFLINE=true nix develop -c cargo test --locked --release --manifest-path crates/input/Cargo.toml --lib --tests
```

Heavy: no

## Log

- 2026-11-28 — created by planner
- 2026-11-28 — build_T003: implemented `crates/input` (sekkai-input) `InputMachine` per the Interface contract; workspace `members` += `crates/input`; Cargo.lock gains only the `sekkai-input` entry. Implementation choices (Approach leaves these to the coder):
  - Space inserts full-width `　` (U+3000, the form sweet-zenz's prompt uses) as a keystroke; it is part of the reading and is judged; BackSpace removes it as one keystroke.
  - `reset()` == `commit_all()` (flush everything incl. unresolved romaji, clear the commit log); nothing typed is dropped (N8).
  - Flush cut (N8): keystrokes are cut after the shortest prefix whose kana equals the flushed reading, carrying its unresolved romaji over (`kitt|e` → きっ flushed, `te` remains); if no prefix ends there, the remaining kana is kept as literal head text. Invariant flushed + rest == typed reading is tested in `pending_romaji.rs`.
  - While a period-class char is in the reading, `apply_judgment` performs no rule flush (everything up to the period is forced-decided and flushes on the next Char/Space); this keeps E4 literal for a 4-segment sentence + period (5 engine segments).
  - After a rule flush the remaining judged segments stay on display (shifted) and the generation bumps, so `judge_ticket()` asks for a re-judgment with the new left context.
  - `apply_judgment` also returns `false` without change when the response's segments do not cover the ticket reading contiguously (malformed response), besides the stale-generation case.
  - Non-graphic `Key::Char` returns `false` and does nothing.
  - `[dev-dependencies] anyhow` (workspace, already in Cargo.lock) added only so the test mock can name `anyhow::Result` in `impl sekkai_rule::Judge`; runtime deps are exactly `sekkai-rule` and `sweet-engine`.
- 2026-11-28 — build_T003 Verify: pass (`cargo test --locked --release --manifest-path crates/input/Cargo.toml --lib --tests`: counting 2, flush_rule 3, keys 6, pending_romaji 3, period 4, short_sentence 3, stale 2; 23 passed, 0 failed). AC10 grep over `crates/input/src` for the forbidden names: 0 hits.
- 2026-11-28 — orchestrator Verify (isolate gsd-path-task/tacitype-T003): pass, exit 0; output tail:
  ```
  
  test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
  
  
  running 2 tests
  test old_result_is_dropped ... ok
  test old_result_does_not_flush ... ok
  
  test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
  
  warning: Git tree '/home/yuta/.gsd-path/projects/a08b743307a27dfd7f20d22233e2430a7a81b6e4621beb8bb1a4cbd98a4826f7/2504cf4fb31c720d4c298ed35c5be8a3cf1c9b287a8194c58b8b9035813deac4/task/tacitype-T003' is dirty
      Finished `release` profile [optimized + debuginfo] target(s) in 0.01s
       Running unittests src/lib.rs (target/release/deps/sekkai_input-cd135c0327dc56e0)
       Running tests/counting.rs (target/release/deps/counting-07a46a63f6ace9cf)
       Running tests/flush_rule.rs (target/release/deps/flush_rule-925cb86c6d24196c)
       Running tests/keys.rs (target/release/deps/keys-ffc75cb73758119b)
       Running tests/pending_romaji.rs (target/release/deps/pending_romaji-7dd44d16e86f5a51)
       Running tests/period.rs (target/release/deps/period-574ed17fcdca9339)
       Running tests/short_sentence.rs (target/release/deps/short_sentence-fb5c33e26d3db1c9)
       Running tests/stale.rs (target/release/deps/stale-588fe3a1eed03913)
  ```
