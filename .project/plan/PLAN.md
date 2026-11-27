# Plan — tacitype

<!-- Written by the planner role. Executed wave-by-wave by /gsd-path-build. -->

Project verify: `nix develop -c bash -euo pipefail -c 'scripts/fetch-assets.sh && cargo build --locked --release && cargo test --locked --release -- --include-ignored --test-threads=1 && test -z "$(git grep -n ZenzReranker -- "*.rs" Cargo.toml)" && cargo run --locked --release -- bench && scripts/sample-run.sh && scripts/check-docs.sh && scripts/check-privacy.sh'`
<!-- 新しいワークツリーで、devShell の中で資産をキャッシュから用意し（初回は取得）、
     全テスト（資産を使う #[ignore] のテストを含む）、ZenzReranker 不使用の検査、
     速度計測、README のサンプル実行ブロック、文書と秘匿・通信の検査を一続きで走らせる。 -->

## Config

- max_review_cycles: 3   <!-- review→fix→re-review loops per wave before escalating -->
- wave_budget: none      <!-- none | optional per-wave resource cap -->
- review_panel: off      <!-- INTENT.md `Review panel: off` を写す -->
- finding_skeptics: off  <!-- INTENT.md `Finding skeptics: off` を写す -->

## 共通の前提（全タスク）

- ホストは NixOS。cargo・rustc は PATH にないので、開発もすべての Verify も `nix develop -c …` で devShell の中で動かす。flake は Git が追跡しているファイルしか見ないので、新しいファイルは `git add` してから `nix develop` する。
- Verify は、タスクの base に作った新しいワークツリーで動く。.gitignore 対象（`assets/`・`out/`・`target/`）は何もない。資産（辞書・モデル）が要る Verify は、最初に `scripts/fetch-assets.sh` を実行する。このスクリプトはリポジトリ外の共有キャッシュ（`${TACITYPE_CACHE:-${XDG_CACHE_HOME:-$HOME/.cache}/tacitype}`）に取得・sha256 照合し、`assets/` に配置する。2回目以降は取得しない。
- テストは二つに分ける。資産なしで動く純粋なロジックのテスト（ローマ字、文節まとめ、規則エンジンを模擬の `Judge` で、指標、前後半の分割、整列）は普通の `#[test]`。辞書・モデルが要るテストは `#[ignore = "needs assets"]` を付け、Verify で `-- --include-ignored --test-threads=1` を付けて明示的に走らせる。モデルの推論は遅いので、テストもコマンドも `--release` で動かす。
- 実行コードにネットワークアクセスを入れない。通信するのは `scripts/fetch-assets.sh` と cargo の依存取得だけ（N2）。`ZenzReranker` という語は `*.rs`・`Cargo.toml` のどこにも（コメントやテストの文字列にも）書かない（SC4 の `git grep` 検査が空であること）。
- サンプルコーパス（`samples/`）は自作の短文だけで、個人の文章を含まない。実コーパスのパスは ship の最終レビューでユーザーに聞く（INTENT § Open questions の NEEDS-USER）。build ではサンプルとリポジトリ外にコピーしたサンプルだけを使う。
- 英日判別・打ち間違い補正（`english`・`typo` モジュール）、IME への組み込み、流れた文節の呼び戻し、外部 API での推論、sweet-ime 内の開発手順文書の採用は範囲外（INTENT § Scope: out）。どのタスクにも入れない。

## Wave 1 — risk burn-down

Goal: 計画を崩しうる前提を先に確かめる。devShell（rustc ≥ 1.88）で sweet-ime `aff073b` の Git 依存が `cargo build` でき、辞書とモデルが固定値どおりに取得できること（T001）。`Zenz::score` 1回の速度が README 値の 2 倍未満であること（T001。2 倍以上なら T001 の Verify が `--fail-on-slow` で失敗し、build はここで止まって報告する＝E2）。sudachi.rs の読みと文節まとめが使えること（T002）。境界固定の `convert` と表記の絞り込みで決定済みの表記が保てること、文節ごとの確信度が出せること（T003）。サンプルでの `margin_i` の分布と、閾値・「有力」線引きの既定値の確定、small の再評価 p95（T004）。失敗した場合：速度なら止めて報告、絞り込みが成り立たなければ sweet-ime のフォーク要否をユーザーに上げる、分布が役に立たなければ確信度の定義を見直す。
Review depth: full

