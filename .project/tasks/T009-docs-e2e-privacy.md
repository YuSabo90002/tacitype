---
id: T009
title: README・ライセンス・不足機能の報告と、サンプルの一続き実行・秘匿と通信の検査をまとめる
wave: 3
deps: [T001, T002, T005, T007, T008]
status: done
agent: build_T009
base: 5a6a737ae282c7a3f97adb12382d1d29cbc41d04
worktree: null
task_branch: null
files:
  - README.md
  - docs/sweet-ime-gaps.md
  - scripts/sample-run.sh
  - scripts/check-docs.sh
  - scripts/check-privacy.sh
  - .gitignore
---

# T009 — README・ライセンス・不足機能の報告と、サンプルの一続き実行・秘匿と通信の検査をまとめる

## Context

仕上げの作業。SC8：README に実行方法（devShell、取得、各コマンド）と、sweet-ime（MIT）・Mozc OSS 辞書・SudachiDict（Apache-2.0）・zenz モデル（CC BY-SA 4.0）の出典とライセンスを書き、sweet-ime のクレートで足りなかった機能と手を入れた箇所の一覧を `docs/sweet-ime-gaps.md` に出す（SYNTHESIS § 出力先とライセンス表記）。Mozc OSS 辞書は Mozc の dictionary_oss/README.txt の条件で IPAdic（mecab-ipadic-2.7.0-20070801）と沖縄辞書のライセンスを含む。sudachi.rs（Apache-2.0）と plotters（MIT）も載せる。不足機能は、表記を固定する口がないこと（tacitype 側で候補を絞った）、文節ごとの採点がないこと（`score_candidates` の relative が非公開）、組み込みの補助候補と英語機能を feature で切れないこと（実行時に `set_english_words` で切るだけ。数・挨拶・口語などの補助候補は切れず下書きの一部）。手を入れた箇所は「なし（フォークしていない）」。SC9：サンプルコーパスで前処理→シミュレーション→評価→履歴学習が README のコマンドどおりに一続きで走り、SC6・SC7 の全出力が出る。リポジトリ外の実コーパスでも同じコマンドで指標が出る。SC10：辞書・モデル・コーパス・その派生物が .gitignore の対象で、実行後に `git status --porcelain` が空、`git ls-files` に辞書・モデル・コーパス・出力のファイルがない。実コーパスでの確認は ship の最終レビューで行う（パスは NEEDS-USER）。

## Approach

- README にサンプル実行のブロックを `<!-- sample-run:begin -->` と `<!-- sample-run:end -->` の間の fenced code block で置く。コーパスは `${CORPUS:-samples}` で受け、取得（`scripts/fetch-assets.sh`）、`cargo build --release`、`prep`・`sim`・`eval`・`learn` をこの順に書く。`scripts/sample-run.sh` はこのブロックを README から取り出してそのまま `bash -euo pipefail` で実行し、そのあと Interface contract の「sim の出力」「eval の出力・中核」「eval の出力・追加比較とグラフ」「learn の出力」の全ファイルが空でないことを確かめる。README とスクリプトで同じコマンドを二重に書かない。
- README には、各コマンドの引数と出力先、実コーパスをリポジトリ外のパスで渡す方法、速度計測の比べ方の偏り（README 値は `convert_best` 全体で `score` 1回より仕事が多いので、比は警告が出にくい側に偏る）、推論スレッド数は `taskset` で変える（`RAYON_NUM_THREADS` は効かない）こと、依存の `simeji.rs`（curl）は `Session` からしか届かず tacitype は `Session` を使わないこと、`docs/calibration.md` の既定値の根拠、実コーパスで実行したあとに `scripts/check-privacy.sh` を実行することを書く。
- `scripts/check-docs.sh` は README と `docs/sweet-ime-gaps.md` に必須の項目（各コマンド名、`aff073b69154d25b11965e54181141508e1abb9c`、MIT、Apache-2.0、CC BY-SA 4.0、IPAdic、沖縄辞書、不足機能の3点、「フォークしていない」）があることを grep で確かめ、欠けていれば非 0。
- `scripts/check-privacy.sh`（SC10 と N2）：`git status --porcelain` が空であること（既定。環境変数 `CHECK_PRIVACY_SCOPE=generated` のときだけ、`git status --porcelain --untracked-files=all` のうち `out/`・`assets/`・`target/` の下のパスと、`*.dict`・`*.dic`・`*.safetensors`・`*.swz`・`*.gguf`・`*.jsonl` に当たるパスが一つもないことに絞る。検証用の作業コピーはタスクの差分を未コミットで載せるため、タスク Verify はこの絞った形を使い、全体が空であることは ship の Project verify が既定の形で確かめる）、`git ls-files` に `assets/`・`out/` の下のファイル、`*.dict`・`*.dic`・`*.safetensors`・`*.swz`・`*.gguf`・`*.jsonl` がないことを確かめる（`samples/` の自作コーパスは追跡してよい）。さらに `src/`・`examples/` に `std::net`・`TcpStream`・`UdpSocket`・`reqwest`・`ureq`・`hyper`・`isahc`・`Command::new` がないこと、`cargo tree --locked -e normal` に `reqwest`・`ureq`・`hyper`・`curl`・`isahc` がないことを確かめる。どれかに当たれば非 0。
- N2（judgment）：Must not — コーパスの本文が外部サービスに送られる。Detail — 通信するのは依存・辞書・モデルの取得手順だけ。前処理・シミュレーション・評価・履歴学習の実行コードにネットワークアクセス（HTTP クライアント、ソケット、外部 API 呼び出し）がないことを最終レビューが確かめる。この作業では上の検査スクリプトと README の記述でその確認の材料をそろえる。
- `.gitignore` は T001 のものを確かめ、評価・学習・較正の既定出力先（`out/` の下）と資産がすべて対象であることを保つ。足りなければ足す。

