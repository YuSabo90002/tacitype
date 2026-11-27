---
id: T005
title: 決定と切り離しの規則とシミュレーター本体を作る
wave: 2
deps: [T001, T002, T003, T004]
status: done
agent: build_T005
base: 1bcd61de0488a3eff412381b0b304666a592369b
worktree: null
task_branch: null
files:
  - src/sim
  - src/sim/mod.rs
  - src/sim/config.rs
  - tests/sim_rules.rs
  - tests/sim_cli.rs
---

# T005 — 決定と切り離しの規則とシミュレーター本体を作る

## Context

SC5 のシミュレーターを作る。1ステップでは正解の文節を1つ分、読みとして preedit の末尾に足し、`Judge::judge` で判定し、規則を当てる（SYNTHESIS § シミュレーターの文節単位と正解との対応づけ）。状態（未決定／決定済み／流れた）はエンジン側の文節ごとに持つ。決定（SYNTHESIS § 文節ごとの確信度の出し方、§ 保留条件4種の定義）：`margin_i` が確信の閾値以上、食い違いの条件が ON なら `agree_i` も真、有効な保留条件に当たらないこと。保留条件：(1) 同音語（`homophone_gap` ≤ 「有力」線引き）の文節は、判断に使う右の文脈に1文節以上が入るまで決定しない。(2) 選び直した読み：文の終わりで正誤が確定した時点で、誤って決定していた文節の読みを集合に足す（同じ文の中で正解を先読みしない）。集合の読みの文節は強制のきっかけまで決定しない。(3) `agree_i` が偽なら決定しない。(4) `unknown` なら決定しない。切り離し（設計メモ § 決定と切り離しの規則）：決定済みの文節は、いまの表記になってから後ろに保留数ぶんの文節が入力された時点で流れる。未決定の文節は文字数や文節数を理由に流れず、その右の文節も一緒に待つ。句点類「。．？！?!」で保留をすべて決定し、流すのは次の文節入力時。段落末で次の入力がなければその時点で流す。改行（段落の切れ目）で全部流して左文脈を無効にする。読点は設定で特別扱いなし／句点と同じ。正誤は `src/align.rs` の `align` で正解側の文節ごとに決め、強制で流れた文節は早期確定に数えない（SC11、E19）。履歴学習（T008）のために、危険語は「選び直した読み」の初期集合、即決定語は閾値の免除として受け取る（SYNTHESIS § 履歴学習）。

## Approach

- 決定済みの表記は自動で変えない。`Request.fixed` に、いちばん右の決定済み文節の終わりまでの区切りと決定済みの表記を渡す。返り値の決定済みの区間の表記が違っていたら、黙って受け入れずエラーにする。エンジンの区切りは決定済みの部分より右では自動に任せ、正解の区切りを渡さない（N3）。
- 「後ろに N 文節入力」は、その文節がいまの表記になってからのステップ数で数え、表記や区間が変わった文節は数え直す（E10）。流すのは左から順で、未決定の文節より右は流さない。
- 句点類と保留数の流しが同じステップに重なった文節は、強制（`force_reason = period`）として数える（指標が良く見えない側。PLAN.md § 計画上の解釈とリスク）。`context_break` の文の前では、段落末と同じく全部流して左文脈を無効にし、`force_reason = context_break` とする。
- 即決定語（`LearnedSets.instant` の読み）は、確信の閾値と同音語の保留を免除する。食い違い・未知語・選び直しの保留は残す（PLAN.md § 計画上の解釈とリスク）。危険語（`LearnedSets.risky`）は選び直した読みの初期集合にする。
- 左文脈は同じ段落で流れた表記の連結。`Request.detect` は決定済みで未流出の文節があるステップだけ true にする。`detected_in_grace` はその文節が決定されてから流れるまでに `unconstrained_differs == Some(true)` が出たら true。
- 実行は直列で、`Zenz` は1つ（`Engine` を1回だけ読み込む）。並列にしない（SYNTHESIS § 評価の実行モデル）。`StepRecord.elapsed_us` は `Response.elapsed` に規則の判定の時間（`Instant`）を足したもの。
- `tacitype sim` は `SimConfig::load` で設定を読み、`--model` で上書きし、`Assets::locate` と `Engine::load` で読み込み、Interface contract「sim の出力」のファイルを書く。`run.json` に `CpuInfo` とモデルを入れる。スレッド数を変えたいときは `taskset` を使う（`RAYON_NUM_THREADS` は効かない）ことを `--help` か出力に書く必要はない（README は T009）。
- 規則は `Judge` を実装した模擬の判定器（テストの中で作る）で資産なしに確かめる。実モデルでサンプルを流すテストは `tests/sim_cli.rs` に置き `#[ignore = "needs assets"]` を付ける。

