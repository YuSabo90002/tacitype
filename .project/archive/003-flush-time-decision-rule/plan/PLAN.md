# Plan — tacitype M003 flush-time-decision-rule

<!-- Written by the planner role. Executed wave-by-wave by /gsd-path-build. -->

Project verify: `nix develop -c bash -euo pipefail -c 'scripts/fetch-assets.sh && cargo build --locked --release && cargo test --locked --release -- --include-ignored --test-threads=1 && scripts/sample-run.sh && scripts/check-docs.sh && scripts/check-privacy.sh'`
<!-- 新しいワークツリーで、devShell の中で資産をキャッシュから用意し、全テスト（資産・依存ソースを使う
     #[ignore] のテストを含む）、README のサンプル実行ブロック、文書の検査、秘匿・通信の検査（既定の厳しい形：
     git status --porcelain が空）を一続きで走らせる。SC6 のコマンドの組そのもの（M002 と同じ）。
     公開例文は取得も実行もしない（T003・T005 が一度だけ行い、出力はリポジトリ外）。 -->

## Config

- max_review_cycles: 3   <!-- review→fix→re-review loops per wave before escalating -->
- wave_budget: none      <!-- none | optional per-wave resource cap -->
- review_panel: off      <!-- INTENT.md `Review panel: off` を写す -->
- finding_skeptics: off  <!-- INTENT.md `Finding skeptics: off` を写す -->

## 共通の前提（全タスク）

- ホストは NixOS。cargo・rustc は PATH にないので、開発もすべての Verify も `nix develop -c …` で devShell の中で動かす（`CARGO_NET_OFFLINE=true` で依存は取得しない）。flake は Git が追跡しているファイルしか見ないので、新しいファイルは `git add` してから `nix develop` する。
- Verify は、タスクの base に作った新しいワークツリーでタスクのパッチを未コミットのまま載せて動く。`.gitignore` 対象（`assets/`・`out/`・`target/`）は何もない。資産（辞書・モデル）が要る Verify は最初に `scripts/fetch-assets.sh` を実行する（リポジトリ外の共有キャッシュ `~/.cache/tacitype` からリンクし、取得しない）。
- 資産が要るテストは `#[ignore = "needs assets"]` を付け、Verify で `-- --include-ignored --test-threads=1` を付けて走らせる。資産なしで動くテスト（模擬の `Judge`、指標、文書の表）は普通の `#[test]`。テストもコマンドも `--release`。
- LESSONS.md：task Verify の作業ツリーの空確認は `CHECK_PRIVACY_SCOPE=generated` で生成物のパスに絞る（全体の `git status --porcelain` の空確認は project verify＝ship の SC6 だけ）。task Verify に実コーパス規模（Tatoeba）の eval を入れない。INTENT の「目安」（再評価時間 p95 50 ms など）を停止条件にしない。停止条件は INTENT § Constraints の文言どおり「速度実測が README 値の 2 倍以上遅い」だけ（M001 ユーザー裁定）。p95 や所要時間は所見として実測をそのまま記録する。
- 既定値（`threshold_nats = 3.0`・`strong_nats = 1.39`・保留条件 4 種・`hold = 3`・`right_context = 3`・`comma = "plain"`・model xsmall）は変えない。新規則での掃引の結果は所見として報告するだけ（INTENT § Constraints、M002 R1 の前例）。
- 正誤は NFC 後の表記完全一致、評価単位は正解側の文節、早期確定・誤確定は正解文節単位で数える。`metrics.csv` の既存の列は名前・定義・順を変えない（SC2・N5）。sweet-ime は `aff073b` 固定・フォークしない（変更が要るなら止めて報告）。sweet-zenz の左文脈 40 文字の制限（`MAX_CONTEXT_CHARS`）は外さない。
- コード中の仕様参照は `M003 SCn`・`M003 En` と接頭辞を付ける（M001・M002 の番号と区別する）。src で `unwrap()`/`expect(` を使わない。ユーザー向けメッセージは日本語。
- tacitype の実行コードは通信しない。公開例文の本文・前処理 JSONL・ログ・誤確定一覧・`out/` の中身はコミットせず、文書に本文を引用しない（集計値だけ、N1）。テストに使う文は自作の短文だけ。
- 範囲外（INTENT § Scope: out）：入力済み文節を IME が知り得る単位（エンジン文節・判定回数・打鍵数）で数えること、流し終わった文節の書き換え、sweet-ime の変更・フォーク、英日の判別、打ち間違いの補正、本人の文章での測定と学習効果の評価、表記ゆれを正解とみなす判定、IME への組み込み、流れた文節の呼び戻し、`ZenzReranker`、外部 API での推論、コーパス・辞書・モデル・派生物のコミット、sweet-ime 内の開発手順文書の採用、判定対象の絞り込み（SYNTHESIS § 判定対象の絞り込み）。どのタスクにも入れない。

