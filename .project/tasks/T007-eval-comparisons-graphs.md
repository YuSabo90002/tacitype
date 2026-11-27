---
id: T007
title: 評価の追加比較とグラフ（トレードオフ曲線・右の文脈）を足す
wave: 3
deps: [T003, T005, T006]
status: done
agent: build_T007
base: 78a7b1fb207b71c3cf4486210b1d9eb0ffe3dd5f
worktree: null
task_branch: null
files:
  - src/eval/mod.rs
  - src/eval/compare.rs
  - src/eval/plot.rs
  - tests/eval_outputs.rs
---

# T007 — 評価の追加比較とグラフ（トレードオフ曲線・右の文脈）を足す

## Context

SC6 の残り（追加比較の CSV、閾値を振ったトレードオフ曲線と右の文脈 0〜3 の正解率比較のグラフ）を、T006 の `tacitype eval` に足す。追加比較は、保留数 1・2・3 別の流れた誤り率と平均 preedit 長、猶予中に検出できた誤りと猶予後に流れた誤りの別、読点の扱い2通りの比較（誤り率と preedit 長の分布）、区切りの正解率（下書きのみと zenz 検証あり）、候補一覧に正解が含まれる率、延長された保留の割合と語一覧（SYNTHESIS § 指標の定義の細部）。トレードオフ曲線は閾値 0〜8 nats を 0.5 刻みで振る（SYNTHESIS § 閾値と「有力」線引きの暫定既定値と振る範囲）。グラフは plotters 0.3.7 の SVG バックエンドだけで出す（フォントのシステムライブラリを使わない。日本語のラベルは表示側のフォント任せ）。設定点を振る実行では (プロンプト, 候補列) のメモを使ってよいが、その実行の時間は再評価時間の指標に使わない（SYNTHESIS § 評価の実行モデル）。

## Approach

- 設定点ごとに `sim::run` を直列に、決まった順で流す（並列にしない。`Engine` は1つで、モデルの読み込みは1回）。主設定の実行（T006、メモなし）を先に済ませてから `Engine::set_memo(true)` にして、保留数・読点・右の文脈・閾値の各設定点を流す。主設定以外は既定の設定から1つのつまみだけを変える。
- 区切りの正解率：正解側の文節のうち、両端が出力の区切りと一致する割合。zenz 検証ありは主設定の `GoldRecord.boundary_ok` から。下書きのみは各文の読み全体を `Judge::draft` に通した区切りで数える。
- 候補一覧に正解が含まれる率は `GoldRecord.candidate_hit`、延長された保留は `GoldRecord.extended`、猶予中に検出できた誤りは `GoldRecord.detected_in_grace`（誤っていて早期に流れたもののうち、`detected_in_grace` が偽のものが猶予後に流れた誤り）。
- CSV には丸めない値を書き、丸めはグラフのラベルだけで行う（E13 を新しい CSV にも当てる）。早期確定が 0 件の設定点は率を空欄にし、グラフでは点を描かない。並びと内容は実行ごとに同じにする（時間の列を除く）。
- `tests/eval_outputs.rs` は実モデルでサンプルを評価するので `#[ignore = "needs assets"]` を付ける。T006 の `tests/eval_metrics.rs`・`tests/eval_cli.rs` を壊さない（`src/eval/mod.rs` は T006 のファイルでもある）。

## Interface contract

- 【eval コマンド（T001 が引数を定義、T006・T007 が実装）】
- `src/cli.rs`: `#[derive(clap::Args, Debug)] pub struct EvalArgs { #[arg(long, default_value = "out/prep/corpus.jsonl")] pub corpus: std::path::PathBuf, #[arg(long, default_value = "config/default.toml")] pub config: std::path::PathBuf, #[arg(long, value_enum)] pub model: Option<Model>, #[arg(long, default_value = "out/eval")] pub out: std::path::PathBuf }`
- `src/eval/mod.rs`: `pub fn run_cli(args: &crate::cli::EvalArgs) -> anyhow::Result<()>`（T001 は「未実装」のエラーを返す仮実装、T006 が実装、T007 が比較とグラフを足す）
- コマンド: `tacitype eval [--corpus out/prep/corpus.jsonl] [--config config/default.toml] [--model xsmall|small] [--out out/eval]`。要約ファイル `corpus::summary_path(corpus)` がなければ非 0