## Wave 2 — walking skeleton

Goal: サンプルコーパスで `prep`（JSONL）→ `sim`（xsmall、既定設定、文節ログ）→ `eval`（指標表の CSV、除外件数、誤確定一覧）が一続きに通る。決定と切り離しの規則の全部のつまみと強制のきっかけをここで実装する（T005）。評価は指標表と、正誤・丸め・順序・同一性の規則をここで固める（T006）。
Review depth: full

## Wave 3 — comparisons, learning, docs

Goal: 追加比較とグラフ（T007）、履歴学習（T008）を足し、README・ライセンス・sweet-ime の不足一覧・サンプルの一続き実行・.gitignore と通信の検査で仕上げる（T009、T007 と T008 の後の層）。
Review depth: full

## Surface contract

### CLI（tacitype のコマンド群：取得・速度計測・前処理・シミュレーション・評価） — T009

Criteria: SC9
Entry: `nix develop` の中の `scripts/fetch-assets.sh`、`cargo run --release -- bench`、`tacitype prep <INPUT>...`、`tacitype sim`、`tacitype eval`、`tacitype learn`。README の「サンプルで一通り動かす」ブロック（`<!-- sample-run:begin -->`〜`<!-- sample-run:end -->`）がその並び
States: empty — `prep` に入力がなければ使い方を出して非 0。空ファイルや全文が除外されたファイルはエラーにせず件数 0 として続行し、除外件数を表示する。loading — モデルと辞書の読み込み、文の処理の進捗を標準エラーに出す。error — `assets/` がなければ `scripts/fetch-assets.sh` の実行を案内して非 0。壊れた JSONL・設定ファイルは、行番号やキー名を示して非 0。sha256 が合わない取得は非 0 で、途中のファイルを残さない。success — 各コマンドが出力先のパスと件数・指標の表を表示し、終了コード 0
Walkthrough:
1. 新しいワークツリーで `nix develop` に入り、`scripts/fetch-assets.sh` を2回実行する。2回目は取得せずに終わり、`assets/system.dict` と両モデルのディレクトリがあることを見る
2. `cargo run --release -- bench` を実行し、xsmall と small の平均・p95・README 値との比が表示され、`out/bench/bench.csv` に記録されることを見る
3. README のサンプル実行ブロックを上から順に実行し、`out/prep/`・`out/sim/`・`out/eval/`・`out/learn/` に出力一式ができることを見る
4. `samples/` をリポジトリ外の一時ディレクトリにコピーし、`CORPUS=<そのパス> scripts/sample-run.sh` で同じコマンドが通り、指標が出ることを見る
5. 引数なしの `tacitype prep` と、`TACITYPE_ASSETS` を空のディレクトリに向けた `tacitype sim` で、エラーの表示と非 0 の終了を見る

### 評価出力（CSV・グラフ・誤確定文節一覧） — T007

