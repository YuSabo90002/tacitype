---
id: T001
title: devShell・依存・資産取得・CLI の骨組みと速度計測を作る
wave: 1
deps: []
status: pending
agent: null
base: null
worktree: null
task_branch: null
files:
  - flake.nix
  - flake.lock
  - Cargo.toml
  - Cargo.lock
  - .gitignore
  - src/main.rs
  - src/lib.rs
  - src/cli.rs
  - src/assets.rs
  - src/bench.rs
  - src/corpus/mod.rs
  - src/engine/mod.rs
  - src/align.rs
  - src/sim/mod.rs
  - src/eval/mod.rs
  - src/learn/mod.rs
  - scripts/fetch-assets.sh
  - data/bench-readings.txt
  - tests/bench_ratio.rs
---

# T001 — devShell・依存・資産取得・CLI の骨組みと速度計測を作る

## Context

リポジトリは README.md だけの greenfield。この作業で Rust の単一クレート `tacitype`（edition 2024、lib＋bin）と flake.nix の devShell を作り、sweet-ime（https://github.com/frost-1256/sweet-ime）の `sweet-engine`・`sweet-zenz` を commit `aff073b69154d25b11965e54181141508e1abb9c`（v0.8.6）の Git 依存にする（SYNTHESIS § Settled、§ Rust ツールチェーンとクレート構成）。sweet-ime は edition 2024 と let-chains を使うので rustc 1.88 以上が要る。資産の取得は Rust に通信を入れずシェルスクリプトで行う（SYNTHESIS § 依存・資産の取得と固定）：Mozc は `1527a4cd1217cec4611cd4bc8d46f8c66ea79e6a` の `src/data/dictionary_oss` だけを sparse で、SudachiDict raw lexicons は `20261015`（`https://sudachi.s3.ap-northeast-1.amazonaws.com/sudachidict-raw/v1/20261015/{small,core,notcore}_lex.zip`、sha256 は sweet-ime リポジトリの nix/package.nix と scripts/fetch-sudachidict.ps1 にある値）、sudachi.rs の解析用辞書は `https://d2ej7fkh96fzlu.cloudfront.net/sudachidict/v1/sudachi-dictionary-20261015-core.zip`、zenz v3.1 は `https://huggingface.co/Miwa-Keita/zenz-v3.1-xsmall/resolve/a728931c8b4867a53ca33d1ff3fe7360b0f15cd5/` と `https://huggingface.co/Miwa-Keita/zenz-v3.1-small/resolve/344612e331bf3ba752a9bfef6633c93c6b933ebb/` から `config.json`・`vocab.json`・`merges.txt`・`model.safetensors`。`sweet-dictc` は `cargo install --git https://github.com/frost-1256/sweet-ime --rev aff073b69154d25b11965e54181141508e1abb9c sweet-dictc --root <キャッシュ内>` で入れ、`sweet-dictc <dictionary_oss dir> <out.dict> <sudachidict dir>` で `system.dict` を作る。速度計測（SC2）は SYNTHESIS § SC2 速度計測の設計 のとおり：固定の計測用読み（自作、互いに異なる 20 件以上）、左文脈は空、候補は各読みの `Converter::convert(reading, &[], 5)` の表記 5 件、読みを毎回変えて `Zenz::score` を1回、これを 3 周以上して平均と p95（nearest-rank）。比は「計測平均 / README 平均値」（xsmall 3.4ms、small 12.4ms）。INTENT の裁定により、比が 2 倍以上なら build は次の作業の前に止めて報告する（E2）。

## Approach