## Wave 1 — risk burn-down（と walking skeleton）

Goal: 計画を崩しうる前提を先に確かめ、新規則を samples で端から端まで通す。(1) 一致の柵（T001）：規則の分岐を入れる前に、base `476a1f6` の打鍵単位 samples の `eval` の `metrics.csv`（時間の列を空に）を `tests/fixtures/m002-samples-keystroke-metrics.csv` に固定し、それと一致する資産要テストを立てる。同時にエンジンの判定要求 `Request` に右の読みの切り位置 `cut` を足し（`None` なら従来どおり）、両 fixture の一致が崩れないことを示す。(2) 新規則の核（T002）：`rule = "m003"|"m002"`・`right_reading = "preedit"|"completed"` と `--rule`・`--right-reading`、正解文節の終わりと `done` による右の入力済み正解文節の数（E1・E2）、流す時点で決める流しの関数（E3・E5・E6）、`steps.jsonl` の `flushes`、`--rule m002` の両 fixture 一致、samples での SC1 の不変条件。(3) 右の読みの既定の決定（T003）：両案を Tatoeba の先頭 500 採用文（`--sweep-limit 500` と同じ部分集合）で走らせ、U1 の規則（誤確定率の低いほう、Wilson 区間が重なれば `preedit`）で既定を決めて `config/default.toml` と文書に記録する。部分集合の実行は task Verify に入れない。失敗した場合：`--rule m002` で fixture が一致しなければ規則の分岐の作りを見直す（M002 の本体に触れない）、`completed` の切り位置がエンジンで実現できなければ止めて報告する（sweet-ime を変えない）、部分集合の実行が README 値の 2 倍以上遅い速度実測になれば止めて報告する。
Review depth: full

## Wave 2 — 文書と公開例文での測り直し

Goal: 規則の文書化と公開例文の結論を出す。T004 が README の決定・切り離しの説明を新規則と `rule = "m002"` の選択肢・`right_reading` の既定・正解境界で数える近似に合わせ、`docs/sweet-ime-gaps.md` に sweet-zenz の左文脈 40 文字の制限を書き、`scripts/check-docs.sh` で固定する。T005 がその上で Tatoeba 5000 行（M002 と同じ sha256）を新規則の主設定（打鍵単位、`--sweep-limit 500`）で測り、`docs/public-corpus.md` を M003 の結果・M002 規則と M001 方式の比較表・N3 の注記で書き直し、文書監査 #11・#12 を README に反映し、SC6 の検査を通す。
Review depth: full

## Surface contract

### CLI（tacitype sim・eval・learn の規則の選択） — T002

