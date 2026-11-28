# Plan — tacitype M002 keystroke-sim-public-corpus

<!-- Written by the planner role. Executed wave-by-wave by /gsd-path-build. -->

Project verify: `nix develop -c bash -euo pipefail -c 'scripts/fetch-assets.sh && cargo build --locked --release && cargo test --locked --release -- --include-ignored --test-threads=1 && scripts/sample-run.sh && scripts/check-docs.sh && scripts/check-privacy.sh'`
<!-- 新しいワークツリーで、devShell の中で資産をキャッシュから用意し（初回は取得）、
     全テスト（資産・依存ソースを使う #[ignore] のテストを含む）、README のサンプル実行ブロック、
     文書の検査、秘匿・通信の検査（既定の厳しい形：git status --porcelain が空）を一続きで走らせる。
     SC8 のコマンドそのもの。公開例文は取得しない（取得はネットワークが要り、T005 が一度だけ行う）。 -->

## Config

- max_review_cycles: 3   <!-- review→fix→re-review loops per wave before escalating -->
- wave_budget: none      <!-- none | optional per-wave resource cap -->
- review_panel: off      <!-- INTENT.md `Review panel: off` を写す -->
- finding_skeptics: off  <!-- INTENT.md `Finding skeptics: off` を写す -->

## 共通の前提（全タスク）

- ホストは NixOS。cargo・rustc は PATH にないので、開発もすべての Verify も `nix develop -c …` で devShell の中で動かす。flake は Git が追跡しているファイルしか見ないので、新しいファイルは `git add` してから `nix develop` する。
- Verify は、タスクの base に作った新しいワークツリーでタスクのパッチを未コミットのまま載せて動く。`.gitignore` 対象（`assets/`・`out/`・`target/`）は何もない。資産（辞書・モデル）が要る Verify は最初に `scripts/fetch-assets.sh` を実行する（リポジトリ外の共有キャッシュ `~/.cache/tacitype` から配置し、取得しない）。
- 資産・依存ソースが要るテストは `#[ignore = "needs assets"]` を付け、Verify で `-- --include-ignored --test-threads=1` を付けて走らせる。資産なしで動くテスト（模擬の `Judge`、指標、スクリプトの小さな自作入力）は普通の `#[test]`。テストもコマンドも `--release`。
- LESSONS.md：task Verify の作業ツリーの空確認は `CHECK_PRIVACY_SCOPE=generated` で生成物のパスに絞る（全体の `git status --porcelain` の空確認は project verify＝ship の SC8 だけ）。禁止語の照合はコメント行を除き、そのタスクの `files` の外を走査しない。
- 既定値（`threshold_nats = 3.0`・`strong_nats = 1.39`・`hold = 3`・`right_context = 3`・`comma = "plain"`・model xsmall）と決定・保留の規則は M001 のまま変えない（SYNTHESIS User rulings R1「決定規則は (1)」）。新しい保留条件を足さない。
- 正誤は NFC 後の表記完全一致、評価単位は正解側の文節、早期確定・誤確定は正解文節単位で数える。ローマ字表は `config/romaji.tsv`、prep の出力（JSONL の形と `keys`）は変えない。sweet-ime は `aff073b` 固定・フォークしない（変更が要るなら止めて報告）。
- tacitype の実行コードは通信しない。通信するのは `scripts/fetch-assets.sh`・`scripts/fetch-tatoeba.sh`・cargo の依存取得だけ。公開例文の本文・前処理 JSONL・ログ・誤確定一覧・`out/` の中身はコミットしない（文書には集計値だけ）。テストに使う例文は自作の短文だけ。
- 範囲外（INTENT § Scope: out）：英日の判別、打ち間違いの補正と打ち間違いを含む打鍵列、表記ゆれを正解とみなす判定、本人の文章での測定と公開例文での学習効果の評価、IME への組み込み、流れた文節の呼び戻し、`ZenzReranker`、外部 API での推論、コーパス・辞書・モデル・派生物のコミット、sweet-ime 内の開発手順文書の採用。どのタスクにも入れない。

## Wave 1 — risk burn-down

