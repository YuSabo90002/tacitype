---
id: T008
title: 履歴学習（前半で危険語・即決定語、後半で効果）を作る
wave: 3
deps: [T001, T002, T003, T005, T006]
status: done
agent: build_T008
base: 31fad30ddb5baf01c3fa7d9273ed683ca670227f
worktree: null
task_branch: null
files:
  - src/learn
  - tests/learn_split.rs
  - tests/learn_cli.rs
---

# T008 — 履歴学習（前半で危険語・即決定語、後半で効果）を作る

## Context

SC7 の履歴学習コマンドを作る（SYNTHESIS § 履歴学習）。時系列の前半で危険語と即決定語の集合を作り、後半だけで学習あり／なしの指標を比べる。時系列の順は、引数で渡したファイルの順、ディレクトリはファイル名の昇順、ファイル内は先頭から（E7）で、これは前処理（T002）の JSONL の `index` の順そのもの。前半と後半の境界は、正解文節数の累計が半分に達した文の直後で、文を途中で割らない（E8）。危険語は、前半で一度でも誤って決定した読みと表記の組の読み。即決定語は、前半で `learn.instant_min_count` 回（既定 2）以上決定され、一度も誤らなかった読み。後半を評価するときは、危険語を「過去に選び直した読み」の初期集合として与え、即決定語は閾値を免除する（`LearnedSets` を `sim::run` に渡す。意味は T005 が実装済み）。学習なしの側は空の集合で始める。どちらの側も、文の終わりに選び直した読みを足す仕組みは同じに動く。指標は後半の文だけで集計する（SC11）。sweet-engine の `learn` は使わない。

## Approach

- 境界：JSONL の順に正解文節数を累計し、`2 × 累計 ≥ 総数` を初めて満たした文までを前半、その次の文からを後半とする。総数が 0 や 1 文だけのときもエラーにせず、前半か後半が空であることを `sets.json` と標準出力に示す。
- 前半は空の `LearnedSets` で `sim::run` を流し、その `SegmentRecord` から集合を作る（読みはエンジン文節の `reading`）。後半は学習なし（空）と学習あり（集めた集合）の2回を、同じ `Engine` で直列に流す。後半の実行には後半の文だけを渡す。
- 指標は `metrics::compute` と `metrics_csv_row`（T006）で出し、`compare.csv` の2行にする。除外文数は要約から入れる。
- 境界の計算（E8）と集合の作り方は純粋な関数にし、`tests/learn_split.rs` で資産なしに確かめる。模擬の判定器で「後半だけで集計」を確かめるテストも資産なしで書ける。`tacitype prep` と `tacitype learn` を実モデルで通すテストは `tests/learn_cli.rs` に置き `#[ignore = "needs assets"]` を付ける。

## Interface contract

- 【資産・モデル・CPU 情報（T001 が `src/assets.rs`・`src/bench.rs` で定義）】
- `src/assets.rs`: `#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize, clap::ValueEnum)] #[serde(rename_all = "lowercase")] pub enum Model { Xsmall, Small }`
- `src/assets.rs`: `impl Model { pub fn name(self) -> &'static str; pub fn readme_mean_ms(self) -> f64; }`（`name` は `"xsmall"`／`"small"`、`readme_mean_ms` は 3.4／12.4）
- `src/assets.rs`: `#[derive(Clone, Debug)] pub struct Assets { pub root: std::path::PathBuf }`
- `src/assets.rs`: `impl Assets { pub fn locate() -> anyhow::Result<Assets>; pub fn system_dict(&self) -> std::path::PathBuf; pub fn zenz_dir(&self, m: Model) -> std::path::PathBuf; pub fn sudachi_dict(&self) -> std::path::PathBuf; }`。`locate` は環境変数 `TACITYPE_ASSETS`、なければカレントディレクトリの `assets`、なければ `env!("CARGO_MANIFEST_DIR")` の下の `assets` の順に探し、`system.dict` がなければ `scripts/fetch-assets.sh` の実行を案内するエラーを返す。パスは `<root>/system.dict`、`<root>/zenz-v3.1-xsmall`・`<root>/zenz-v3.1-small`（`config.json`・`vocab.json`・`merges.txt`・`model.safetensors` を持つ HF ディレクトリ）、`<root>/sudachi/system_core.dic`
- `src/bench.rs`: `#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)] pub struct CpuInfo { pub cpu: String, pub avx2: bool, pub fma: bool, pub threads: usize }`、`impl CpuInfo { pub fn detect() -> CpuInfo }`（`threads` は `std::thread::available_parallelism`）