Criteria: SC2
Entry: devShell の中の `target/release/tacitype sim|eval|learn [--rule m003|m002] [--right-reading preedit|completed] [--step keystroke|bunsetsu] …`（既定は `config/default.toml` の `rule = "m003"` と `right_reading`）と、設定ファイルのトップレベルのキー `rule`・`right_reading`
States: empty — `rule`・`right_reading` を書かない設定ファイルは既定（`m003`・`right_reading` の既定）として読み、正解文節 0 の入力は 0 件として終わる。loading — モデルと辞書の読み込み中は何も書かず、eval は主設定の進捗（`eval: main i/n 文`）と設定点の進捗を標準エラーに出す。error — `--rule` や `--right-reading` に未知の値を渡すと clap が値の一覧を示して非 0、設定ファイルの `rule = "x"` は「設定ファイルの形式が不正です」で非 0。success — sim は要約行（ステップ数・エンジン文節・正解文節）を出し、`run.json` の `config` に `rule` と `right_reading` が載る。`--step bunsetsu --rule m002` の `metrics.csv` は M001 の fixture と、打鍵単位の `--rule m002` は M002 の fixture と、時間の列を除いて一致する
Walkthrough:
1. 新しいワークツリーで `nix develop` に入り、`scripts/fetch-assets.sh` → `cargo build --locked --release` → `target/release/tacitype prep samples` を実行する
2. `target/release/tacitype eval --rule m002 --out out/eval-m002` を実行し、`out/eval-m002/metrics.csv` の `reeval_p95_ms` 以外が `tests/fixtures/m002-samples-keystroke-metrics.csv` と一致し、`out/eval-m002/steps.jsonl` の行に `flushes` がないことを見る
3. `target/release/tacitype eval --step bunsetsu --rule m002 --out out/eval-b` を実行し、`out/eval-b/metrics.csv` の `reeval_p95_ms` 以外が `tests/fixtures/m001-samples-metrics.csv` と一致することを見る
4. `target/release/tacitype sim --out out/sim` を（`--rule` なしで）実行し、`out/sim/run.json` の `config.rule` が `m003`、`config.right_reading` が `config/default.toml` の値であることを見る。`--right-reading completed` を付けた sim でもエラーなく終わることを見る
5. `target/release/tacitype sim --rule nope` と、`rule = "x"` に書き換えた設定ファイルの写しを `--config` に渡した sim で、エラーの表示と非 0 の終了を見る

### 評価出力（steps.jsonl・metrics.csv・run.json） — T002

Criteria: SC1
Entry: `target/release/tacitype sim --out out/sim`・`tacitype eval --out out/eval`・`tacitype learn --out out/learn`（既定の新規則）が書く `steps.jsonl`（流しの記録 `flushes`）・`log.jsonl`・`metrics.csv`・`run.json`・`hold.csv`・`compare.csv`・`sets.json`
States: empty — 流しのなかった打鍵の行には `flushes` がなく、早期確定 0 件の指標は空欄（NaN を書かない）。loading — eval は主設定の進捗を標準エラーに出し、途中で止めた実行では新しい `metrics.csv`・`run.json` が現れない（M002 のまま）。error — 判定器の返り値が preedit を覆わない・切り位置が読みの外なら文と打鍵の番号を示して非 0（黙って続けない）。success — 新規則の `steps.jsonl` では、流れたエンジン文節がそれぞれちょうど 1 回、その `flushed_step` と同じ `step` の行の `flushes` に `start`・`end`・`right_done`・`margin`・`forced` 付きで載り、強制でない流しはすべて `right_done >= hold` かつ `margin >= threshold_nats` である。`metrics.csv` の列の名前と順は M002 と同じ
Walkthrough:
1. samples で `target/release/tacitype sim --out out/sim` を実行し、`out/sim/steps.jsonl` の `flushes` を集め、`forced: false` の項目がすべて `right_done >= 3` かつ `margin >= 3.0` であること、項目の総数が `out/sim/log.jsonl` の行数と同じで `forced` の値も一致することを見る
2. `out/sim/log.jsonl` を開き、強制でない文節の `decided_step` がその `flushed_step` と同じで、強制で流れた文節の `force_reason` が句点類・段落末・文脈の切れ目のどれかであることを見る
3. `target/release/tacitype eval --out out/eval` を実行し、`out/eval/metrics.csv` のヘッダーが M002 の打鍵単位のヘッダー（`METRICS_HEADER_KEYSTROKE`）と同じであること、`out/eval/hold.csv` の `detected_in_grace` が 0 であることを見る
4. `target/release/tacitype learn --out out/learn` を実行し、`out/learn/sets.json` の即決定語の件数を見る（0 なら T002 の Log にその理由が記録されていること）
5. `cargo test --release --test sim_flush_rule --test sim_flush_samples -- --include-ignored --test-threads=1` が通ることを見る

### README と docs/ — T005