- flake.nix は nixpkgs を固定（flake.lock をコミット）し、devShell に rustc・cargo（1.88 以上）、clippy、rustfmt、curl、git、unzip、coreutils（sha256sum）を入れる。shellHook で `rustc --version` を確かめ、1.88 未満なら止める。固定した nixpkgs の rustc が 1.88 未満なら rust-overlay を固定して入れ、その旨を Log に書く。
- Cargo.toml は後の作業が Cargo.toml に触らずに済むよう、この時点で依存をそろえる：`sweet-engine`・`sweet-zenz`（`git = "https://github.com/frost-1256/sweet-ime"`, `rev` は40桁）、`sudachi = { git = "https://github.com/WorksApplications/sudachi.rs", rev = "5de0410b6edfd428fc510cc9763440772e9619d5" }`、`plotters = { version = "=0.3.7", default-features = false, features = ["svg_backend", "line_series", "point_series"] }`、`clap`（derive）、`serde`（derive）、`serde_json`、`toml`、`unicode-normalization`、`anyhow`。dev-dependencies に `tempfile`。HTTP クライアントやソケットのクレートは入れない。Cargo.lock をコミットし、Verify は `--locked` で動かす。
- `src/lib.rs` は `pub mod assets; pub mod bench; pub mod cli; pub mod corpus; pub mod engine; pub mod align; pub mod sim; pub mod eval; pub mod learn;` を宣言する。`corpus`・`sim`・`eval`・`learn` は Interface contract の `run_cli` を「未実装」のエラーで返す仮実装、`engine`・`align` は空のモジュールでよい（後の作業が中身を置き換える）。
- `scripts/fetch-assets.sh` は `set -euo pipefail`。取得物はキャッシュ（`${TACITYPE_CACHE:-${XDG_CACHE_HOME:-$HOME/.cache}/tacitype}`）に置き、一時ファイルに落として sha256 を照合してから rename する。`assets/` にはキャッシュへのシンボリックリンクかコピーを置く。`system.dict` はピン（Mozc rev・SudachiDict 版・sweet-ime rev）を名前に含むキャッシュの場所に1回だけ作る。モデルの完全な sha256 は HF の LFS メタデータ（`https://huggingface.co/api/models/<repo>/tree/<commit>` など）から取ってスクリプトに書く。解析用辞書 zip と小さい JSON・テキスト類で上流が値を出していないものは、取得して計算した値をスクリプトに固定し、その出典をコメントに残す。上流の `get-zenz.sh`（`resolve/main`、固定なし）は使わない。
- `.gitignore` は `/target`、`/assets`、`/out` を末尾のスラッシュなしで書く（`assets` がシンボリックリンクでも効くように）。
- `bench` は `Dictionary::open`、`Converter::new` のあと `configure(false, false)` と `set_english_words(false, false)`、`Zenz::load`（HF ディレクトリ）、`Zenz::prompt(読み, "")`、`Zenz::score` だけを使う。`Session`・`convert_best`・`with_reranker` は使わない。モデルの読み込み時間は計測から除いて別に表示する。補助として `convert`＋`score` 1回の合計時間、最大値、`is_x86_feature_detected!` による AVX2/FMA、`available_parallelism`、CPU 名（`/proc/cpuinfo` を読む。外部コマンドは起動しない）を表示・記録する。比 ≥ 2.0 のモデルは `警告:` で始まる目立つ行で出す。sweet-zenz の推論プールは `RAYON_NUM_THREADS` が効かないので、スレッド数は記録するだけにする。
- 比の判定と p95 は純粋な関数にして `tests/bench_ratio.rs` で境界を確かめる（関数名は自由。`pub` にしてテストから呼ぶ）。
- E2 の停止：この機械で比が 2.0 以上になったら、それはコードの欠陥ではない。計測の形を変えて通そうとせず、計測値を Log に書き、`NEEDS-ORCHESTRATOR: 速度が README 値の 2 倍以上（E2）。build を止めてユーザーに報告するか — readings: 停止して報告` で止まる。
- `src/cli.rs` に `#[derive(clap::Parser)] pub struct Cli` と `#[derive(clap::Subcommand)] pub enum Command { Bench(BenchArgs), Prep(PrepArgs), Sim(SimArgs), Eval(EvalArgs), Learn(LearnArgs) }` を置き、`src/main.rs` は各値を Interface contract の各 `run_cli` に渡す。`Err` なら非 0 で終わる。後の作業は `src/cli.rs`・`src/main.rs` に触らない。
- 新しいファイルは `git add` してから `nix develop` する（flake は追跡されたファイルしか見ない）。

## Interface contract

- 【資産・モデル・CPU 情報（T001 が `src/assets.rs`・`src/bench.rs` で定義）】
- `src/assets.rs`: `#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize, clap::ValueEnum)] #[serde(rename_all = "lowercase")] pub enum Model { Xsmall, Small }`
- `src/assets.rs`: `impl Model { pub fn name(self) -> &'static str; pub fn readme_mean_ms(self) -> f64; }`（`name` は `"xsmall"`／`"small"`、`readme_mean_ms` は 3.4／12.4）
- `src/assets.rs`: `#[derive(Clone, Debug)] pub struct Assets { pub root: std::path::PathBuf }`
- `src/assets.rs`: `impl Assets { pub fn locate() -> anyhow::Result<Assets>; pub fn system_dict(&self) -> std::path::PathBuf; pub fn zenz_dir(&self, m: Model) -> std::path::PathBuf; pub fn sudachi_dict(&self) -> std::path::PathBuf; }`。`locate` は環境変数 `TACITYPE_ASSETS`、なければカレントディレクトリの `assets`、なければ `env!("CARGO_MANIFEST_DIR")` の下の `assets` の順に探し、`system.dict` がなければ `scripts/fetch-assets.sh` の実行を案内するエラーを返す。パスは `<root>/system.dict`、`<root>/zenz-v3.1-xsmall`・`<root>/zenz-v3.1-small`（`config.json`・`vocab.json`・`merges.txt`・`model.safetensors` を持つ HF ディレクトリ）、`<root>/sudachi/system_core.dic`
- `src/bench.rs`: `#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)] pub struct CpuInfo { pub cpu: String, pub avx2: bool, pub fma: bool, pub threads: usize }`、`impl CpuInfo { pub fn detect() -> CpuInfo }`（`threads` は `std::thread::available_parallelism`）

