---
id: T004
title: サンプルで確信度の分布と絞り込みの効き方を測り、閾値の既定値を確定する
wave: 1
deps: [T001, T002, T003]
status: done
agent: build_T004
base: ea17586b1137c822abfbdf0c0ff26e77929f9bb6
worktree: null
task_branch: null
files:
  - src/align.rs
  - examples/calibrate.rs
  - config/default.toml
  - docs/calibration.md
  - tests/align.rs
  - tests/default_config.rs
---

# T004 — サンプルで確信度の分布と絞り込みの効き方を測り、閾値の既定値を確定する

## Context

wave 1 の測定の作業。SYNTHESIS の User rulings（2026-11-27）により、確信の閾値は暫定 3.0 nats、「有力」線引きは暫定 1.39 nats（= ln 4）で計画し、wave 1 でサンプルの `margin_i` の分布（正解の場合と誤りの場合）を測って既定値を確定し、設定に出典を残す。確定した値は `config/default.toml` に書き、T005 以降がこれを読む。SYNTHESIS § Still unknown の wave-1 spike 項目もここで測る：表記の絞り込み後に残る候補の数と置き換えの経路を使う頻度、右の文脈で切り詰めた読みでの EOS 項の偏り、small で左文脈が 40 文字に達してキャッシュが外れたときの再評価 p95（目安 50ms 未満。超えたら xsmall を主設定にして報告に載せる）、未知語の判定（`Dictionary::lookup`）が働くか、正解文節とエンジンの区切りの一致率。正解との対応づけ（SYNTHESIS § シミュレーターの文節単位と正解との対応づけ）は `src/align.rs` に置き、T005 のシミュレーターも使う：エンジンの区切りが正解の区切りと両端で一致する最小のまとまりを作り、表記の連結が NFC で一致すれば、まとまり内の正解文節をすべて正しいとする。

## Approach

- `examples/calibrate.rs` は `cargo run --release --example calibrate -- <INPUT>... --out <DIR>` で動き、`corpus::prepare` でサンプルを読み、`Engine` で各文を正解文節1つずつ打っていく形（読みの接頭部を順に伸ばす。同じ段落の前の文の表記を左文脈にする）で判定し、右の文脈 0〜3 ごとに各文節の `margin`・`agree`・`homophone_gap`・`unknown` と、`align` による正誤を CSV（`margins.csv` ほか）に書く。決定済みの区間を固定した再判定で、絞り込み後に残る候補の数と置き換えの経路の頻度も測る。small で 40 文字以上の左文脈を与えたときの `elapsed` の p95 も測る。出力先は `out/calibration/`（.gitignore 対象）。
- 既定値の決め方：閾値は 0〜8 nats の 0.5 刻み、「有力」線引きは 0.5〜3.0 nats の 0.25 刻み（1.39 を含む）の中から選ぶ。誤確定のコストが高いので保留寄りに置く（INTENT の設計メモ「閾値は大きく保留寄り」）。サンプルの量では決めきれないなら暫定値を残してよいが、その場合も「測定して据え置いた」ことと理由を出典に書く。
- `docs/calibration.md` は数値だけを書き、コーパスの本文の断片を載せない。測定日、モデル、CPU 情報（`CpuInfo`）、サンプルの文数と文節数、正解と誤りの `margin` の分布（分位点）、右の文脈ごとの差（EOS の偏り）、切り詰め側で区間が一致しなかった頻度、絞り込み後の残り候補数と置き換えの頻度、未知語・同音語の判定の働き、区切りの一致率、small の p95 と 50ms の比較、選んだ既定値とその理由を書く。
- `config/default.toml` の形は Interface contract「設定ファイル」のとおり。`[provenance]` の `threshold_nats`・`strong_nats` は、`docs/calibration.md` を指し、測定か暫定かがわかる文字列にする。hold と right_context の既定は設計メモの 3、comma は `plain`、model は small の p95 が 50ms 以上なら `xsmall`。
- 絞り込みが成り立たない（例：決定済みの区間を固定すると置き換えの経路がほとんどになり、表記が崩れる）か、`margin` が正誤を分けない（例：ほとんど無限大）なら、それは計画を崩す結果。Log に数値を書き、`NEEDS-ORCHESTRATOR: 表記の絞り込み／確信度の定義が成り立たない — readings: sweet-ime のフォークをユーザーに諮る | 確信度の定義を見直す` で止まる。
- `tests/default_config.rs` は、まだ `SimConfig` がないので `toml::Value` として `config/default.toml` を読み、キー・型・範囲と provenance を確かめる。

## Interface contract

- 【資産・モデル・CPU 情報（T001 が `src/assets.rs`・`src/bench.rs` で定義）】
- `src/assets.rs`: `#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize, clap::ValueEnum)] #[serde(rename_all = "lowercase")] pub enum Model { Xsmall, Small }`
- `src/assets.rs`: `impl Model { pub fn name(self) -> &'static str; pub fn readme_mean_ms(self) -> f64; }`（`name` は `"xsmall"`／`"small"`、`readme_mean_ms` は 3.4／12.4）
- `src/assets.rs`: `#[derive(Clone, Debug)] pub struct Assets { pub root: std::path::PathBuf }`
- `src/assets.rs`: `impl Assets { pub fn locate() -> anyhow::Result<Assets>; pub fn system_dict(&self) -> std::path::PathBuf; pub fn zenz_dir(&self, m: Model) -> std::path::PathBuf; pub fn sudachi_dict(&self) -> std::path::PathBuf; }`。`locate` は環境変数 `TACITYPE_ASSETS`、なければカレントディレクトリの `assets`、なければ `env!("CARGO_MANIFEST_DIR")` の下の `assets` の順に探し、`system.dict` がなければ `scripts/fetch-assets.sh` の実行を案内するエラーを返す。パスは `<root>/system.dict`、`<root>/zenz-v3.1-xsmall`・`<root>/zenz-v3.1-small`（`config.json`・`vocab.json`・`merges.txt`・`model.safetensors` を持つ HF ディレクトリ）、`<root>/sudachi/system_core.dic`
- `src/bench.rs`: `#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)] pub struct CpuInfo { pub cpu: String, pub avx2: bool, pub fma: bool, pub threads: usize }`、`impl CpuInfo { pub fn detect() -> CpuInfo }`（`threads` は `std::thread::available_parallelism`）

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

