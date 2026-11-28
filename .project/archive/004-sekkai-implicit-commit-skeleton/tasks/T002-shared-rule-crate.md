---
id: T002
title: 共有クレート sekkai-rule に Judge・Engine・logic と規則の中心を移し、右の入力済み文節の数を呼び出し側から受け取る
wave: 1
deps: [T001]
status: done
agent: build_T002
base: 9f092672edec42de9913efac068da18cd031ac06
member_base: 49c05d48af51b403f2b8aa7d87b595a7fa2f1782
worktree: null
task_branch: null
repo: sekkai
files:
  - Cargo.toml
  - Cargo.lock
  - crates/rule/Cargo.toml
  - crates/rule/src/lib.rs
  - crates/rule/src/engine.rs
  - crates/rule/src/logic.rs
  - crates/rule/src/rule.rs
  - crates/rule/tests/logic.rs
  - crates/rule/tests/rule_core.rs
  - crates/rule/tests/engine_model.rs
---

# T002 — 共有クレート sekkai-rule に Judge・Engine・logic と規則の中心を移し、右の入力済み文節の数を呼び出し側から受け取る

## Context

SYNTHESIS「規則の共有」: sekkai のワークスペースに共有クレート（仮名 `sekkai-rule`）を置き、tacitype `src/engine`（`Judge`・`Engine`・`logic`、約 790 行）と、tacitype `/home/yuta/Documents/tacitype/tacitype-gsd-path/src/sim/mod.rs` の `judge_and_flush` から切り出した規則の中心（判定条件の評価と左からの流し）を入れる。正解の文節境界に依存する部分（`SentenceState`・`gold_ends`・`gold_done`・`KeyFeed`・記録の `Track`）は tacitype に残し、「右の入力済み文節の数」は呼び出し側が数えて渡す。IME は数え方 `eng`（流す候補より右のエンジン文節のうち、いちばん右の入力中を除いた数）を渡す。tacitype の依存の切り替えと fixture のバイト一致の確認は M002 なので、M001 ではこのクレートの振る舞いを tacitype `src/engine` と同じに保つ（M002 で tacitype がそのまま乗り換えられるように）。tacitype のコードは変えない（読むだけ）。

## Approach