- 【learn コマンド（T001 が引数を定義、T008 が実装）】
- `src/cli.rs`: `#[derive(clap::Args, Debug)] pub struct LearnArgs { #[arg(long, default_value = "out/prep/corpus.jsonl")] pub corpus: std::path::PathBuf, #[arg(long, default_value = "config/default.toml")] pub config: std::path::PathBuf, #[arg(long, value_enum)] pub model: Option<Model>, #[arg(long, default_value = "out/learn")] pub out: std::path::PathBuf }`
- `src/learn/mod.rs`: `pub fn run_cli(args: &crate::cli::LearnArgs) -> anyhow::Result<()>`（T001 は「未実装」のエラーを返す仮実装、T008 が実装）
- コマンド: `tacitype learn [--corpus out/prep/corpus.jsonl] [--config config/default.toml] [--model xsmall|small] [--out out/learn]`

- 【コーパス（T002 が `src/corpus/` で定義）】
- `src/corpus/mod.rs`: `#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)] pub struct GoldBunsetsu { pub surface: String, pub reading: String, pub keys: String }`（`surface` は NFC の表記、`reading` はひらがなの読みで句読点・括弧・長音符はそのまま、`keys` はローマ字の打鍵列）
- `src/corpus/mod.rs`: `#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)] pub struct Sentence { pub file: String, pub index: u64, pub paragraph: u64, pub context_break: bool, pub text: String, pub bunsetsu: Vec<GoldBunsetsu> }`。`index` は採用した文の入力順の通し番号（0 始まり、除外した文は数えない）。`paragraph` は全ファイル通しの段落番号（0 始まり、空でない行ごとに 1 増え、ファイルが変わっても増える）。`context_break` は同じ段落で直前の文が除外されたとき true
- `src/corpus/mod.rs`: `#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)] pub struct PrepSummary { pub files: Vec<String>, pub sentences: u64, pub excluded_total: u64, pub excluded_by_reason: std::collections::BTreeMap<String, u64> }`。E5 による除外の理由名は `disallowed_char`。ほかの理由名も snake_case
- `src/corpus/mod.rs`: `pub struct Prepared { pub sentences: Vec<Sentence>, pub summary: PrepSummary }`、`pub fn prepare(inputs: &[std::path::PathBuf], assets: &crate::assets::Assets, romaji_table: &std::path::Path) -> anyhow::Result<Prepared>`
- `src/corpus/mod.rs`: `pub fn read_jsonl(path: &std::path::Path) -> anyhow::Result<Vec<Sentence>>`、`pub fn summary_path(jsonl: &std::path::Path) -> std::path::PathBuf`（`X.jsonl` → `X.summary.json`）、`pub fn read_summary(path: &std::path::Path) -> anyhow::Result<PrepSummary>`
- ファイル: JSONL は1行に `Sentence` 1件を serde_json で書き（キーはフィールド名どおり）、入力順に並べる。要約は `summary_path(<JSONL>)` に `PrepSummary` の JSON
- 文内の位置: 各文の `bunsetsu[*].reading` を連結した読みの UTF-8 バイト位置を、文内の位置として使う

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

- 【learn の出力（T008 が定義）】
- `tacitype learn` は `--out`（既定 `out/learn`）に次を書く: `compare.csv`（`METRICS_HEADER` の列で、`label` が `learn_off` と `learn_on` の2行。後半の文だけで集計）、`sets.json`（`{"split_after_index": <前半の最後の文の index>, "first_half_sentences": <件数>, "second_half_sentences": <件数>, "risky": [<読み>...], "instant": [<読み>...]}`、配列は昇順）

## Intent coverage

- SC7
- SC11

## Acceptance criteria

1. (SC7) `tacitype learn` が、時系列の前半で危険語と即決定語の集合を作り、後半だけで学習あり／なしの指標を比べて、Interface contract「learn の出力」の `compare.csv`（`learn_off`・`learn_on` の2行）と `sets.json` を書く。
2. (E7) `tests/learn_cli.rs` が、時系列の順が、引数で渡したファイルの順、ディレクトリはファイル名の昇順、ファイル内は先頭からであることを、一時ディレクトリに作った複数ファイルとディレクトリを特定の引数順で `tacitype prep` に渡し、`tacitype learn` の `sets.json` の境界（`split_after_index`）と前半・後半の件数がその順で決まることで確かめる。
3. (E8) `tests/learn_split.rs` が、前半と後半の境界は正解文節数の累計が半分に達した文の直後であること（`2 × 累計 ≥ 総数` を初めて満たした文まで前半）、文を途中で割らないことを、総数が偶数・奇数・ちょうど半分で切れる場合で確かめる。
4. (SC11) `tests/learn_split.rs` または `tests/learn_cli.rs` が、履歴学習の効果を後半だけで測ること（`compare.csv` の `gold_bunsetsu` が後半の正解文節数に等しく、前半の文が指標に入らない）を確かめる。
5. 危険語は前半で誤って決定した読み、即決定語は前半で `instant_min_count` 回以上決定されて一度も誤らなかった読みで、学習なしの側は空の集合で始まり、両側とも文の終わりに選び直した読みを足す。

## Verify

```bash
nix develop -c bash -euo pipefail -c 'test -f tests/learn_cli.rs && test -f tests/learn_split.rs && scripts/fetch-assets.sh && cargo test --locked --release --test learn_split && cargo test --locked --release --test learn_cli -- --include-ignored --test-threads=1'
```