Goal: 計画を崩しうる前提を先に確かめる。(1) 打鍵単位の駆動の核（T001）：Composer を文単位で通し、読みが変わった打鍵だけ判定し、保留の時計を正解文節の完了で進め、samples でステップ数＝打鍵総数（約 3773）・判定数（約 2153）になること。同時に、リファクタの前に base `28f6ad0` の samples の `metrics.csv`（時間の列を空に）を `tests/fixtures/` に固定し、`--step bunsetsu` がそれと一致する回帰の柵を立てる（SC3）。(2) 依存ソースの走査が今日の当たり 11 件で許可リストと一致し、わざと崩すと落ちること（T002、環境で cargo のソースの場所が変わる risk）。devShell に `jq`・`bzip2` を足す。(3) Wayback の固定 URL が sha256 `2aa65d2d…af373` のまま取れること（T003 の coder が一度取得して Log に記録。Verify は自作 TSV で取得後の処理を確かめる）。失敗した場合：打鍵単位の駆動が Composer の往復で読みと一致しなければ止めて報告（sweet-ime を変えない）、文節単位の一致が取れなければ共通化の設計を見直す、Wayback が取れなければ「ローカルの同じファイルを渡す」道で続けユーザーに報告する。
Review depth: full

## Wave 2 — walking skeleton と仕上げ

Goal: 公開例文での一続き（`scripts/fetch-tatoeba.sh` → `tacitype prep` → `tacitype eval --sweep-limit 500`（打鍵単位、新しい列、最後に原子的に書く `metrics.csv`・`run.json`）→ `docs/public-corpus.md`）を 1 本通す。T004 が eval の打鍵指標・原子的な書き込み・掃引上限・進捗と時間の記録を入れ、T005 がその上で公開例文の主設定（既定 5000 行。早期確定 600 に届かなければ行数を増やして走らせ直す）と文節単位の比較・部分集合の掃引を実測して記録する（5000 行での歩留まり・時間・`out/` の大きさの spike はここで決着する）。T006 は T004 の後に T005 と並行して README・`docs/sweet-ime-gaps.md`・`scripts/check-docs.sh` を裁定どおりに直し、SC8 の全検査を通す。
Review depth: full

## Surface contract

### CLI（tacitype sim・eval・learn と公開例文の取得・変換手順） — T001

Criteria: SC1, SC3
Entry: devShell の中の `target/release/tacitype sim|eval|learn [--step keystroke|bunsetsu] [--romaji config/romaji.tsv]`（既定は `config/default.toml` の `step = "keystroke"`）と、公開例文の取得・変換 `scripts/fetch-tatoeba.sh --out <リポジトリ外のディレクトリ> [--lines N] [--input <jpn_sentences.tsv.bz2>]`
States: empty — 文節が 0 個の文は飛ばし、正解文節 0 の入力でも 0 件として終わる（steps.jsonl は空）。loading — モデルと辞書の読み込み中は何も書かず、eval は主設定の進捗（`eval: main i/n 文`）と設定点の進捗を標準エラーに出す。error — `--step` に未知の値を渡すと clap が値の一覧を示して非 0、`--romaji` の表が読めない・有効な行がないと非 0、打鍵を通したかなが正解の読みと一致しない文があれば文の番号を示して非 0（黙って続けない）、`fetch-tatoeba.sh` はリポジトリ内の `--out`・sha256 の不一致・3 列でない行や `jpn` でない行で非 0 になりテキストを書かない。success — sim は「ステップ（打鍵）数」と「正解文節」の件数を表示し、`steps.jsonl` の各行に打鍵の通し番号・打鍵・読み・未変換のローマ字・判定の有無が載る。`--step bunsetsu` では M001 と同じ形の出力になる
Walkthrough:
1. 新しいワークツリーで `nix develop` に入り、`scripts/fetch-assets.sh` → `cargo build --locked --release` → `target/release/tacitype prep samples` を実行する
2. `target/release/tacitype sim --out out/sim` を実行し、`out/sim/steps.jsonl` の行数が `out/sim/gold.jsonl` の行数（正解文節数）より多く、`out/prep/corpus.jsonl` の全 `keys` の文字数の合計と一致すること、各行に `key`・`kana`・`pending`・`judged` があり、`pending` が空でない行や `kana` が前の行と同じ行が `judged: false` であることを見る
3. `out/sim/log.jsonl` を開き、`decided_step` が正解文節の途中の打鍵（`gold.jsonl` の `complete_step` より前）になっている文節があること（打ちかけでの決定が数えられていること、N5）を見る
4. `target/release/tacitype eval --step bunsetsu --out out/eval-b` を実行し、`out/eval-b/metrics.csv` の `reeval_p95_ms` 以外が `tests/fixtures/m001-samples-metrics.csv` と一致し、`out/eval-b/steps.jsonl` の行に `key`・`kana` がないことを見る
5. `target/release/tacitype sim --step nope` と、空のファイルを渡した `--romaji` で、エラーの表示と非 0 の終了を見る。`scripts/fetch-tatoeba.sh --out out/x` がリポジトリ内を理由に非 0 で拒否されることを見る