- 移す元（読むだけ）: `/home/yuta/Documents/tacitype/tacitype-gsd-path/src/engine/mod.rs`・`/home/yuta/Documents/tacitype/tacitype-gsd-path/src/engine/logic.rs`（tacitype の最後にこのディレクトリを変えたコミット `30166d1af442f9ea868471b5ca46ac7c31306e8a`、HEAD `3fa35aafc388b7c059a8f6f8bfd5f0dd73ae5d01`）、`/home/yuta/Documents/tacitype/tacitype-gsd-path/src/sim/mod.rs` の `judge_and_flush`（:570-720 付近）と `PERIODS`・`COMMAS`（:75-77）、`/home/yuta/Documents/tacitype/tacitype-gsd-path/tests/engine_logic.rs`。crate のドキュメントコメントに、移した元（tacitype、MIT、上の commit）を書く。
- 判定の層（`engine.rs`）は tacitype `/home/yuta/Documents/tacitype/tacitype-gsd-path/src/engine/mod.rs` を写し、変えるのは資産の探し方だけ: `crate::assets::{Assets, Model}` をやめ、`Engine::load` が辞書のパスとモデルのパスを受け取る（Interface contract）。`Judge::judge` の採点の順・2 回の `score` の規則（同じ prompt）・memo・統計・`Request.cut` の意味はそのまま。`ZenzReranker`・`with_reranker`・`with_history`・`with_user_dict` を参照しない（憲章の拒否、SYNTHESIS「採点」）。呼ぶのは `Dictionary::open`・`Converter::new`・`configure(false, false)`・`set_english_words(false, false)`・`convert`・`segment_candidates`・`Dictionary::lookup`・`Zenz::load`・`prompt`・`score` だけ。
- `logic.rs` は tacitype `/home/yuta/Documents/tacitype/tacitype-gsd-path/src/engine/logic.rs` を写す（関数の名前・シグネチャ・結果を変えない）。`crates/rule/tests/logic.rs` は tacitype `/home/yuta/Documents/tacitype/tacitype-gsd-path/tests/engine_logic.rs` を `sekkai_rule::logic` に向けて写し、全部通す。
- 規則の中心（`rule.rs`）: `judge_and_flush` の「The decision conditions of this judgment」の節（閾値・同音語・選び直し・食い違い・未知語、`instant` は閾値と同音語を飛ばす）を `hold_reasons` に、「the flush-time flush」の左からの流しのループを `flush_count` にする。`flush_count` は「右の入力済み文節の数」を引数 `right_done` で受け取り、自分では数えない（SC7「呼び出し側から受け取る口」）。数え方の補助として `right_counts(n, Counting::Eng | Counting::EngAll)` を置く。`Eng` がいちばん右の入力中の文節を数えないことを関数の文書に書く（evidence-pitfalls「いちばん右を入力済みに数えると、流しの 96 % が右に 3 文節そろわない」）。句点類の強制の決定・確定ログ・preedit の状態は状態機械（T003）の持ち物で、このクレートには入れない。
- `Engine: Send` をコンパイル時に確かめる（T004 が作業スレッドに `Engine` を移すため）。`Send` にならない型が入っているなら止めて NEEDS-ORCHESTRATOR で知らせる。
- 既定値は tacitype の `/home/yuta/Documents/tacitype/tacitype-gsd-path/config/default.toml` と同じ（閾値 3.0・`strong_nats` 1.39・hold 3・`right_context` 3・保留条件 4 種すべて有効）。設定ファイルからは読まない（M002）。
- `crates/rule/tests/engine_model.rs` は資産が要るので `#[ignore = "needs assets"]` を付け、環境変数 `SEKKAI_DICT`・`SEKKAI_ZENZ` で辞書とモデルのパスを受け取って短い読みを判定し、`Response.segments` が読みを左から隙間なく覆うことを確かめる（Verify では走らない。T004 の後に手で走らせたら Log に書いてよい）。
- 依存は `sweet-engine`・`sweet-zenz`（path）・`anyhow`・`serde`（derive）だけ。新しい crate の版は tacitype の `Cargo.lock` と同じ版（`anyhow`・`serde`）を選び、`~/.cargo` にあるものを使う（`CARGO_NET_OFFLINE=true` で通るように）。workspace の `members` に `crates/rule` を足す。
- コード中の仕様参照は `sekkai M001 SC7`・`sekkai M001 E5` の接頭辞で書く。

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

## Intent coverage

- SC7

## Acceptance criteria

1. SC7: `crates/rule`（`sekkai-rule`）が workspace の `members` にあり、Interface contract「判定の型」の型・`Judge`・`Engine`・`Engine::load`・`sekkai_rule::logic` と「規則の中心」の `RuleConfig`・`hold_reasons`・`right_counts`・`flush_count`・`is_period` を公開し、`crates/rule/tests/logic.rs`（tacitype `/home/yuta/Documents/tacitype/tacitype-gsd-path/tests/engine_logic.rs` の写し）が全部通る
2. SC7: 「右の入力済み文節の数」は `flush_count` の引数 `right_done` で呼び出し側から受け取り、`crates/rule/tests/rule_core.rs` が、同じ `ready` に対して `right_done` を変えると流れる数が変わること（ちょうど `hold` なら流れ、`hold - 1` なら流れず、その右も流れない）と、`right_counts(n, Counting::Eng)` が `right_counts(n, Counting::EngAll)` よりいちばん右以外の各位置で 1 少なく（いちばん右は両方 0）、いちばん右の入力中の文節を数えないことを固定して通る
3. `crates/rule/tests/rule_core.rs` が、合成した `Response` で `hold_reasons` の各理由（閾値未満・有力な同音語で右がない・選び直した読み・食い違い・未知語）がそれぞれ単独で付くこと、`instant` の読みは閾値と同音語の理由が付かないこと、`Conditions` で切った理由は付かないことを固定して通る
4. `Engine: Send` がコンパイル時に確かめられ（`fn assert_send<T: Send>() {}` などのテスト）、`crates/rule/src` に `ZenzReranker`・`with_reranker`・`with_history`・`with_user_dict` がない（コメントを除く）
5. `crates/rule/tests/engine_model.rs` は `#[ignore = "needs assets"]` 付きで、資産なしの `cargo test` では走らずに通る