Criteria: SC3, SC4, SC5, SC6
Entry: リポジトリ直下の `README.md` と、そこからリンクされる `docs/public-corpus.md`・`docs/sweet-ime-gaps.md`・`docs/calibration.md`、文書の検査 `scripts/check-docs.sh`
States: empty — 公開例文を取得していない読者でも、samples だけで一通り動かせる節が残る。loading — 時間のかかる手順（公開例文の主設定 eval、部分集合の掃引）に M003 の実測に基づく所要時間・メモリの目安と、測定時の負荷の有無と進捗の見方を書く。error — よくある失敗（Wayback の sha256 不一致、出力先がリポジトリ内、check-privacy の差分、`git status` が空でない、`--rule` の値の誤り）と対処を書く。success — README の手順どおりに新規則と `--rule m002` を選んで動かせ、`docs/public-corpus.md` に M003 の結果と比較表と N3 の注記が載り、`scripts/check-docs.sh` が `check-docs: ok` を返す
Walkthrough:
1. README の「背景」と `tacitype sim` の節を読み、決定・切り離しの説明が SC1 の新規則（右の入力済み正解文節 `hold` 個以上と、同じ判定での閾値・一致・保留条件。満たさなければ流れず、流すまで表記は変わってよい）になっていて、`rule = "m002"`・`--rule m002` で M002 の規則を選べること、`--step bunsetsu --rule m002` で M001 方式を再現することが書かれていることを見る
2. `docs/sweet-ime-gaps.md` を開き、sweet-zenz が左の文脈を直近 40 文字に切り詰めること（`MAX_CONTEXT_CHARS`、crates/zenz/src/lib.rs:25、aff073b）と、そのため設計の「左は文頭から」と長い文で一致しないことが書かれていること、README の左の文脈の説明がこれと矛盾しないことを見る（N4）
3. `docs/public-corpus.md` を開き、新規則の主設定の採用文数・正解文節数・早期確定数と率・誤確定率と Wilson 95 % 区間・文末正解率・確定遅れ打鍵数・強制的に流れた割合・再評価時間 p95・実行時間、M002 規則（打鍵単位）と M001 方式（文節単位）を並べた比較表、E8・E9 どおりの結論の文言、掃引に使った文数、「入力済みの文節を正解の文節境界で数えている（IME が知り得ない楽な近似）」注記（N3）、右の読みの 2 案の節があることを見る
4. README の「CPU 名・AVX2/FMA の有無・スレッド数は CSV に記録される」の箇所に、`threads` が `available_parallelism` の値で sweet-zenz の推論プールの本数とは限らないことが書かれ（#11）、公開例文の所要時間とメモリの目安が実測と負荷の有無で書かれている（#12）ことを見る
5. `scripts/check-docs.sh` を実行して `check-docs: ok` を見る。続けて project verify（`scripts/fetch-assets.sh`、全テスト、`scripts/sample-run.sh`、`scripts/check-docs.sh`、`scripts/check-privacy.sh`）を実行し、終わった後に `git status --porcelain` が空で、`git ls-files` に例文・派生物・`out/` のファイルがないことを見る

## Intent coverage

| Criterion | Task | Acceptance |
|-----------|------|------------|
| SC1 | T002 | AC1 |
| SC1 | T002 | AC2 |
| SC1 | T002 | AC3 |
| SC1 | T002 | AC4 |
| SC2 | T002 | AC10 |
| SC2 | T002 | AC11 |
| SC3 | T005 | AC1 |
| SC3 | T005 | AC2 |
| SC4 | T004 | AC1 |
| SC4 | T004 | AC2 |
| SC4 | T005 | AC3 |
| SC5 | T005 | AC4 |
| SC6 | T005 | AC6 |

## Held-out checks

| Edge | Task | Test |
|------|------|------|
| E1 | T002 | tests/sim_flush_rule.rs |
| E2 | T002 | tests/sim_flush_rule.rs |
| E3 | T002 | tests/sim_flush_rule.rs |
| E5 | T002 | tests/sim_flush_rule.rs |
| E6 | T002 | tests/sim_flush_rule.rs |

## Dependency notes