## Interface contract

- 【資産・モデル・CPU 情報（T001 が `src/assets.rs`・`src/bench.rs` で定義）】
- `src/assets.rs`: `#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize, clap::ValueEnum)] #[serde(rename_all = "lowercase")] pub enum Model { Xsmall, Small }`
- `src/assets.rs`: `impl Model { pub fn name(self) -> &'static str; pub fn readme_mean_ms(self) -> f64; }`（`name` は `"xsmall"`／`"small"`、`readme_mean_ms` は 3.4／12.4）
- `src/assets.rs`: `#[derive(Clone, Debug)] pub struct Assets { pub root: std::path::PathBuf }`
- `src/assets.rs`: `impl Assets { pub fn locate() -> anyhow::Result<Assets>; pub fn system_dict(&self) -> std::path::PathBuf; pub fn zenz_dir(&self, m: Model) -> std::path::PathBuf; pub fn sudachi_dict(&self) -> std::path::PathBuf; }`。`locate` は環境変数 `TACITYPE_ASSETS`、なければカレントディレクトリの `assets`、なければ `env!("CARGO_MANIFEST_DIR")` の下の `assets` の順に探し、`system.dict` がなければ `scripts/fetch-assets.sh` の実行を案内するエラーを返す。パスは `<root>/system.dict`、`<root>/zenz-v3.1-xsmall`・`<root>/zenz-v3.1-small`（`config.json`・`vocab.json`・`merges.txt`・`model.safetensors` を持つ HF ディレクトリ）、`<root>/sudachi/system_core.dic`
- `src/bench.rs`: `#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)] pub struct CpuInfo { pub cpu: String, pub avx2: bool, pub fma: bool, pub threads: usize }`、`impl CpuInfo { pub fn detect() -> CpuInfo }`（`threads` は `std::thread::available_parallelism`）

- 【sim コマンド（T001 が引数を定義、T005 が実装）】
- `src/cli.rs`: `#[derive(clap::Args, Debug)] pub struct SimArgs { #[arg(long, default_value = "out/prep/corpus.jsonl")] pub corpus: std::path::PathBuf, #[arg(long, default_value = "config/default.toml")] pub config: std::path::PathBuf, #[arg(long, value_enum)] pub model: Option<Model>, #[arg(long, default_value = "out/sim")] pub out: std::path::PathBuf }`
- `src/sim/mod.rs`: `pub fn run_cli(args: &crate::cli::SimArgs) -> anyhow::Result<()>`（T001 は「未実装」のエラーを返す仮実装、T005 が実装）
- コマンド: `tacitype sim [--corpus out/prep/corpus.jsonl] [--config config/default.toml] [--model xsmall|small] [--out out/sim]`。`--model` は設定ファイルの `model` を上書きする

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

- 【整列と正誤（T004 が `src/align.rs` で定義）】
- `src/align.rs`: `pub fn nfc(s: &str) -> String`、`pub fn surface_eq(a: &str, b: &str) -> bool`（両方を NFC に正規化したあとのコードポイント完全一致。大文字小文字・全角半角を同一視しない）
- `src/align.rs`: `#[derive(Clone, Debug, PartialEq, Eq)] pub struct Span { pub start: usize, pub end: usize, pub surface: String }`
- `src/align.rs`: `#[derive(Clone, Debug, PartialEq, Eq)] pub struct Group { pub gold: std::ops::Range<usize>, pub output: std::ops::Range<usize>, pub correct: bool }`
- `src/align.rs`: `pub fn align(gold: &[Span], output: &[Span]) -> Vec<Group>`。`gold` と `output` は同じ読みを左から隙間なく覆う区間の列。`Group.gold`・`Group.output` はそれぞれの添字の範囲。両端の区切りが一致する最小のまとまりを左から順に作り、まとまりの表記の連結どうしが `surface_eq` なら `correct`

- 【設定ファイル（T004 が `config/default.toml` で定義、T005 が読む）】
- `config/default.toml` のキーと型（値は T004 が確定する。下の値は暫定）:

```toml
model = "xsmall"              # "xsmall" | "small"

[decision]
threshold_nats = 3.0          # 確信の閾値（nats、f64）
strong_nats = 1.39            # 同音語保留の「有力」線引き（nats、f64）
hold = 3                      # 保留数（整数 1..=3）
right_context = 3             # 決定に使う右の文脈（整数 0..=3）
comma = "plain"               # 読点の扱い "plain"（特別扱いなし）| "period"（句点と同じ）

[conditions]
homophones = true             # 有力な同音語が複数
reselected = true             # 過去に選び直した読み
disagreement = true           # 下書きと zenz の食い違い
unknown_word = true           # 未知語らしい読み

[candidates]
nbest = 10
segment_k = 5

[learn]
instant_min_count = 2         # 即決定語になる最少の決定回数

[provenance]                  # 文字列→文字列。少なくとも threshold_nats と strong_nats の出典
threshold_nats = "<出典>"
strong_nats = "<出典>"
```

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

- 【sim の出力（T005 が定義）】
- `tacitype sim` は `--out`（既定 `out/sim`）に次を書く: `log.jsonl`（`SegmentRecord` を1行1件、入力順）、`gold.jsonl`（`GoldRecord` を1行1件、入力順）、`steps.jsonl`（`StepRecord` を1行1件）、`run.json`（`{"config": <SimConfig>, "model": "<xsmall|small>", "cpu": <CpuInfo>, "sentences": <件数>, "steps": <件数>}`）

## Intent coverage

- SC5

## Acceptance criteria

1. (SC5) `sim::run` と `tacitype sim` が決定と切り離しの規則を実装し、設定ファイル（Interface contract「設定ファイル」）で、確信の閾値、「有力」線引き、保留数（1・2・3）、読点の扱い（`plain`／`period`）、保留条件4種の個別の ON/OFF、決定に使う右の文脈（0〜3）、モデル（xsmall／small）を切り替えられる。範囲外の値はエラーになる。
2. `tests/sim_rules.rs`（模擬の判定器）が、決定済みの表記が自動で変わらないこと（返り値が違えばエラー）、未決定の文節が文字数や文節数を理由に流れないこと（長い入力でも句点類か段落末まで流れない）、未決定の文節より右の決定済み文節が一緒に待つこと、改行（段落の変わり目）で全部流れて次の段落の左文脈が空になること、保留条件4種と閾値・右の文脈がそれぞれ効き、OFF にすると効かないことを確かめる。
3. (E10) `tests/sim_rules.rs` が、保留数 N（1・2・3 のそれぞれ）のとき、決定済みの文節が、いまの表記になってから後ろに N 文節目が入力された時点で流れ、N−1 文節目では流れないこと、再評価で表記が変わった文節は数え直されることを確かめる。
4. (E12) `tests/sim_rules.rs` が、句点類「。．？！?!」のそれぞれで保留がすべて決定され、流れるのは次の文節入力時であること、段落末で次の入力がなければその時点で強制的に流れることを確かめる。読点は `plain` で特別扱いされず、`period` で句点と同じに扱われることも確かめる。
5. 文節ごとのログ（`SegmentRecord`）が、決定した時点、流れた時点、表記の変遷（`history`）、候補、正誤、強制の理由、保留の理由を持ち、`GoldRecord` が正解文節ごとの正誤・強制・区切り・候補の有無・延長・猶予中の検出を持つ。強制で流れた文節は `forced == true`。
6. `LearnedSets` の危険語が選び直した読みの初期集合として効き、即決定語が閾値と同音語の保留を免除し、食い違い・未知語・選び直しの保留は残ることを `tests/sim_rules.rs` で確かめる。
7. `tests/sim_cli.rs` が実モデル（xsmall）で `tacitype prep samples` → `tacitype sim` を実行し、Interface contract「sim の出力」の4ファイルができ、`log.jsonl` の決定済みの文節の表記が `history` の決定以降で変わっていないことを確かめる。

## Verify

```bash
nix develop -c bash -euo pipefail -c 'test -f tests/sim_cli.rs && test -f tests/sim_rules.rs && scripts/fetch-assets.sh && cargo test --locked --release --test sim_rules && cargo test --locked --release --test sim_cli -- --include-ignored --test-threads=1'
```

Heavy: yes

## Log