Heavy: yes

## Log

- 2026-11-27 — created by planner
- 2026-11-27 — build_T008: implemented `src/learn/mod.rs` (`split_point` E8, `build_sets`, `run_learning`, `compare_csv`, `sets_json`, `write_outputs`, `run_cli`); tests `tests/learn_split.rs` (6, mock judge, no assets) and `tests/learn_cli.rs` (2, `#[ignore = "needs assets"]`). Readings: risky = engine-segment readings that came out wrong (`!correct`) in the first half; instant = readings with `decided_step.is_some()` and correct ≥ `instant_min_count` times in the first half and never wrong (so period-trigger decisions count as decisions). learn requires the prep summary (like eval) for `excluded_sentences`. First half / learn_off / learn_on run serially on one Engine, memo off; the second-half runs receive only second-half sentences.
- 2026-11-27 — build_T008 Verify (exact command, scratch clone at base 31fad30 + patch committed): pass — learn_split 6/6, learn_cli 2/2. Sample (xsmall, default config): split after index 44; first half 45 sentences / 242 gold, second half 45 / 238; risky 16, instant 7; learn_off early 20.17% misdecision 0/48 final 94.12%; learn_on early 16.81% misdecision 0/40 final 94.12%; excluded 5.
- 2026-11-27 — orchestrator Verify (sidecar gsd-path-verify/task-t008-verify): pass, exit 0; output tail:
  ```
     Compiling fastrand v2.5.0
     Compiling thiserror-impl v1.0.69
     Compiling serde_derive v1.0.229
     Compiling clap_derive v4.6.9
     Compiling tempfile v3.27.0
     Compiling fancy-regex v0.13.0
     Compiling regex v1.13.2
     Compiling clap v4.6.10
     Compiling sweet-zenz v0.8.6 (https://github.com/frost-1256/sweet-ime?rev=aff073b69154d25b11965e54181141508e1abb9c#aff073b6)
     Compiling serde_spanned v0.6.9
     Compiling toml_datetime v0.6.11
     Compiling sudachi v0.7.0 (https://github.com/WorksApplications/sudachi.rs?rev=5de0410b6edfd428fc510cc9763440772e9619d5#5de0410b)
     Compiling toml_edit v0.22.27
     Compiling toml v0.8.23
     Compiling tacitype v0.1.0 (/home/yuta/.gsd-path/projects/1719c2968710601b9e013834aaf2216c0c27abe9393f5301beb646442c9b76fc/ae10e25e4ed41fe127c530146e132205b9203af343b38938fa42c431407ac861/verify/task-t008-verify)
      Finished `release` profile [optimized] target(s) in 12.20s
       Running tests/learn_split.rs (target/release/deps/learn_split-d82dc0e4f620f8f2)
     Compiling tacitype v0.1.0 (/home/yuta/.gsd-path/projects/1719c2968710601b9e013834aaf2216c0c27abe9393f5301beb646442c9b76fc/ae10e25e4ed41fe127c530146e132205b9203af343b38938fa42c431407ac861/verify/task-t008-verify)
      Finished `release` profile [optimized] target(s) in 0.58s
       Running tests/learn_cli.rs (target/release/deps/learn_cli-de180ea237361a89)
  ```
- 2026-11-27 — orchestrator regression Verify of T001 (sidecar gsd-path-verify/task-t008-verify): pass, exit 0; output tail:
  ```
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
  fetch-assets: assets ready in /home/yuta/.gsd-path/projects/1719c2968710601b9e013834aaf2216c0c27abe9393f5301beb646442c9b76fc/ae10e25e4ed41fe127c530146e132205b9203af343b38938fa42c431407ac861/verify/task-t008-verify/assets (cache: /home/yuta/.cache/tacitype)
     Compiling bitflags v2.13.2
     Compiling sudachi v0.7.0 (https://github.com/WorksApplications/sudachi.rs?rev=5de0410b6edfd428fc510cc9763440772e9619d5#5de0410b)
     Compiling tacitype v0.1.0 (/home/yuta/.gsd-path/projects/1719c2968710601b9e013834aaf2216c0c27abe9393f5301beb646442c9b76fc/ae10e25e4ed41fe127c530146e132205b9203af343b38938fa42c431407ac861/verify/task-t008-verify)
      Finished `release` profile [optimized] target(s) in 5.01s
     Compiling tacitype v0.1.0 (/home/yuta/.gsd-path/projects/1719c2968710601b9e013834aaf2216c0c27abe9393f5301beb646442c9b76fc/ae10e25e4ed41fe127c530146e132205b9203af343b38938fa42c431407ac861/verify/task-t008-verify)
      Finished `release` profile [optimized] target(s) in 0.29s
       Running tests/bench_ratio.rs (target/release/deps/bench_ratio-b53072f23ec6cbc0)
      Finished `release` profile [optimized] target(s) in 0.03s
       Running `target/release/tacitype bench --out out/bench/bench.csv --fail-on-slow`
  ```