- T002 → T001：(a) `Request.cut`（Interface contract「判定要求の切り位置」）を T002 の `right_reading` が使う。(b) `src/sim/mod.rs` の重なり（T001 は `Request` のリテラルに `cut: None` を足すだけ）。(c) T002 は `tests/sim_keystroke_compat.rs`（T001 が作る）に `--rule m002` と `flushes` の不在の検査を足す。レビューでは T001 の landing 後にだけ `tests/fixtures/m002-samples-keystroke-metrics.csv` と `Request.cut` が存在する。
- T003 → T002：`--right-reading preedit|completed`・`RightReading`・設定キー `right_reading`（Interface contract「規則の設定と CLI」）で両案を走らせ、`src/sim/config.rs` の `#[default]` と `config/default.toml` の値を決定どおりに直す（ファイルの重なり）。
- T004 → T002：README に書く `--rule`・`--right-reading`・`rule`・`right_reading` のキー、`steps.jsonl` の `flushes` のフィールド、hold.csv の検出列が新規則で 0 になること（Interface contract「規則の設定と CLI」「流しの記録」）。T004 → T003：README に書く `right_reading` の既定（landed effect。T003 の landing 後に `config/default.toml` の値と `docs/public-corpus.md` の「## 右の読みの 2 案（部分集合）」の `既定:` 行がそろう）。
- T005 → T003：`docs/public-corpus.md` の重なり。T005 は T003 の節（Interface contract「右の読みの 2 案の節」）を残して書き直し、T003 の Verify（`tests/right_reading_doc.rs`）も通す。T005 → T004：`README.md`・`scripts/check-docs.sh` の重なり（T004 が規則の説明と検査を足した後に、T005 が #11・#12 と公開例文の値の参照を足す）。T005 の測定は T002 の新規則の既定（`rule = "m003"`）と T003 の `right_reading` の既定を使う（T003 経由で到達）。
- 速度の停止規則（INTENT § Constraints の文言どおり）：「速度実測が README 値の 2 倍以上遅い」とき（`tacitype bench` の比が 2.0 以上）だけ止めて NEEDS-ORCHESTRATOR で報告する。再評価時間 p95 50 ms は目安で停止条件ではない。所要時間（主設定は約 1.5〜2.3 時間の見込み）も停止条件ではない（LESSONS.md 002 行）。

## 計画上の解釈とリスク（レビュー向け）

- 右の読みの `preedit` 案（SYNTHESIS「切り詰めずに preedit 全体で判定」）は、`Request.cut = Some(preedit.len())` で実現する。エンジンは切り位置が読みの末尾なら全文の判定を使うので、案 B の「十分大きな `right_context` を渡す」と同じ結果になる（`i + r` のあふれも避けられる）。SYNTHESIS の括弧書き「`--rule m002` と `preedit` では `None` で従来どおり」のうち `preedit` の部分は、`None` だと `right_context = 3` の切り詰めが掛かり同じ決定の本文「切り詰めずに」と食い違うため、本文の意味を優先した。`--rule m002` は常に `None`（バイト一致）。
- 数え方：いちばん左のエンジン文節 `tr` の右の入力済み正解文節の数は `#{ j < done : start_j >= tr.end }`（`start_j` は正解文節 j-1 の終わり、j=0 は 0、文の読みのバイト位置）。`done` はその判定の時点（打鍵を読みに足した後）に読みが入りきった正解文節の数。文節単位の駆動では追加済みの正解文節の数（SYNTHESIS § `--step bunsetsu` と新規則の組み合わせ）。
- 句点類の判定では M002 と同じく保留をすべて決定し、次の入力で強制で流す（その判定では流しの条件を評価しない）。段落末・文脈の切れ目は全部流して左の文脈を消す（E4・SC1）。新規則で強制の流しが起きるのはこの 3 つだけ（N2）。
- 部分集合（T003）は `--sweep-limit 500` が使うのと同じ「採用後の先頭 500 文」。eval の主設定は常に全文なので、その 500 文をリポジトリ外の別ファイルに切り出して主設定として走らせる（切り出し方は T003 が Log と文書に書く）。新規則での閾値・`hold` の掃引（SC3）は T005 の主設定 eval の `--sweep-limit 500` の掃引で行う。
- 比較表の M002 規則（打鍵単位）と M001 方式（文節単位）の値は、M002 で同じ入力に対して記録した docs/public-corpus.md の集計値をそのまま使い、出所（M002、base `476a1f6`）と測定時の負荷を書く（SYNTHESIS § 比較表の M002 規則・M001 方式の値の出所）。Tatoeba で再実行するのは新規則の主設定（T005）と右の読みの 2 案の部分集合（T003）だけ。
- Alignment queue（DOCS-AUDIT.md User rulings）：#11・#12（fix-doc、`planned: no`）は T005 が吸収する。Planned 列の更新は orchestrator が行う（planner は DOCS-AUDIT.md を編集しない）。