## Interface contract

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

- 【sim の出力（T005 が定義）】
- `tacitype sim` は `--out`（既定 `out/sim`）に次を書く: `log.jsonl`（`SegmentRecord` を1行1件、入力順）、`gold.jsonl`（`GoldRecord` を1行1件、入力順）、`steps.jsonl`（`StepRecord` を1行1件）、`run.json`（`{"config": <SimConfig>, "model": "<xsmall|small>", "cpu": <CpuInfo>, "sentences": <件数>, "steps": <件数>}`）

- 【eval の出力・中核（T006 が定義）】
- `tacitype eval` は `--out`（既定 `out/eval`）に次を書く: `metrics.csv`（`METRICS_HEADER` と `label` が `main` の1行）、`exclusions.csv`（ヘッダ `reason,count`、理由名の昇順、最後の行が `total,<除外文の合計>`）、`misdecisions.csv`（ヘッダ `file,sentence,index,reading,gold,output,forced,flushed_step`、誤っていた正解文節すべてを入力順に）、`log.jsonl`・`gold.jsonl`・`steps.jsonl`（主設定の実行の `SegmentRecord`・`GoldRecord`・`StepRecord`、sim の出力と同じ形）

- 【eval の出力・追加比較とグラフ（T007 が定義）】
- `tacitype eval` は同じ `--out` に次も書く（列名は各ファイルの1行目に書く）: `hold.csv`（保留数 1・2・3 ごとの流れた誤り率、平均 preedit 長、猶予中に検出できた誤りの数、猶予後に流れた誤りの数）、`comma.csv`（`plain`・`period` ごとの誤り率と preedit 長の分布：平均・中央値・p95・最大）、`boundary.csv`（`draft`・`zenz` ごとの区切りの正解率）、`candidates.csv`（候補一覧に正解が含まれる率）、`extended.csv`（延長された保留の割合）、`extended-words.csv`（ヘッダ `reading,surface,count`）、`tradeoff.csv` と `tradeoff.svg`（閾値 0〜8 nats を 0.5 刻みの 17 点、各点の早期確定率と誤確定率）、`right-context.csv` と `right-context.svg`（右の文脈 0・1・2・3 の文末の正解率）

- 【learn の出力（T008 が定義）】
- `tacitype learn` は `--out`（既定 `out/learn`）に次を書く: `compare.csv`（`METRICS_HEADER` の列で、`label` が `learn_off` と `learn_on` の2行。後半の文だけで集計）、`sets.json`（`{"split_after_index": <前半の最後の文の index>, "first_half_sentences": <件数>, "second_half_sentences": <件数>, "risky": [<読み>...], "instant": [<読み>...]}`、配列は昇順）

## Intent coverage

- SC1
- SC8
- SC9
- SC10

## Acceptance criteria