- 【変換呼び出し層（T003 が `src/engine/` で定義）】
- `src/engine/mod.rs`: `#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)] pub struct SpanCandidate { pub start: usize, pub end: usize, pub surface: String }`（位置は読み（`Request::reading` または `draft` に渡した読み）の中の UTF-8 バイト位置）
- `src/engine/mod.rs`: `#[derive(Clone, Debug, PartialEq, Eq)] pub struct FixedSpan { pub end: usize, pub surface: Option<String> }`（左から `end` の昇順。`surface` が `Some` の区間は決定済みで、その表記を保つ。`None` は区切りだけを固定する）
- `src/engine/mod.rs`: `#[derive(Clone, Copy, Debug)] pub struct Request<'a> { pub left_context: &'a str, pub reading: &'a str, pub fixed: &'a [FixedSpan], pub right_context: usize, pub detect: bool }`（`left_context` は段落内で流れた表記の連結で空でもよい。`reading` は preedit 全体のひらがなの読み。`right_context` は 0..=3）
- `src/engine/mod.rs`: `#[derive(Clone, Debug, PartialEq)] pub struct SegmentView { pub start: usize, pub end: usize, pub reading: String, pub surface: String, pub margin: f64, pub agree: bool, pub homophone_gap: f64, pub unknown: bool, pub candidates: Vec<SpanCandidate>, pub unconstrained_differs: Option<bool> }`
- `src/engine/mod.rs`: `#[derive(Clone, Debug, PartialEq)] pub struct Response { pub segments: Vec<SegmentView>, pub draft: Vec<SpanCandidate>, pub fallback_used: bool, pub surviving_candidates: usize, pub memo: bool, pub elapsed: std::time::Duration }`
- `src/engine/mod.rs`: `pub trait Judge { fn judge(&mut self, req: &Request<'_>) -> anyhow::Result<Response>; fn draft(&mut self, reading: &str) -> anyhow::Result<Vec<SpanCandidate>>; }`
- `src/engine/mod.rs`: `#[derive(Clone, Copy, Debug, PartialEq, Eq)] pub struct EngineOptions { pub nbest: usize, pub segment_k: usize }`、`pub struct Engine`、`impl Engine { pub fn load(assets: &crate::assets::Assets, model: crate::assets::Model, opts: EngineOptions) -> anyhow::Result<Engine>; pub fn set_memo(&mut self, on: bool); }`、`impl Judge for Engine`
- 意味: `segments` は `reading` 全体を左から隙間なく覆う。`fixed` の各 `end` は必ず区切りとして現れ、`surface: Some(s)` の区間の `SegmentView.surface` は `s` に等しい。未決定の文節の `surface`・`margin`・`agree` は、その文節から右へ `right_context` 文節目の終わり（preedit の末尾が上限）で切り詰めた読みでの判断から取る。`margin` は nats で、対立候補がなければ `f64::INFINITY`。決定済みの区間の `margin`・`agree`・`homophone_gap` は使わない。`homophone_gap` は文節の読みだけを左文脈なしで採点したときの、第一候補と最良の別表記の差（別表記がなければ `f64::INFINITY`）。`unknown` は文節の語のどれかが `Dictionary::lookup` で見出しを持たないとき true。`candidates` はこの区間に重なる n-best と `segment_candidates` の候補（区切り違いを含む、重複なし）。`unconstrained_differs` は `detect` が true のときだけ `Some` で、制約なしの zenz 第一候補がこの区間で区切りか表記が `surface` と違えば `Some(true)`。`draft` は `convert` の 0 番の区切りと表記。`elapsed` は判定のための `convert`＋`score` の時間で、`detect` の処理を含まない。`memo` はメモが有効だったか。`draft()` は読み全体を左文脈なし・固定なしで `convert` した 0 番の区切りと表記