## Verify

```bash
CARGO_NET_OFFLINE=true nix develop -c cargo test --locked --release --manifest-path crates/rule/Cargo.toml
```

Heavy: no

## Log

- 2026-11-28 — created by planner
- 2026-11-28 — build_T002: crates/rule（sekkai-rule）を追加し workspace members に登録。engine.rs は tacitype src/engine/mod.rs の写しで、差分は `Engine::load(dict: &Path, model: &Path, opts)` への資産の受け取り方と module の置き場（`crate::logic`）だけ。logic.rs は tacitype src/engine/logic.rs とバイト一致。rule.rs に Conditions・RuleConfig・HoldReason・hold_reasons・Counting・right_counts・flush_count・PERIODS・COMMAS・is_period（judge_and_flush の判定条件の節と左からの流しのループの写し、right_done は引数）。lib.rs で `Engine: Send` を const で確かめ、tests/rule_core.rs にも assert_send。tests/logic.rs は tacitype tests/engine_logic.rs の import だけ書き換えた写し。tests/engine_model.rs は `#[ignore = "needs assets"]`（SEKKAI_DICT・SEKKAI_ZENZ）。依存: anyhow は workspace（lock に既にある 1.0.104 をそのまま使用、lock の変更は sekkai-rule の package 追加だけ）、serde 1.0.229（tacitype と同版、lock に既存）。
- 2026-11-28 — build_T002 Verify: `CARGO_NET_OFFLINE=true nix develop -c cargo test --locked --release --manifest-path crates/rule/Cargo.toml` pass（logic 14 passed、rule_core 9 passed、engine_model 1 ignored、警告なし）。`git diff --cached --quiet` 成功。
- 2026-11-28 — orchestrator Verify (isolate gsd-path-task/tacitype-T002): pass, exit 0; output tail:
  ```
  test engine_is_send ... ok
  test instant_skips_threshold_and_homophones_only ... ok
  test period_class ... ok
  test right_done_comes_from_the_caller ... ok
  
  test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
  
  
  running 0 tests
  
  test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
  
  warning: Git tree '/home/yuta/.gsd-path/projects/a08b743307a27dfd7f20d22233e2430a7a81b6e4621beb8bb1a4cbd98a4826f7/2504cf4fb31c720d4c298ed35c5be8a3cf1c9b287a8194c58b8b9035813deac4/task/tacitype-T002' is dirty
     Compiling sekkai-rule v0.8.6 (/home/yuta/.gsd-path/projects/a08b743307a27dfd7f20d22233e2430a7a81b6e4621beb8bb1a4cbd98a4826f7/2504cf4fb31c720d4c298ed35c5be8a3cf1c9b287a8194c58b8b9035813deac4/task/tacitype-T002/crates/rule)
      Finished `release` profile [optimized + debuginfo] target(s) in 4.29s
       Running unittests src/lib.rs (target/release/deps/sekkai_rule-3b115a0dd8970d97)
       Running tests/engine_model.rs (target/release/deps/engine_model-2122b30391651f1e)
       Running tests/logic.rs (target/release/deps/logic-5d14a5a6eeeb3e65)
       Running tests/rule_core.rs (target/release/deps/rule_core-37729417b2507ce0)
     Doc-tests sekkai_rule
  ```