### 評価出力（CSV・グラフ・run.json） — T004

Criteria: SC2, SC5
Entry: `target/release/tacitype eval [--step keystroke|bunsetsu] [--sweep-limit N] --out out/eval` が `out/eval/` に書くファイル一式（metrics.csv、exclusions.csv、misdecisions.csv、log.jsonl、gold.jsonl、steps.jsonl、run.json、hold.csv、comma.csv、boundary.csv、candidates.csv、extended.csv、extended-words.csv、tradeoff.csv、tradeoff.svg、right-context.csv、right-context.svg）と、`tacitype learn` の `compare.csv`
States: empty — 分母が 0 の指標（早期確定 0 件の誤確定率など）は空欄で NaN を書かず、件数の列で分かる。loading — 主設定の進捗（`eval: main i/n 文`、100 文ごとと最後）と設定点の進捗（`eval: tradeoff 7/17` など）を標準エラーに出す。error — 前処理の要約がなければ非 0 で何も書かない。途中で止めた・失敗した実行では新しい `metrics.csv`・`run.json` が現れず、前回のものはバイト列のまま残る。success — 打鍵単位の `metrics.csv` は M001 の列の後に `step,lag_keys_mean,lag_keys_median,lag_keys_p95,forced_flush_share,mean_preedit_kana,mean_preedit_keys` を持ち、`run.json` に経過時間と `sweep.limit`・`sweep.sentences` が載り、標準出力に「掃引: 先頭 n 文（上限 N）」と誤確定率の Wilson 区間が出る
Walkthrough:
1. samples で `target/release/tacitype eval --out out/eval` を実行し、標準エラーに `eval: main …/90 文` の進捗が出ることを見る
2. `out/eval/metrics.csv` を開き、M001 の 20 列が同じ名前・順で先にあり、末尾に `step`（値 `keystroke`）と確定遅れ打鍵数の平均・中央値・p95、強制で流れた割合、平均 preedit 長（かな・打鍵）の列があることを見る
3. `out/eval/run.json` を開き、`elapsed_s`・`main_elapsed_s` と `sweep.limit = 500`・`sweep.sentences = 90` があることを見る
4. `target/release/tacitype eval --sweep-limit 10 --out out/eval10` を実行し、`out/eval10/run.json` の `sweep.sentences` が 10、標準出力に「掃引: 先頭 10 文（上限 10）」が出ることを見る
5. `out/eval` の `metrics.csv`・`run.json` のバイト列を控えてから同じ出力先で eval を始め、掃引の途中で Ctrl-C で止め、両ファイルが控えと同じで一時名のファイルが改名されていないことを見る
6. `docs/public-corpus.md` を開き、公開例文の規模で主設定の eval が完走した所要時間と使った文数、掃引の文数が記録されていることを見る

### scripts/check-privacy.sh — T002

Criteria: SC7
Entry: devShell の中の `scripts/check-privacy.sh`（環境変数 `CHECK_PRIVACY_SCOPE`・`CHECK_PRIVACY_ONLY`・`CHECK_PRIVACY_ROOT`・`CHECK_PRIVACY_ALLOWLIST`）と許可リスト `scripts/privacy-allowlist.tsv`
States: empty — 許可リストにコメント以外の行がなく依存に当たりがある場合は、当たり全部を差分として示して NG。loading — 検査ごとに `check-privacy: ok …` か `check-privacy: NG …` を 1 行ずつ標準エラーに出す。error — `cargo metadata --locked --offline` が失敗すると「devShell の中で、依存を取得済みで実行してください」と NG、`reason` が空の行や列数の違う行は行番号を示して NG、許可リストとの差は `diff` を表示して非 0。success — 全検査が ok で `check-privacy: すべて ok` を出し終了コード 0
Walkthrough:
1. `nix develop -c scripts/check-privacy.sh` を実行し、検査 1〜5 のそれぞれが ok で 0 で終わることを見る
2. `scripts/privacy-allowlist.tsv` を開き、各行が具体的なクレート・版・ファイル・パターン・箇所数と、tacitype から届かない理由を持ち、ワイルドカードがないことを見る（N3）
3. 一時ディレクトリに `src/`・`examples/` をコピーして `src/lib.rs` に `use sweet_engine::Session;` を足し、`CHECK_PRIVACY_ROOT=<その場所> CHECK_PRIVACY_ONLY=code scripts/check-privacy.sh` が非 0 になることを見る
4. `simeji.rs` の行を消した許可リストの写しを `CHECK_PRIVACY_ALLOWLIST` に渡して `CHECK_PRIVACY_ONLY=deps scripts/check-privacy.sh` を実行し、非 0 と差分の表示を見る
5. `cargo test --release --test check_privacy -- --include-ignored --test-threads=1` が通ることを見る