- 【シミュレーター（T005 が `src/sim/` で定義）】
- `src/sim/config.rs`（`src/sim/mod.rs` から `pub use config::*;`）: `#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)] #[serde(rename_all = "lowercase")] pub enum Comma { Plain, Period }`
- `src/sim/config.rs`: `pub struct Decision { pub threshold_nats: f64, pub strong_nats: f64, pub hold: u8, pub right_context: u8, pub comma: Comma }`、`pub struct Conditions { pub homophones: bool, pub reselected: bool, pub disagreement: bool, pub unknown_word: bool }`、`pub struct Candidates { pub nbest: usize, pub segment_k: usize }`、`pub struct Learn { pub instant_min_count: u32 }`、`pub struct SimConfig { pub model: Model, pub decision: Decision, pub conditions: Conditions, pub candidates: Candidates, pub learn: Learn, pub provenance: std::collections::BTreeMap<String, String> }`（どれも `#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]`）
- `src/sim/config.rs`: `impl SimConfig { pub fn load(path: &std::path::Path) -> anyhow::Result<SimConfig>; pub fn engine_options(&self) -> EngineOptions; }`。`load` は hold が 1..=3、right_context が 0..=3 の外ならエラー
- `src/sim/mod.rs`: `#[derive(Clone, Debug, Default, PartialEq)] pub struct LearnedSets { pub risky: std::collections::BTreeSet<String>, pub instant: std::collections::BTreeSet<String> }`（要素はひらがなの読み）
- `src/sim/mod.rs`: `pub fn run<J: Judge>(judge: &mut J, sentences: &[Sentence], cfg: &SimConfig, learned: &LearnedSets) -> anyhow::Result<SimLog>`
- `src/sim/mod.rs`: `#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)] #[serde(rename_all = "snake_case")] pub enum ForceReason { Period, Comma, ParagraphEnd, ContextBreak }`、同じ derive と serde で `pub enum HoldReason { Threshold, Homophones, Reselected, Disagreement, UnknownWord }`、`pub enum SegState { Pending, Decided }`
- `src/sim/mod.rs`: `pub struct HistoryEntry { pub step: u64, pub surface: String, pub state: SegState }`
- `src/sim/mod.rs`: `pub struct SegmentRecord { pub sentence: u64, pub paragraph: u64, pub seg: u32, pub start: usize, pub end: usize, pub reading: String, pub history: Vec<HistoryEntry>, pub decided_step: Option<u64>, pub flushed_step: u64, pub forced: bool, pub force_reason: Option<ForceReason>, pub surface: String, pub candidates: Vec<SpanCandidate>, pub hold_reasons: Vec<HoldReason>, pub correct: bool, pub detected_in_grace: bool, pub extended: bool }`
- `src/sim/mod.rs`: `pub struct GoldRecord { pub file: String, pub sentence: u64, pub index: u32, pub paragraph: u64, pub reading: String, pub surface: String, pub output: String, pub correct: bool, pub forced: bool, pub flushed_step: u64, pub boundary_ok: bool, pub candidate_hit: bool, pub extended: bool, pub detected_in_grace: bool }`
- `src/sim/mod.rs`: `pub struct StepRecord { pub step: u64, pub sentence: u64, pub preedit_chars: usize, pub elapsed_us: u64, pub memo: bool }`
- `src/sim/mod.rs`: `pub struct SimLog { pub segments: Vec<SegmentRecord>, pub gold: Vec<GoldRecord>, pub steps: Vec<StepRecord> }`（`HistoryEntry` から `SimLog` まで、どれも `#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]`。並びは入力順：ファイル→文→文節）
- 意味: `sentence` は `Sentence::index`。`step` は正解文節の入力の通し番号（0 始まり、`run` に渡した文の全体で数える）。`start`・`end` は文内の位置。`forced` は句点類・読点（`comma = "period"` のとき）・段落末・文脈の切れ目で流れたとき true で、早期確定は `forced == false`。`extended` はその文節が現れてから hold 文節ぶん入力されたあとも未決定だったとき true。`GoldRecord` は正解文節ごとで、`index` は文内の文節番号、`output` は対応するまとまりの出力表記の連結、`correct` はまとまり単位の `surface_eq`、`forced` は覆うエンジン文節のどれかが強制で流れたとき true、`flushed_step` は覆うエンジン文節が最後に流れたステップ、`boundary_ok` は両端が出力の区切りと一致、`candidate_hit` は流れる直前のステップの `candidates` に正解と同じ区間・同じ表記（`surface_eq`）があった、`extended` は覆うエンジン文節のどれかが `extended`、`detected_in_grace` は誤りで、決定してから流れる前に `unconstrained_differs == Some(true)` が出た。`StepRecord.elapsed_us` は `Response.elapsed` と規則の判定の時間の和、`memo` は `Response.memo`