1. (SC8) README に、devShell（`nix develop`）、取得（`scripts/fetch-assets.sh`）、各コマンド（bench・prep・sim・eval・learn）の実行方法と出力先、sweet-ime（MIT、commit `aff073b69154d25b11965e54181141508e1abb9c`）・Mozc OSS 辞書（rev `1527a4cd1217cec4611cd4bc8d46f8c66ea79e6a`、IPAdic と沖縄辞書の条件）・SudachiDict（Apache-2.0、20261015）・sudachi.rs（Apache-2.0）・zenz v3.1 xsmall・small（CC BY-SA 4.0、非同梱、HF の commit）・plotters（MIT）の出典とライセンスがある。
2. (SC8) `docs/sweet-ime-gaps.md` に、sweet-ime のクレートで足りなかった機能（表記を固定する口がない、文節ごとの採点がない、補助候補と英語機能を feature で切れない）と、手を入れた箇所（なし。フォークしていない、tacitype 側で候補を絞った）の一覧があり、`docs/calibration.md` の置き換えの頻度を引いている。`scripts/check-docs.sh` が 0 で終わる。
3. (SC9・SC1) README のサンプル実行ブロック（`<!-- sample-run:begin -->`〜`<!-- sample-run:end -->`）が取得・ビルド・前処理→シミュレーション→評価→履歴学習を一続きで書き、`scripts/sample-run.sh` がそのブロックをそのまま実行して、SC6・SC7 の全出力（Interface contract の各「出力」のファイル）ができたことを確かめる。`samples/` をリポジトリ外の一時ディレクトリにコピーし `CORPUS=<そのパス>` で実行しても同じく指標が出る。
4. (SC10) 辞書・モデル・コーパス・その派生物（前処理 JSONL、文節ログ、誤確定一覧、評価・学習の既定出力先）が .gitignore の対象で、`scripts/check-privacy.sh` が、サンプルとリポジトリ外のコーパスでの実行後に `git status --porcelain` の出力が空、かつ `git ls-files` に辞書・モデル・コーパスの派生物・出力ディレクトリのファイルが含まれないことを確かめて 0 で終わる。README に、実コーパスでの実行後にこのスクリプトを実行する手順がある。
5. `scripts/check-privacy.sh` が、実行コード（`src/`・`examples/`）と依存の木にネットワークアクセスの手段（Approach に挙げたもの）がないことを確かめる。

## Verify

```bash
nix develop -c bash -euo pipefail -c 'scripts/fetch-assets.sh && scripts/sample-run.sh && ext="$(mktemp -d)" && cp -r samples "$ext/corpus" && CORPUS="$ext/corpus" scripts/sample-run.sh && scripts/check-docs.sh && CHECK_PRIVACY_SCOPE=generated scripts/check-privacy.sh && test -s docs/sweet-ime-gaps.md'
```

Heavy: yes

## Log