### README と docs/ — T006

Criteria: SC6, SC4, SC8
Entry: リポジトリ直下の `README.md` と、そこからリンクされる `docs/public-corpus.md`・`docs/sweet-ime-gaps.md`・`docs/calibration.md`、文書の検査 `scripts/check-docs.sh`
States: empty — 公開例文を取得していない読者でも、samples だけで一通り動かせる節が残る。loading — 時間のかかる手順（公開例文の主設定 eval が 5000 行で 20 分前後、掃引 500 文で約 10 分・メモ約 1 GB の見込み）に目安と進捗の見方を書く。error — よくある失敗（Wayback の sha256 不一致、出力先がリポジトリ内、check-privacy の依存の差分、`git status` が空でない）と対処を書く。success — README の手順どおりに公開例文を取得・変換・評価でき、`scripts/check-docs.sh` が `check-docs: ok` を返す
Walkthrough:
1. README を上から読み、「打鍵を再現する」説明が 1 打鍵ずつ preedit を伸ばして読みが変わった打鍵の後に判定する動作になっていること、`--step bunsetsu` で M001 の文節単位を選べることが書かれていることを見る
2. README の公開例文の節を読み、`scripts/fetch-tatoeba.sh --out <リポジトリ外>` → `tacitype prep` → `tacitype eval --sweep-limit 500` の手順、Tatoeba の出典・CC BY 2.0 FR・本文を同梱しないこと、`docs/public-corpus.md` へのリンクがあることを見る
3. `docs/public-corpus.md` を開き、入力の sha256、採用・除外（理由別）、正解文節数、早期確定数・率、誤確定率と Wilson 95% 区間、確定遅れ打鍵数、実行時間、文節単位との比較、他人の書いた代わりのコーパスでの値で学習効果と本人の文章は未測定であることが載っていることを見る
4. README の出典の表の zenz v3.1 の行が固定 HF commit のモデルカード URL を出典にしていること、README と `docs/sweet-ime-gaps.md` の秘匿検査の説明が check-privacy.sh の実際の検査（`Session`・`simeji` の不使用、依存の外部コマンド・通信箇所と許可リストの照合）と一致すること、`docs/sweet-ime-gaps.md` のパスと行番号が `crates/engine/src/converter/lattice.rs`・`converter.rs` L200–203・L214–217 になっていることを見る
5. `scripts/check-docs.sh` を実行して `check-docs: ok` を見る。続けて project verify（`scripts/fetch-assets.sh`、全テスト、`scripts/sample-run.sh`、`scripts/check-docs.sh`、`scripts/check-privacy.sh`）を実行し、終わった後に `git status --porcelain` が空で、`git ls-files` に例文・派生物・`out/` のファイルがないことを見る

## Intent coverage

| Criterion | Task | Acceptance |
|-----------|------|------------|
| SC1 | T001 | AC1 |
| SC1 | T001 | AC2 |
| SC2 | T004 | AC1 |
| SC3 | T001 | AC5 |
| SC4 | T005 | AC1 |
| SC4 | T006 | AC3 |
| SC5 | T004 | AC4 |
| SC5 | T005 | AC3 |
| SC6 | T006 | AC1 |
| SC7 | T002 | AC1 |
| SC7 | T006 | AC4 |
| SC8 | T006 | AC5 |

## Held-out checks

| Edge | Task | Test |
|------|------|------|
| E1 | T001 | tests/sim_keystroke.rs |
| E2 | T001 | tests/sim_keystroke.rs |
| E4 | T004 | tests/eval_keystroke_metrics.rs |
| E11 | T004 | tests/eval_atomic.rs |

## Dependency notes