- 【指標（T006 が `src/eval/metrics.rs` で定義）】
- `src/eval/metrics.rs`（`src/eval/mod.rs` から `pub mod metrics;`）: `#[derive(Clone, Debug, PartialEq, serde::Serialize)] pub struct Metrics { pub gold_bunsetsu: u64, pub early_flushed: u64, pub early_wrong: u64, pub forced_flushed: u64, pub correct_total: u64, pub early_commit_rate: f64, pub misdecision_rate: f64, pub misdecision_rate_all: f64, pub rule_of_three_upper: f64, pub final_accuracy: f64, pub mean_preedit_chars: f64, pub reeval_p95_ms: Option<f64>, pub excluded_sentences: u64 }`
- `src/eval/metrics.rs`: `pub fn compute(log: &SimLog, excluded_sentences: u64) -> Metrics`。数は `log.gold` の正解文節で数える。`early_commit_rate = early_flushed / gold_bunsetsu`、`misdecision_rate = early_wrong / early_flushed`、`misdecision_rate_all = early_wrong / gold_bunsetsu`、`rule_of_three_upper = 3 / early_flushed`、`final_accuracy = correct_total / gold_bunsetsu`、`mean_preedit_chars` は `log.steps` の `preedit_chars` の平均、`reeval_p95_ms` は全ステップの `elapsed_us` の nearest-rank p95 をミリ秒にしたもの（`memo == true` のステップが1つでもあれば `None`）。分母が 0 の率は `f64::NAN`
- `src/eval/metrics.rs`: `pub const METRICS_HEADER: &str = "label,model,threshold_nats,strong_nats,hold,right_context,comma,gold_bunsetsu,early_flushed,early_wrong,forced_flushed,correct_total,early_commit_rate,misdecision_rate,misdecision_rate_all,rule_of_three_upper,final_accuracy,mean_preedit_chars,reeval_p95_ms,excluded_sentences";`
- `src/eval/metrics.rs`: `pub fn metrics_csv_row(label: &str, cfg: &SimConfig, m: &Metrics) -> String`（`METRICS_HEADER` の列順。f64 は `{}` で丸めずに書き、NaN と `None` は空欄）

- 【eval の出力・追加比較とグラフ（T007 が定義）】
- `tacitype eval` は同じ `--out` に次も書く（列名は各ファイルの1行目に書く）: `hold.csv`（保留数 1・2・3 ごとの流れた誤り率、平均 preedit 長、猶予中に検出できた誤りの数、猶予後に流れた誤りの数）、`comma.csv`（`plain`・`period` ごとの誤り率と preedit 長の分布：平均・中央値・p95・最大）、`boundary.csv`（`draft`・`zenz` ごとの区切りの正解率）、`candidates.csv`（候補一覧に正解が含まれる率）、`extended.csv`（延長された保留の割合）、`extended-words.csv`（ヘッダ `reading,surface,count`）、`tradeoff.csv` と `tradeoff.svg`（閾値 0〜8 nats を 0.5 刻みの 17 点、各点の早期確定率と誤確定率）、`right-context.csv` と `right-context.svg`（右の文脈 0・1・2・3 の文末の正解率）