- 2026-11-27 — created by planner
- 2026-11-27 — build_T005: implemented `src/sim/config.rs` (SimConfig/Decision/Conditions/Candidates/Learn/Comma, `load` with range checks, `engine_options`) and `src/sim/mod.rs` (`run`, records, `run_cli`, `write_outputs` → log.jsonl/gold.jsonl/steps.jsonl/run.json). Interpretations within the contract: the preedit never spans sentences (a sentence that ends without a period but is followed by a same-paragraph sentence is treated as ending with a period; prep only splits at periods or line ends); a paragraph end after a period keeps `force_reason = period`, otherwise `paragraph_end`; segments forcibly flushed while pending keep `decided_step = None`; the reselected set grows at sentence end with the readings of every wrong flushed segment; `extended` is set when a span is still pending `hold` steps after it appeared; hold reasons are the union over steps in enum order. Tests: `tests/sim_rules.rs` (22, mock judge), `tests/sim_cli.rs` (1, ignored, real xsmall). Verify (exact command, scratch clone at base 1bcd61d + this patch committed, shared target dir): exit 0 — sim_rules 22 passed; sim_cli 1 passed (5.5 s). Sample run: 480 gold bunsetsu, 87 early-flushed, 2 of them wrong.
- 2026-11-27 — orchestrator Verify (sidecar gsd-path-verify/task-t005-verify): pass, exit 0; output tail:
  ```
     Compiling once_cell v1.21.4
     Compiling thiserror-impl v1.0.69
     Compiling serde_derive v1.0.229
     Compiling clap_derive v4.6.9
     Compiling tempfile v3.27.0
     Compiling fancy-regex v0.13.0
     Compiling regex v1.13.2
     Compiling clap v4.6.10
     Compiling sweet-zenz v0.8.6 (https://github.com/frost-1256/sweet-ime?rev=aff073b69154d25b11965e54181141508e1abb9c#aff073b6)
     Compiling toml_datetime v0.6.11
     Compiling serde_spanned v0.6.9
     Compiling sudachi v0.7.0 (https://github.com/WorksApplications/sudachi.rs?rev=5de0410b6edfd428fc510cc9763440772e9619d5#5de0410b)
     Compiling toml_edit v0.22.27
     Compiling toml v0.8.23
     Compiling tacitype v0.1.0 (/home/yuta/.gsd-path/projects/1719c2968710601b9e013834aaf2216c0c27abe9393f5301beb646442c9b76fc/ae10e25e4ed41fe127c530146e132205b9203af343b38938fa42c431407ac861/verify/task-t005-verify)
      Finished `release` profile [optimized] target(s) in 12.19s
       Running tests/sim_rules.rs (target/release/deps/sim_rules-63f572cad039a699)
     Compiling tacitype v0.1.0 (/home/yuta/.gsd-path/projects/1719c2968710601b9e013834aaf2216c0c27abe9393f5301beb646442c9b76fc/ae10e25e4ed41fe127c530146e132205b9203af343b38938fa42c431407ac861/verify/task-t005-verify)
      Finished `release` profile [optimized] target(s) in 1.03s
       Running tests/sim_cli.rs (target/release/deps/sim_cli-c056c9ef179861f1)
  ```
- 2026-11-27 — orchestrator regression Verify of T001 (sidecar gsd-path-verify/task-t005-verify): pass, exit 0; output tail:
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
  fetch-assets: assets ready in /home/yuta/.gsd-path/projects/1719c2968710601b9e013834aaf2216c0c27abe9393f5301beb646442c9b76fc/ae10e25e4ed41fe127c530146e132205b9203af343b38938fa42c431407ac861/verify/task-t005-verify/assets (cache: /home/yuta/.cache/tacitype)
     Compiling bitflags v2.13.2
     Compiling sudachi v0.7.0 (https://github.com/WorksApplications/sudachi.rs?rev=5de0410b6edfd428fc510cc9763440772e9619d5#5de0410b)
     Compiling tacitype v0.1.0 (/home/yuta/.gsd-path/projects/1719c2968710601b9e013834aaf2216c0c27abe9393f5301beb646442c9b76fc/ae10e25e4ed41fe127c530146e132205b9203af343b38938fa42c431407ac861/verify/task-t005-verify)
      Finished `release` profile [optimized] target(s) in 4.52s
     Compiling tacitype v0.1.0 (/home/yuta/.gsd-path/projects/1719c2968710601b9e013834aaf2216c0c27abe9393f5301beb646442c9b76fc/ae10e25e4ed41fe127c530146e132205b9203af343b38938fa42c431407ac861/verify/task-t005-verify)
      Finished `release` profile [optimized] target(s) in 0.29s
       Running tests/bench_ratio.rs (target/release/deps/bench_ratio-b53072f23ec6cbc0)
      Finished `release` profile [optimized] target(s) in 0.03s
       Running `target/release/tacitype bench --out out/bench/bench.csv --fail-on-slow`
  ```