## Intent coverage

- None

## Acceptance criteria

1. `src/align.rs` が Interface contract「整列と正誤」を満たす。`tests/align.rs` が、NFC 正規化の前後で同じ表記が一致すること、全角と半角・大文字と小文字が一致しないこと、区切りがずれたときに両端が一致する最小のまとまりになること、連結した表記で正誤を決めることを確かめる。
2. `cargo run --release --example calibrate -- samples --out out/calibration` が通り、`out/calibration/margins.csv`（文節ごとの `margin`・`agree`・`homophone_gap`・`unknown`・右の文脈・正誤）と、絞り込み・置き換え・small の時間の測定結果を書く。
3. `docs/calibration.md` が、正解と誤りの `margin` の分布、右の文脈ごとの差、絞り込み後の残り候補数と置き換えの頻度、small の再評価 p95 と 50ms の比較、区切りの一致率、未知語と同音語の判定の働き、選んだ既定値と理由を、数値だけで（本文の断片なしで）記録している。
4. `config/default.toml` が Interface contract「設定ファイル」の全キーを持ち、`threshold_nats` は 0〜8 の 0.5 刻み、`strong_nats` は 0.5〜3.0 の 0.25 刻みまたは 1.39、`[provenance]` の `threshold_nats`・`strong_nats` が `docs/calibration.md` を指す。`tests/default_config.rs` がこれを確かめる。
5. 表記の絞り込みと確信度の定義が成り立つかの判断が `docs/calibration.md` に書かれ、成り立たない場合は NEEDS-ORCHESTRATOR で止まっている。

## Verify

```bash
nix develop -c bash -euo pipefail -c 'test -f tests/align.rs && test -f tests/default_config.rs && scripts/fetch-assets.sh && cargo test --locked --release --test align --test default_config && cargo run --locked --release --example calibrate -- samples --out out/calibration && o=out/calibration && test -s "$o/margins.csv" && test -s docs/calibration.md && grep -q "docs/calibration.md" config/default.toml'
```

Heavy: yes

## Log

- 2026-11-27 — created by planner
- 2026-11-27 — build_T004: implemented src/align.rs (nfc, surface_eq, Span, Group, align), tests/align.rs (7 tests), examples/calibrate.rs (margins/filtering/timing CSV + summary.json; `--show-wrong` prints to stderr only), config/default.toml (all contract keys + provenance), tests/default_config.rs (4 tests), docs/calibration.md (numbers only).
- 2026-11-27 — build_T004 measured (samples, 90 sentences / 480 gold bunsetsu, xsmall, Ryzen 7 9800X3D AVX2+FMA 16 threads): r=3 calibration set (agree) margin p50 correct 5.83 vs wrong 2.00, AUC 0.817, no infinite wrong margins for r>=1 (r=0: 10/25 wrong infinite, AUC 0.641); t=3.0 decides 0.755 with 3/185 wrong; wrong rate stays ~1-2% (r=3) / ~2-3% (r=1..3) over t=0..8, residual wrongs are notation variants. Filtering: 135 judgments with decided spans, surviving candidates min 3 / p50 8, fallback 0/135, decided-surface violations 0. Truncated-top span missing <= 0.71%. Unknown flagged 48/7064 rows. Alignment at sentence end: 1:1 0.429, boundary recall 0.772, group-correct 0.929. Timing (40-char window, cache miss): xsmall p95 20.19 ms, small p95 70.33 ms (rerun 73.06) >= 50 ms -> model xsmall. Defaults: threshold 3.0 and strong 1.39 measured and kept (reasons in docs/calibration.md). Verdict: filtering and margin definition hold; no NEEDS-ORCHESTRATOR.
- 2026-11-27 — build_T004 Verify (exact command, scratch clone at base + patch committed): exit 0; align 7/7, default_config 4/4, calibrate wrote margins.csv; non-time outputs byte-identical to the primary run.
- 2026-11-27 — orchestrator Verify (sidecar gsd-path-verify/task-t004-verify): pass, exit 0; output tail:
  ```
    margins: sentence 30/90
    margins: sentence 40/90
    margins: sentence 50/90
    margins: sentence 60/90
    margins: sentence 70/90
    margins: sentence 80/90
  calibrate: filtering (xsmall, r = 3, decided spans fixed)
    filtering: sentence 0/90
    filtering: sentence 10/90
    filtering: sentence 20/90
    filtering: sentence 30/90
    filtering: sentence 40/90
    filtering: sentence 50/90
    filtering: sentence 60/90
    filtering: sentence 70/90
    filtering: sentence 80/90
  calibrate: timing (xsmall and small, left context >= 40 chars)
    timing xsmall: n=467 mean=11.70ms p95=20.97ms
    timing small: n=467 mean=43.84ms p95=72.44ms
  calibrate: wrote out/calibration/summary.json
  ```