## Intent coverage

- SC6

## Acceptance criteria

1. (SC6) `tacitype eval --corpus out/prep/corpus.jsonl --out out/eval` が、T006 の出力に加えて、Interface contract「eval の出力・追加比較とグラフ」の CSV と SVG（hold.csv、comma.csv、boundary.csv、candidates.csv、extended.csv、extended-words.csv、tradeoff.csv、tradeoff.svg、right-context.csv、right-context.svg）を書く。
2. `tradeoff.csv` は閾値 0〜8 nats・0.5 刻みの 17 行、`right-context.csv` は右の文脈 0・1・2・3 の 4 行、`hold.csv` は保留数 1・2・3 の 3 行、`comma.csv` は `plain`・`period` の 2 行を持ち、`tradeoff.svg`・`right-context.svg` は SVG として読める（`<svg` で始まり、点や線の要素を含む）。
3. 区切りの正解率は下書きのみ（`Judge::draft`）と zenz 検証あり（主設定の流れた区切り）の2行、猶予中に検出できた誤りと猶予後に流れた誤りが別の列、延長された保留の割合と語一覧（`reading,surface,count`）が出る。
4. 新しい CSV も丸めない小数を書き、`metrics.csv` の再評価時間 p95 はメモなしの主設定の実行から取られている（設定点の実行はメモあり）。
5. `tests/eval_outputs.rs` が実モデル（xsmall）でサンプルを評価し、上の全ファイルの存在・行数・ヘッダを確かめる。

## Verify

```bash
nix develop -c bash -euo pipefail -c 'test -f tests/eval_outputs.rs && scripts/fetch-assets.sh && cargo test --locked --release --test eval_outputs -- --include-ignored --test-threads=1 && p=out/prep && cargo run --locked --release -- prep samples --out "$p/corpus.jsonl" && cargo run --locked --release -- eval --corpus "$p/corpus.jsonl" --out out/eval && for f in metrics.csv exclusions.csv misdecisions.csv hold.csv comma.csv boundary.csv candidates.csv extended.csv extended-words.csv tradeoff.csv tradeoff.svg right-context.csv right-context.svg; do test -s "out/eval/$f"; done && test "$(wc -l < out/eval/tradeoff.csv)" -eq 18'
```

Heavy: yes

## Log