- 【取得手順（T001 が `scripts/fetch-assets.sh` で定義）】
- `scripts/fetch-assets.sh`（引数なし、devShell の中で実行）: キャッシュ `${TACITYPE_CACHE:-${XDG_CACHE_HOME:-$HOME/.cache}/tacitype}` に取得して sha256 を照合し、リポジトリの `assets/` の下に system.dict、zenz-v3.1-xsmall と zenz-v3.1-small（HF ディレクトリ）、sudachi/system_core.dic を用意する（パスは Interface contract「資産・モデル・CPU 情報」の `Assets` のとおり）。何度実行しても同じ結果になり、2回目以降は取得しない。照合に失敗したら非 0 で終わり、途中のファイルを残さない

- 【bench コマンド（T001 が定義）】
- `src/cli.rs`: `#[derive(clap::Args, Debug)] pub struct BenchArgs { #[arg(long = "model", value_enum)] pub models: Vec<Model>, #[arg(long, default_value_t = 3)] pub laps: usize, #[arg(long, default_value = "out/bench/bench.csv")] pub out: std::path::PathBuf, #[arg(long)] pub fail_on_slow: bool }`（`models` が空なら xsmall と small の両方）
- `src/bench.rs`: `pub fn run_cli(args: &crate::cli::BenchArgs) -> anyhow::Result<()>`
- コマンド: `tacitype bench [--model xsmall|small]... [--laps 3] [--out out/bench/bench.csv] [--fail-on-slow]`。比（計測平均 / README 値）が 2.0 以上のモデルがあり、`--fail-on-slow` が付いていれば終了コード 3

- 【prep コマンド（T001 が引数を定義、T002 が実装）】
- `src/cli.rs`: `#[derive(clap::Args, Debug)] pub struct PrepArgs { #[arg(required = true)] pub inputs: Vec<std::path::PathBuf>, #[arg(long, default_value = "out/prep/corpus.jsonl")] pub out: std::path::PathBuf, #[arg(long, default_value = "config/romaji.tsv")] pub romaji: std::path::PathBuf }`
- `src/corpus/mod.rs`: `pub fn run_cli(args: &crate::cli::PrepArgs) -> anyhow::Result<()>`（T001 は「未実装」のエラーを返す仮実装、T002 が実装）
- コマンド: `tacitype prep <INPUT>... [--out out/prep/corpus.jsonl] [--romaji config/romaji.tsv]`。`<INPUT>` はファイルかディレクトリで、リポジトリ外のパスでよい

- 【sim コマンド（T001 が引数を定義、T005 が実装）】
- `src/cli.rs`: `#[derive(clap::Args, Debug)] pub struct SimArgs { #[arg(long, default_value = "out/prep/corpus.jsonl")] pub corpus: std::path::PathBuf, #[arg(long, default_value = "config/default.toml")] pub config: std::path::PathBuf, #[arg(long, value_enum)] pub model: Option<Model>, #[arg(long, default_value = "out/sim")] pub out: std::path::PathBuf }`
- `src/sim/mod.rs`: `pub fn run_cli(args: &crate::cli::SimArgs) -> anyhow::Result<()>`（T001 は「未実装」のエラーを返す仮実装、T005 が実装）
- コマンド: `tacitype sim [--corpus out/prep/corpus.jsonl] [--config config/default.toml] [--model xsmall|small] [--out out/sim]`。`--model` は設定ファイルの `model` を上書きする

- 【eval コマンド（T001 が引数を定義、T006・T007 が実装）】
- `src/cli.rs`: `#[derive(clap::Args, Debug)] pub struct EvalArgs { #[arg(long, default_value = "out/prep/corpus.jsonl")] pub corpus: std::path::PathBuf, #[arg(long, default_value = "config/default.toml")] pub config: std::path::PathBuf, #[arg(long, value_enum)] pub model: Option<Model>, #[arg(long, default_value = "out/eval")] pub out: std::path::PathBuf }`
- `src/eval/mod.rs`: `pub fn run_cli(args: &crate::cli::EvalArgs) -> anyhow::Result<()>`（T001 は「未実装」のエラーを返す仮実装、T006 が実装、T007 が比較とグラフを足す）
- コマンド: `tacitype eval [--corpus out/prep/corpus.jsonl] [--config config/default.toml] [--model xsmall|small] [--out out/eval]`。要約ファイル `corpus::summary_path(corpus)` がなければ非 0