- T003 → T002：T002 が `flake.nix` の devShell に `bzip2`（と `jq`）を足す。T003 の `scripts/fetch-tatoeba.sh` と `tests/fetch_tatoeba.rs` は devShell の `bzcat`・`bzip2` を使う（landed effect。レビューでは T003 の Verify の `command -v bzcat` が T002 の landing 後にだけ通る）。ファイルは重ならない。
- T004 → T001：`src/sim/mod.rs`・`src/cli.rs`・`src/eval/mod.rs`・`src/learn/mod.rs` と既存テストの重なり。T004 は Interface contract「step の設定と CLI」「打鍵単位の記録と駆動」の `Step`・`StepRecord.judged`・`preedit_keys`・`GoldRecord.complete_step`・`chars_flushed_step` を読んで指標を計算する。T004 は T001 の Verify（文節単位の M001 一致を含む）も通さなければならない。
- T005 → T003：`scripts/fetch-tatoeba.sh` の CLI と出力（Interface contract「公開例文の取得・変換スクリプト」）で公開例文を取得・変換し、`tests/public_corpus_doc.rs` が同スクリプトの固定 sha256 と文書の値を照合する。
- T005 → T004：`tacitype eval --sweep-limit` と打鍵単位の `metrics.csv` の列・`run.json` の `elapsed_s`・`sweep`、`tacitype::eval::metrics::wilson_95`（Interface contract「eval の出力と掃引上限」）で測定し、テストで区間を再計算する。
- T006 → T001・T003・T004：README に書く `--step`・`--romaji`・`--sweep-limit` の CLI と出力の列、`scripts/fetch-tatoeba.sh` の使い方（各 Interface contract）。T006 → T002：README と `docs/sweet-ime-gaps.md` の検査の説明が写す check-privacy.sh の検査範囲・環境変数・許可リストの形式（Interface contract「秘匿検査の入口と許可リスト」）と、project verify の `scripts/check-privacy.sh` が拡張後の検査であること。T006 は T005 に依存しない（README は `docs/public-corpus.md` へリンクするだけで値を写さず、`scripts/check-docs.sh` はそのファイルの存在を検査しない。ship の時点で両方がそろう）。
- 速度の停止規則（INTENT § Constraints）：T005 で主設定の再評価時間 p95 が 50 ms 以上、または判定 1 回の時間が M001 の README 値の 2 倍以上になった場合は、文書に書く前に止めて NEEDS-ORCHESTRATOR で報告する。

## 計画上の解釈とリスク（レビュー向け）

- 保留の時計（SYNTHESIS § 打鍵単位での保留数・延長の数え方）：打鍵単位でも `hold` と延長は「読みが完了した正解文節の数」で数える（楽な側の近似）。docs/public-corpus.md と README にそう書き、判定回数・打鍵数で数えた場合の samples の値（誤確定率 8.6 %／8.7 %／10.2 %）を所見として載せる。
- 既存の `mean_preedit_chars` と `reeval_p95_ms` は、打鍵単位では「判定した打鍵」の行だけで数える（判定なしの 43 % の行で良く見せない。N6・M001 SC11）。文節単位では全ステップが判定なので M001 と同じ値。
- 「正解文節の最後の打鍵」（E4 の 0 点）は、その文節の読みが読みに入りきった打鍵（`complete_step`）。ふつうは文節の `keys` の最後の打鍵、E2 の場合だけ次の文節の 1 打鍵目。prep が作る実データでは文節末の「っ」は `xtu` と綴られるので E2 の場面は起きない（samples で 0 件）ことを docs/public-corpus.md に書く。
- 句点類での強制の流し（M001 と同じ「次の入力時」）は、打鍵単位では次の打鍵の時点になる。そのため句点の文節の確定遅れ打鍵数は 1 になりうる（E4 の定義どおり打った打鍵数で数える）。
- 主設定の規模（SYNTHESIS Confidence low）：5000 行で早期確定 600 に届かなければ T005 が `--lines` を増やして作り直す。600 に届かないまま時間が実用の範囲を超える場合は、件数不足のまま記録して NEEDS-ORCHESTRATOR で報告する。
- Alignment queue（DOCS-AUDIT.md User rulings）：#3・#4・#9（fix-code）は T002（検査の拡張）と T006（README・`docs/sweet-ime-gaps.md` の検査の説明）、#5・#7・#8（fix-doc）は T006 が吸収する。Planned 列の更新は orchestrator が行う。