Criteria: SC6
Entry: `tacitype eval --corpus out/prep/corpus.jsonl --out out/eval` が `out/eval/` に書くファイル一式（metrics.csv、exclusions.csv、misdecisions.csv、log.jsonl、gold.jsonl、steps.jsonl、hold.csv、comma.csv、boundary.csv、candidates.csv、extended.csv、extended-words.csv、tradeoff.csv、tradeoff.svg、right-context.csv、right-context.svg）
States: empty — 早期確定が 0 件の設定点は率の列を空欄にし、グラフではその点を描かない。誤確定が 0 件なら misdecisions.csv はヘッダだけ。loading — 設定点ごとの進捗（例：`tradeoff 7/17`）を標準エラーに出す。error — 前処理の要約ファイル（`corpus.summary.json`）がなければ非 0 で止まり、除外件数を欠いた出力を書かない。success — 上の一式がそろい、標準出力に丸めた指標表が出る
Walkthrough:
1. `out/eval/metrics.csv` を開き、早期確定率・誤確定率（2通り）・文末の正解率・平均 preedit 長・再評価時間 p95・除外文数の列があり、値が丸めない小数であることを見る
2. `out/eval/exclusions.csv` に理由別の除外件数と合計があることを見る
3. `out/eval/tradeoff.svg` と `out/eval/right-context.svg` をブラウザで開き、閾値を振った曲線（17点）と右の文脈 0〜3 の比較が描かれていることを見る
4. hold.csv・comma.csv・boundary.csv・candidates.csv・extended.csv・extended-words.csv を開き、SC6 の追加比較がそろっていることを見る
5. `out/eval/misdecisions.csv` が入力順（ファイル→文→文節）で、正解と出力の表記が並んでいることを見る

### README — T009

Criteria: SC8
Entry: リポジトリ直下の `README.md` と、そこからリンクされる `docs/sweet-ime-gaps.md`・`docs/calibration.md`
States: empty — 実コーパスを持たない読者でも、サンプルだけで一通り動かせる節がある。loading — 時間のかかる手順（初回の取得と `system.dict` の作成、small の評価）に目安と進捗の見方を書く。error — よくある失敗（`assets/` がない、rustc が古い、sha256 の不一致、`git status` が空でない）と対処を書く。success — 手順どおりに実行すると、README の出力一覧に載ったファイルが出る
Walkthrough:
1. README を上から読み、devShell・取得・各コマンド（bench・prep・sim・eval・learn）の実行方法と出力先があることを見る
2. ライセンス節に sweet-ime（MIT）、Mozc OSS 辞書（IPAdic と沖縄辞書の条件を含む）、SudachiDict（Apache-2.0）、sudachi.rs（Apache-2.0）、zenz v3.1 xsmall・small（CC BY-SA 4.0、非同梱、HF の commit）、plotters（MIT）の出典があることを見る
3. `docs/sweet-ime-gaps.md` を開き、sweet-ime のクレートで足りなかった機能と、手を入れた箇所（フォークなし）の一覧があることを見る
4. `scripts/check-docs.sh` を実行し、0 で終わることを見る

## Intent coverage

| Criterion | Task | Acceptance |
|-----------|------|------------|
| SC1 | T001 | AC1 |
| SC1 | T009 | AC3 |
| SC2 | T001 | AC4 |
| SC3 | T002 | AC1 |
| SC4 | T003 | AC1 |
| SC5 | T005 | AC1 |
| SC6 | T006 | AC1 |
| SC6 | T007 | AC1 |
| SC7 | T008 | AC1 |
| SC8 | T009 | AC1 |
| SC9 | T009 | AC3 |
| SC10 | T009 | AC4 |
| SC11 | T006 | AC7 |
| SC11 | T008 | AC4 |

## Held-out checks

| Edge | Task | Test |
|------|------|------|
| E2 | T001 | tests/bench_ratio.rs |
| E3 | T006 | tests/eval_metrics.rs |
| E4 | T002 | tests/prep_romaji.rs |
| E5 | T002 | tests/prep_filter.rs |
| E6 | T002 | tests/prep_cli.rs |
| E7 | T008 | tests/learn_cli.rs |
| E8 | T008 | tests/learn_split.rs |
| E9 | T003 | tests/engine_model.rs |
| E10 | T005 | tests/sim_rules.rs |
| E12 | T005 | tests/sim_rules.rs |
| E13 | T006 | tests/eval_metrics.rs |
| E14 | T006 | tests/eval_cli.rs |
| E15 | T006 | tests/eval_cli.rs |