- 【learn コマンド（T001 が引数を定義、T008 が実装）】
- `src/cli.rs`: `#[derive(clap::Args, Debug)] pub struct LearnArgs { #[arg(long, default_value = "out/prep/corpus.jsonl")] pub corpus: std::path::PathBuf, #[arg(long, default_value = "config/default.toml")] pub config: std::path::PathBuf, #[arg(long, value_enum)] pub model: Option<Model>, #[arg(long, default_value = "out/learn")] pub out: std::path::PathBuf }`
- `src/learn/mod.rs`: `pub fn run_cli(args: &crate::cli::LearnArgs) -> anyhow::Result<()>`（T001 は「未実装」のエラーを返す仮実装、T008 が実装）
- コマンド: `tacitype learn [--corpus out/prep/corpus.jsonl] [--config config/default.toml] [--model xsmall|small] [--out out/learn]`

## Intent coverage

- SC1
- SC2

## Acceptance criteria

1. (SC1) `nix develop` の devShell で rustc 1.88 以上が使え（shellHook が版を確かめ、未満なら止まる）、`cargo build --locked --release` が通る。Cargo.toml の `sweet-engine`・`sweet-zenz` は `git = "https://github.com/frost-1256/sweet-ime"`、`rev = "aff073b69154d25b11965e54181141508e1abb9c"` の Git 依存で、Cargo.lock がコミットされている。
2. (SC1) `scripts/fetch-assets.sh` が、`sweet-dictc`（同じ rev）で Mozc `1527a4cd1217cec4611cd4bc8d46f8c66ea79e6a` の `dictionary_oss` と SudachiDict `20261015`（small・core・notcore）から `assets/system.dict` を作り、zenz v3.1 xsmall・small の HF ディレクトリ（4 ファイル、上記の commit に固定）と `assets/sudachi/system_core.dic` を用意する。すべての取得物を sha256 で照合し、不一致なら非 0 で終わって途中のファイルを残さない。2回目の実行は取得せずに 0 で終わる。
3. `.gitignore` が `target`・`assets`・`out` を対象にし、取得・ビルド・bench の実行後に `git status --porcelain` の出力が空である。
4. (SC2) `tacitype bench` が xsmall と small それぞれについて、`Zenz::score` 1回の時間の平均・p95（nearest-rank）・最大、`convert`＋`score` の平均、読み込み時間（計測外）、README 値、比（計測平均 / README 値）、AVX2/FMA の有無、スレッド数、CPU 名を表示し、同じ内容を `--out`（既定 `out/bench/bench.csv`）に CSV で記録する。比が 2.0 以上のモデルは `警告:` で始まる行で目立つように表示し、`--fail-on-slow` のときは終了コード 3 で終わる。
5. (E2) `tests/bench_ratio.rs` が、比 = 計測平均 / README 値であること、比がちょうど 2.0 で警告あり、2.0 未満（例 1.999）で警告なし、2.0 超（例 2.001）で警告ありを確かめる。p95 の nearest-rank の計算も確かめる。
6. 計測用の読みは `data/bench-readings.txt` に自作のひらがなの読みが互いに異なる 20 件以上あり、候補は各読みの `convert(reading, &[], 5)`、左文脈は空、3 周以上で計測する。
7. `tacitype --help` に bench・prep・sim・eval・learn が出て、各サブコマンドの引数が Interface contract のとおりである。prep・sim・eval・learn は「未実装」のエラーで非 0 を返す。
8. Rust のコード（`src/`）に `std::net`・HTTP クライアント・外部コマンドの起動がない。`*.rs`・`Cargo.toml` に `ZenzReranker` の語がない。

## Verify

```bash
nix develop -c bash -euo pipefail -c 'test -f tests/bench_ratio.rs && scripts/fetch-assets.sh && scripts/fetch-assets.sh && cargo build --locked --release && cargo test --locked --release --test bench_ratio && o=out/bench && cargo run --locked --release -- bench --out "$o/bench.csv" --fail-on-slow && test -s "$o/bench.csv" && a=assets && test -s "$a/system.dict" && test -s "$a/zenz-v3.1-small/model.safetensors" && test -z "$(git status --porcelain)"'
```

Heavy: yes

## Log

- 2026-11-27 — created by planner