- 2026-11-27 — created by planner
- 2026-11-27 — build_T007: added `src/eval/compare.rs` (setting points `run_points` — hold 1・2・3 → comma plain・period → right context 0〜3 → threshold 0〜8 nats ×0.5 (17), each varying one knob of the loaded config, serial on the one engine, identical decision configs run once and reused; `draft_boundaries` via `Judge::draft` on each sentence's whole reading; CSV builders for hold/comma/boundary/candidates/extended/extended-words/tradeoff/right-context), `src/eval/plot.rs` (plotters SVG backend, naive font: `tradeoff.svg` = early-commit rate × misdecision rate per threshold with threshold labels, rule-of-three upper (capped 100 %) and the 0.5 % guide; `right-context.svg` = final-accuracy bars on a 0〜100 % axis with rounded labels), and wiring in `src/eval/mod.rs` (`write_comparisons`; after the memo-free main run and the T006 tables: draft boundaries, then `set_memo(true)` for all points, progress `eval: <kind> i/n` on stderr). Interpretations: detected_in_grace / undetected_after_grace partition the early-flushed wrong gold bunsetsu (forced ones are not counted, matching the misdecision count); rates about early-flushed bunsetsu (misdecision_rate, misdecision_rate_all, rule_of_three_upper) are empty when early_flushed = 0 and such points are not drawn; early_commit_rate stays 0 there (a true value); comma.csv median/p95 are nearest-rank over steps; extended-words groups by (reading, gold surface), count desc then reading, surface. Tests: `tests/eval_outputs.rs` (4 mock tests + 1 ignored real-xsmall test checking every file's existence, rows, headers, SVG shape, memo-free p95, two-run identity). Verify (exact command, scratch clone at base 78a7b1f + this patch committed, shared target dir): exit 0 — eval_outputs 5 passed (57.9 s); prep 480 gold bunsetsu; eval wrote all 13 files, tradeoff.csv 18 lines. Also eval_metrics 9 passed, eval_cli 1 passed; clippy: no warnings in T007 files. Sample: draft boundary 0.6375 vs zenz 0.7917; candidate hit 0.51875; extended 52/480; tradeoff 0 nats 21.0 % / 3.96 % … 8 nats 1.67 % / 0 (rule-of-three 37.5 %).
- 2026-11-27 — orchestrator Verify (sidecar gsd-path-verify/task-t007-verify): pass, exit 0; output tail:
  ```
  eval: right-context 2/4
  eval: right-context 3/4
  eval: right-context 4/4
  eval: tradeoff 1/17
  eval: tradeoff 2/17
  eval: tradeoff 3/17
  eval: tradeoff 4/17
  eval: tradeoff 5/17
  eval: tradeoff 6/17
  eval: tradeoff 7/17
  eval: tradeoff 8/17
  eval: tradeoff 9/17
  eval: tradeoff 10/17
  eval: tradeoff 11/17
  eval: tradeoff 12/17
  eval: tradeoff 13/17
  eval: tradeoff 14/17
  eval: tradeoff 15/17
  eval: tradeoff 16/17
  eval: tradeoff 17/17
  ```
- 2026-11-27 — orchestrator regression Verify of T001 (sidecar gsd-path-verify/task-t007-verify): pass, exit 0; output tail:
  ```
  fetch-assets: ok (cached) sudachidict-raw-20261015/csv
  fetch-assets: ok (cached) sweet-dictc-aff073b69154d25b11965e54181141508e1abb9c
  fetch-assets: ok (cached) system-dict/mozc-1527a4cd1217cec4611cd4bc8d46f8c66ea79e6a_sudachidict-20261015_sweet-aff073b69154d25b11965e54181141508e1abb9c/system.dict
  fetch-assets: ok (cached) sudachi-dictionary-20261015-core.zip
  fetch-assets: ok (cached) sudachi-dictionary-20261015-core/system_core.dic
  fetch-assets: ok (cached) zenz-v3.1-xsmall-a728931c8b4867a53ca33d1ff3fe7360b0f15cd5/config.json
  fetch-assets: ok (cached) zenz-v3.1-xsmall-a728931c8b4867a53ca33d1ff3fe7360b0f15cd5/vocab.json
  fetch-assets: ok (cached) zenz-v3.1-xsmall-a728931c8b4867a53ca33d1ff3fe7360b0f15cd5/merges.txt
  fetch-assets: ok (cached) zenz-v3.1-xsmall-a728931c8b4867a53ca33d1ff3fe7360b0f15cd5/model.safetensors
  fetch-assets: ok (cached) zenz-v3.1-small-344612e331bf3ba752a9bfef6633c93c6b933ebb/config.json
  fetch-assets: ok (cached) zenz-v3.1-small-344612e331bf3ba752a9bfef6633c93c6b933ebb/vocab.json
  fetch-assets: ok (cached) zenz-v3.1-small-344612e331bf3ba752a9bfef6633c93c6b933ebb/merges.txt
  fetch-assets: ok (cached) zenz-v3.1-small-344612e331bf3ba752a9bfef6633c93c6b933ebb/model.safetensors
  fetch-assets: assets ready in /home/yuta/.gsd-path/projects/1719c2968710601b9e013834aaf2216c0c27abe9393f5301beb646442c9b76fc/ae10e25e4ed41fe127c530146e132205b9203af343b38938fa42c431407ac861/verify/task-t007-verify/assets (cache: /home/yuta/.cache/tacitype)
      Finished `release` profile [optimized] target(s) in 0.03s
     Compiling tacitype v0.1.0 (/home/yuta/.gsd-path/projects/1719c2968710601b9e013834aaf2216c0c27abe9393f5301beb646442c9b76fc/ae10e25e4ed41fe127c530146e132205b9203af343b38938fa42c431407ac861/verify/task-t007-verify)
      Finished `release` profile [optimized] target(s) in 0.29s
       Running tests/bench_ratio.rs (target/release/deps/bench_ratio-b53072f23ec6cbc0)
      Finished `release` profile [optimized] target(s) in 0.03s
       Running `target/release/tacitype bench --out out/bench/bench.csv --fail-on-slow`
  ```