- 2026-11-27 — created by planner
- 2026-11-27 — orchestrator plan-defect repair (before dispatch): Verify ran `scripts/check-privacy.sh` with an unscoped `git status --porcelain` empty check, which cannot pass in a verify sidecar that carries the task patch uncommitted (same defect as T001 attempt 1). Added the `CHECK_PRIVACY_SCOPE=generated` mode for the task Verify; the default strict mode stays and Project verify at ship runs it on the committed tree.
- 2026-11-27 — build_T009 (coder): implemented README.md (背景・devShell・取得・サンプル実行ブロック `<!-- sample-run:begin -->`〜`end`（fetch-assets → `cargo build --locked --release` → `tacitype prep "${CORPUS:-samples}"` → sim → eval → learn）・実コーパスの渡し方と実行後の `scripts/check-privacy.sh`・各コマンドの引数と出力先・速度比の偏りと `taskset`（`RAYON_NUM_THREADS` は効かない）・既定値の根拠 docs/calibration.md・通信（simeji.rs の curl は `Session` からだけ、tacitype は `Session` を使わない）・よくある失敗・出典とライセンス表）, docs/sweet-ime-gaps.md (不足3点＋その他の観察、手を入れた箇所「なし。フォークしていない」、calibration の置き換え 0/135・残り候補 最少3/中央値8 を引用、2回採点のユーザー裁定), scripts/sample-run.sh (README のブロックを awk で取り出し `bash -euo pipefail -c` でリポジトリ直下から実行、sim/eval/learn の出力 22 ファイルが空でないことを確認), scripts/check-docs.sh (grep -F で必須項目), scripts/check-privacy.sh (既定 strict / `CHECK_PRIVACY_SCOPE=generated`、ls-files、src/・examples/ の grep、`cargo tree --locked -e normal`). .gitignore は T001 のまま（/target /assets /out で既定出力先と資産を全部覆う）で変更なし。
  - Implementation decision: check-privacy の `git ls-files` 拡張子検査は `.project/` 配下を除外した。`.project/build/verify-ledger.jsonl`（パイプラインの検証記録）が追跡されており、文字どおりの `*.jsonl` 検査では Project verify が ship で必ず落ちるため。コーパス派生物ではない。`samples/` は追跡可のまま。
  - Note: scripts/*.sh は実行ビット付き（100755）。未コミットで載せる場合もモードを保つこと。
  - Verify (exact command) in scratch clone at base 5a6a737 + patch committed (T009-check/committed): rc=0 — sample-run 2回（samples と mktemp の外部コピー）とも出力 22 件、prep 採用 90 文/480 文節・除外 5、check-docs ok、check-privacy (generated) すべて ok。
  - Verify (exact command) in scratch clone at base + patch uncommitted (T009-check/uncommitted): rc=0、同結果。
  - Project verify (PLAN.md) in the committed clone: rc=0 — cargo test --include-ignored 全 ok（18 test binaries）、ZenzReranker grep 空、bench 比 xsmall 0.854 / small 0.781（E2 非該当）、sample-run ok、check-docs ok、check-privacy（既定 strict、git status 空）すべて ok。
- 2026-11-27 — orchestrator Verify (sidecar gsd-path-verify/task-t009-verify): pass, exit 0; output tail:
  ```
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
  sample-run: ok — sim・eval・learn の出力 22 件がそろいました
  check-docs: ok
  check-privacy: ok git status --untracked-files=all に生成物・資産のパスはない（CHECK_PRIVACY_SCOPE=generated）
  check-privacy: ok git ls-files に辞書・モデル・派生物・出力のファイルはない
  check-privacy: ok src/・examples/ に std::net・ソケット・HTTP クライアント・Command::new はない
  check-privacy: ok 依存の木に reqwest・ureq・hyper・curl・isahc はない
  check-privacy: すべて ok
  ```
- 2026-11-27 — orchestrator regression Verify of T001 (sidecar gsd-path-verify/task-t009-verify): pass, exit 0; output tail:
  ```
  fetch-assets: ok (cached) zenz-v3.1-xsmall-a728931c8b4867a53ca33d1ff3fe7360b0f15cd5/model.safetensors
  fetch-assets: ok (cached) zenz-v3.1-small-344612e331bf3ba752a9bfef6633c93c6b933ebb/config.json
  fetch-assets: ok (cached) zenz-v3.1-small-344612e331bf3ba752a9bfef6633c93c6b933ebb/vocab.json
  fetch-assets: ok (cached) zenz-v3.1-small-344612e331bf3ba752a9bfef6633c93c6b933ebb/merges.txt
  fetch-assets: ok (cached) zenz-v3.1-small-344612e331bf3ba752a9bfef6633c93c6b933ebb/model.safetensors
  fetch-assets: assets ready in /home/yuta/.gsd-path/projects/1719c2968710601b9e013834aaf2216c0c27abe9393f5301beb646442c9b76fc/ae10e25e4ed41fe127c530146e132205b9203af343b38938fa42c431407ac861/verify/task-t009-verify/assets (cache: /home/yuta/.cache/tacitype)
      Finished `release` profile [optimized] target(s) in 0.03s
     Compiling bitflags v2.13.2
     Compiling rustix v1.1.6
     Compiling getrandom v0.4.3
     Compiling linux-raw-sys v0.12.1
     Compiling fastrand v2.5.0
     Compiling once_cell v1.21.4
     Compiling sudachi v0.7.0 (https://github.com/WorksApplications/sudachi.rs?rev=5de0410b6edfd428fc510cc9763440772e9619d5#5de0410b)
     Compiling tempfile v3.27.0
     Compiling tacitype v0.1.0 (/home/yuta/.gsd-path/projects/1719c2968710601b9e013834aaf2216c0c27abe9393f5301beb646442c9b76fc/ae10e25e4ed41fe127c530146e132205b9203af343b38938fa42c431407ac861/verify/task-t009-verify)
      Finished `release` profile [optimized] target(s) in 5.06s
       Running tests/bench_ratio.rs (target/release/deps/bench_ratio-b53072f23ec6cbc0)
      Finished `release` profile [optimized] target(s) in 0.03s
       Running `target/release/tacitype bench --out out/bench/bench.csv --fail-on-slow`
  ```