## Dependency notes

- T002 → T001：`src/corpus/mod.rs` を T001 が仮実装で作り T002 が置き換える（files の重なり）。T002 は `Assets::sudachi_dict` と `PrepArgs` を使う。
- T003 → T001：`src/engine/mod.rs` の重なり。`Assets`・`Model` を使う。
- T004 → T001：`src/align.rs` の重なり。T004 → T002：`corpus::prepare` と `Sentence` を calibrate で使う。T004 → T003：`Engine`・`Judge`・`Request` を calibrate で使う。
- T005 → T001：`src/sim/mod.rs` の重なりと `SimArgs`・`CpuInfo`。T005 → T002：`Sentence`・`read_jsonl`。T005 → T003：`Judge`・`Engine`・`SpanCandidate`。T005 → T004：`config/default.toml` の形（Interface contract「設定ファイル」）と `align::align`・`surface_eq`。
- T006 → T001：`src/eval/mod.rs` の重なりと `EvalArgs`。T006 → T002：`read_jsonl`・`summary_path`・`read_summary`。T006 → T003：`Engine::load`・`Judge`（模擬の実装）。T006 → T005：`sim::run`・`SimLog`・`SimConfig`。
- T007 → T006：`src/eval/mod.rs` の重なりと `metrics::{Metrics, compute, METRICS_HEADER, metrics_csv_row}`。T007 → T005：`SimLog`・`GoldRecord`・`SimConfig`。T007 → T003：`Judge::draft`・`Engine::set_memo`。
- T008 → T001：`src/learn/mod.rs` の重なりと `LearnArgs`。T008 → T002：`read_jsonl`・`read_summary` と、E7 のテストで使う `tacitype prep`。T008 → T003：`Engine::load`・`Judge`。T008 → T005：`sim::run`・`LearnedSets`。T008 → T006：`metrics::compute`・`METRICS_HEADER`・`metrics_csv_row`。
- T009 → T001：`.gitignore` の重なりと、README に書く `scripts/fetch-assets.sh`・`bench` の使い方。T009 → T002・T005・T007・T008：README とサンプル実行ブロックが呼ぶ `prep`・`sim`・`eval`・`learn` のコマンドと、`sample-run.sh` が存在を確かめる出力ファイルの一覧（Interface contract の各「出力」）。
- 速度の停止規則（E2・INTENT § Constraints）：T001 の Verify は `bench --fail-on-slow` を含む。比が 2.0 以上のモデルがあれば T001 が失敗し、T002 以降は dispatch されない。これは build が「次の作業の前に止めて報告する」ための仕組みで、測り方を変えて通すことはしない。

## 計画上の解釈とリスク（レビュー向け）

- 猶予中に検出できた誤り（SC6）には、制約を外した zenz 第一候補が要る。SYNTHESIS は「`score` に渡すのは制約を満たす候補だけ」とする。両立のため、判定に使う採点は制約を満たす候補だけで行い、検出用には同じプロンプトで制約なしの n-best を別に1回採点する（決定済みで未流出の文節があるステップだけ）。この別の採点は再評価時間に含めない（実際の IME には要らない仕事のため）。T003・T005 に書いた。
- 即決定語（SC7）は「閾値を免除する（食い違いと未知語の保留は残す）」（SYNTHESIS）。計画では、確信の閾値と同音語の保留を免除し、食い違い・未知語・選び直しの保留は残すと読んだ。T005 に書いた。
- 句点類と保留数の流しが同じステップに重なった文節は、強制（`period`）として数える（N3・SC11 の保守側）。T005 に書いた。
- 除外した文の直後の文は `context_break` とし、段落の始まりと同じに扱う（左文脈を無効にし、残りを強制で流す）。T002・T005 に書いた。
- 実コーパスの量が、設定点ごとに早期確定 600 文節以上に足りるかは未知（accept risk）。評価出力に早期確定数と rule-of-three の上限を載せる。