- 2026-11-27 — orchestrator regression Verify of T006 (sidecar gsd-path-verify/task-t007-verify): pass, exit 0; output tail:
  ```
  fetch-assets: ok (cached) sudachidict-raw-20261015/csv
  fetch-assets: ok (cached) sweet-dictc-aff073b69154d25b11965e54181141508e1abb9c
  fetch-assets: ok (cached) system-dict/mozc-1527a4cd1217cec4611cd4bc8d46f8c66ea79e6a_sudachidict-20261015_sweet-aff073b69154d25b11965e54181141508e1abb9c/system.dict
  fetch-assets: ok (cached) sudachi-dictionary-20261015-core.zip
  fetch-assets: ok (cached) sudachi-dictionary-20261015-core/system_core.dic
  fetch-assets: ok (cached) zenz-v3.1-xsmall-a728931c8b4867a53ca33d1ff3fe7360b0f15cd5/config.json
  fetch-assets: ok (cached) zenz-v3.1-xsmall-a728931c8b4867a53ca33d1ff3fe7360b0f15cd5/vocab.json
  fetch-assets: ok (cached) zenz-v3.1-xsmall-a728931c8b4867a53ca33d1ff3fe7360b0f15cd5/merges.txt
  fetch-assets: ok (cached) zenz-v3.1-xsmall-a728931c8b4867a53ca33d1ff3fe7360b0f15cd5/model.safetensors
  fetch-assets: ok (cached) zenz-v3.1-small-344612e331bf3ba752a9bfef6633c93c6b933ebb/config.json
  fetch-assets: ok (cached) zenz-v3.1-small-344612e331bf3ba752a9bfef6633c93c6b933ebb/vocab.json
  fetch-assets: ok (cached) zenz-v3.1-small-344612e331bf3ba752a9bfef6633c93c6b933ebb/merges.txt
  fetch-assets: ok (cached) zenz-v3.1-small-344612e331bf3ba752a9bfef6633c93c6b933ebb/model.safetensors
  fetch-assets: assets ready in /home/yuta/.gsd-path/projects/1719c2968710601b9e013834aaf2216c0c27abe9393f5301beb646442c9b76fc/ae10e25e4ed41fe127c530146e132205b9203af343b38938fa42c431407ac861/verify/task-t007-verify/assets (cache: /home/yuta/.cache/tacitype)
     Compiling tacitype v0.1.0 (/home/yuta/.gsd-path/projects/1719c2968710601b9e013834aaf2216c0c27abe9393f5301beb646442c9b76fc/ae10e25e4ed41fe127c530146e132205b9203af343b38938fa42c431407ac861/verify/task-t007-verify)
      Finished `release` profile [optimized] target(s) in 0.84s
       Running tests/eval_metrics.rs (target/release/deps/eval_metrics-cfafcadcbee49875)
     Compiling tacitype v0.1.0 (/home/yuta/.gsd-path/projects/1719c2968710601b9e013834aaf2216c0c27abe9393f5301beb646442c9b76fc/ae10e25e4ed41fe127c530146e132205b9203af343b38938fa42c431407ac861/verify/task-t007-verify)
      Finished `release` profile [optimized] target(s) in 0.95s
       Running tests/eval_cli.rs (target/release/deps/eval_cli-aabea50a356b647b)
  ```
