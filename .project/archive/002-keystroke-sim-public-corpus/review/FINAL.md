# Final Review — tacitype M002 keystroke-sim-public-corpus

Reviewed HEAD: 089c32eb1183221faf4c056127d40a749b69c2d7
Overall verdict: pass

<!-- 検証用サイドカー（reviewed HEAD のクリーンなチェックアウト）で、devShell の中で
     `scripts/fetch-assets.sh`（キャッシュから）→ `cargo build --locked --release` → `tacitype prep samples` を実行した後に
     各 Walkthrough を行った。project Verify は再実行せず、final-gap-1.md と
     .project/build/verify-ledger.jsonl の 089c32e の記録（exit 0）を引用する。
     公開例文のキャッシュ（~/.cache/tacitype/corpus/tatoeba）は集計値と sha256 だけを読み、本文は引用していない。
     final-gap-1（project Verify）・final-gap-2・final-gap-3 はいずれも pass。 -->

## Success criteria

### SC1 — `tacitype sim`・`eval`・`learn` が既定で打鍵単位で進む：正解文節の打鍵列（`prep` の `keys`）を 1 打鍵ずつ入力として与え、打鍵ごとに preedit の読み（かなに変換済みの部分）を更新し、読みが変わった打鍵の後に判定と決定・流しの規則を適用する。`steps.jsonl` の各行に打鍵の通し番号・入力した打鍵・その時点の読み・未変換のローマ字が載り、サンプルで実行するとステップ数が正解文節数より多く、打鍵総数と一致する。

- **Verdict**: met
- **Surface**: CLI（tacitype sim・eval・learn と公開例文の取得・変換手順）
- **Check**: Walkthrough 1–3・5 を実施：`target/release/tacitype prep samples` → `target/release/tacitype sim --out out/sim`（既定設定、`--step` なし）。`python3 -I` で out/sim/steps.jsonl・gold.jsonl・log.jsonl・out/prep/corpus.jsonl を数えた。`target/release/tacitype sim --step nope`、空ファイルを `--romaji` に渡した sim。held-out E1・E2 は PLAN.md `## Held-out checks` の tests/sim_keystroke.rs の記録済み出力（verify-ledger.jsonl の 089c32e、project Verify）を引用。eval・learn の既定の打鍵単位は `target/release/tacitype eval --out out/eval` の metrics.csv（`step=keystroke`）で確認し、learn は ledger の sample-run 出力と final-gap-2 を引用
- **Observed**: sim は「sim: model xsmall / 文 90 / ステップ 3773 / エンジン文節 779 / 正解文節 480」で exit 0。steps.jsonl は 3773 行（gold.jsonl 480 行より多い）で、corpus.jsonl の全 `keys` の文字数合計 3773 と一致。全行に `step`・`key`・`kana`・`pending`・`judged` があり、`step` は 0..3772 の通し番号。判定 2153 行・判定なし 1620 行（判定なしの `elapsed_us` はすべて 0）。前の打鍵と `kana` が同じ行 1464 行は全部 `judged: false`（判定された行は 0）。`pending` が空でなく `judged: true` の 111 行は、すべて重ね子音（`tt`・`dd`・`kk` など）や `n`＋子音で読みが伸びた打鍵（キーと pending が同じ子音）で、E1・E2 の「読みが変わった打鍵で判定」の規則どおり（Walkthrough 2 の「pending が空でない行は judged: false」は、読みが伸びない打鍵についての記述として満たされる）。E1：`partial_romaji_is_not_judged_and_never_reaches_the_engine ... ok`（`k`/`ky` は判定なし・読み不変、`n` の保留と `nn`、エンジンへの読みに ASCII なし）。E2：`doubled_consonant_across_a_bunsetsu_boundary_belongs_to_the_previous_bunsetsu ... ok`（1 打鍵目は未変換、2 打鍵目で前の文節の「っ」、`complete_step` が次の文節の 1 打鍵目）。N5：判定は読みが変わった打鍵ごとに起き（上の 2153/1464 の数え）、log.jsonl の決定 778 区間のうち 156 区間は、その区間の末尾を含む正解文節の `complete_step` より前の打鍵（打ちかけ）で決定され、強制でない流し 46 区間も文節の途中で起きて数えられている。文節ごとにまとめて判定する形ではない。エラー：`--step nope` は「invalid value 'nope' … [possible values: keystroke, bunsetsu]」で rc=2、空の `--romaji` は「エラー: ローマ字表 … に有効な行がありません」で rc=1。eval の metrics.csv は `step` 列が `keystroke`（既定）、learn の compare.csv も打鍵の列を持つ（final-gap-2）
- **Reference**: src/sim/mod.rs:548-602（打鍵の駆動と記録）、config/default.toml:2（`step = "keystroke"`）、tests/sim_keystroke.rs（E1・E2）、.project/build/verify-ledger.jsonl（089c32e）、.project/review/wave-1.cycle1.md（T001/AC1–AC4）、/home/yuta/Documents/tacitype/tacitype-gsd-path/.project/review/final-gap-2.md
- **Finding**: none
- **Fix direction**: none

### SC2 — `eval` の指標表（`metrics.csv`）に打鍵ベースの指標を加える：正解文節の最後の打鍵から、その文節の全文字が流れるまでに打った打鍵数（確定遅れ打鍵数）の平均・中央値・p95、句点類・改行・段落末で強制的に流れた文節の割合、平均 preedit 長（かな文字数と打鍵数）。M001 の既存の列（早期確定率、誤確定率、文末の正解率、再評価時間 p95 など）は名前と定義を変えずに残り、早期確定・誤確定の数え方は正解側の文節単位のまま。

- **Verdict**: met
- **Surface**: 評価出力（CSV・グラフ・run.json）
- **Check**: Walkthrough 1–2 を実施：`target/release/tacitype eval --out out/eval 2> out/eval.stderr`。metrics.csv の先頭 20 列のヘッダーを tests/fixtures/m001-samples-metrics.csv のヘッダーと `diff`。held-out E4 は PLAN.md `## Held-out checks` の tests/eval_keystroke_metrics.rs の記録済み出力（verify-ledger.jsonl の 089c32e）を引用。値の独立な数え直しは final-gap-2 を引用
- **Observed**: 標準エラーに `eval: main 90/90 文` と設定点の進捗（`eval: tradeoff 7/17` など）。metrics.csv は 27 列で、先頭 20 列は M001 と同じ名前・順（diff なし、FIRST20_SAME）、末尾に `step,lag_keys_mean,lag_keys_median,lag_keys_p95,forced_flush_share,mean_preedit_kana,mean_preedit_keys`。main 行は `gold_bunsetsu 480, early_flushed 64, early_wrong 7, …, step keystroke, lag_keys_mean 16.9, median 18, p95 35, forced_flush_share 0.8666666666666667, mean_preedit_kana 10.886562417174662, mean_preedit_keys 19.465677179962896`。早期確定・誤確定は正解文節 480 を分母・単位に数えている（早期確定率 64/480=13.33%）。E4：`a_partly_flushed_bunsetsu_counts_when_its_rest_flushes ... ok`（一部だけ先に流れた文節は残りが流れた時点で数え、最後の打鍵で流れたら 0）と `period_and_paragraph_end_flushes_are_in_the_distribution_and_the_share ... ok`（強制で流れた文節も分布に入り、割合を別列に出す）。final-gap-2 が出力から独立に数え直した lag・forced share・平均 preedit 長は metrics.csv と全桁一致。既存列の定義維持は SC3 の文節単位の一致でも確かめた
- **Reference**: src/eval/metrics.rs:122-151、tests/eval_keystroke_metrics.rs（E4）、.project/build/verify-ledger.jsonl（089c32e）、.project/review/wave-2.cycle1.md（T004/AC1–AC2）、/home/yuta/Documents/tacitype/tacitype-gsd-path/.project/review/final-gap-2.md
- **Finding**: none
- **Fix direction**: none

### SC3 — M001 の文節単位の進め方を設定（`step = "bunsetsu"`、CLI `--step bunsetsu`）で選べ、`samples/` で文節単位を選んだ `eval` の `metrics.csv` は、時間の列を除いて M001（base 28f6ad0）の出力と一致する。

- **Verdict**: met
- **Surface**: CLI（tacitype sim・eval・learn と公開例文の取得・変換手順）
- **Check**: Walkthrough 4 を実施：`target/release/tacitype eval --step bunsetsu --out out/eval-b` の後、`diff <(cut -d, -f1-18,20- out/eval-b/metrics.csv) <(cut -d, -f1-18,20- tests/fixtures/m001-samples-metrics.csv)`（19 列目が `reeval_p95_ms`）。out/eval-b/steps.jsonl の `key`・`kana` の有無を数えた。設定ファイルの `step = "bunsetsu"` は tests/sim_bunsetsu_compat.rs の記録済み出力を引用
- **Observed**: rc=0、diff の出力なし（MATCH）。main 行は `480,87,2,393,451,0.18125,0.022988505747126436,…,13.23125,<時間>,5` で fixture と時間の列以外が一致。steps.jsonl 480 行で `key`・`kana` を持つ行は 0。ledger に `bunsetsu_eval_matches_m001_except_the_time_column ... ok`（`--step bunsetsu` と `step = "bunsetsu"` の設定の両方を照合）。fixture が M001 のコードから作られたこと（`git diff 28f6ad0 c4c9129 -- src config samples Cargo.toml Cargo.lock` が空）は wave-1 レビューが確認済み
- **Reference**: tests/fixtures/m001-samples-metrics.csv、tests/sim_bunsetsu_compat.rs:72-105、.project/review/wave-1.cycle1.md（T001/AC5）、.project/build/verify-ledger.jsonl（089c32e）
- **Finding**: none
- **Fix direction**: none

### SC4 — 公開例文の測定が README の手順どおりにできる：Tatoeba の日本語文（research が固定する取得元とスナップショット）をリポジトリ外に取得し、1 行 1 文のテキストに変換して `prep` に渡す手順がスクリプトまたは README のコマンドとして書かれている。主設定（打鍵単位）での `eval` の結果が `docs/public-corpus.md` に記録され、そこには入力ファイルの sha256、採用文数と除外文数（理由別）、正解文節数、早期確定数、早期確定率、誤確定率とその 95% 信頼区間（Wilson）、確定遅れ打鍵数、実行時間、M001 方式（文節単位）との比較が載る。早期確定が 600 文節に満たない場合や信頼区間の上限が 0.5% 以上の場合は、「0.5% 未満とは言えない」とそのまま書く。

- **Verdict**: met
- **Surface**: README と docs/
- **Check**: Walkthrough 2–3 を実施：README.md「公開例文で測る」と docs/public-corpus.md を読んだ。`scripts/fetch-tatoeba.sh` を自作 fixture（tests/fixtures/tatoeba-mini.tsv を bzip2 したもの）で `--input` に渡して実行（固定 sha256 との不一致、`TACITYPE_TATOEBA_SHA256` 上書きで `--lines 2`）、`scripts/fetch-tatoeba.sh --out out/x`。キャッシュの `sha256sum ~/.cache/tacitype/corpus/tatoeba/{jpn_sentences.tsv.bz2,tatoeba-jpn-5000.txt}`、キャッシュの eval-keystroke・eval-bunsetsu の metrics.csv・run.json・prep/corpus.summary.json の集計値を docs の表と照合し、Wilson 区間を `python3 -I` で再計算。通信なし
- **Observed**: README:251-278 に取得 → `tacitype prep "$DIR/tatoeba-jpn-5000.txt"` → `tacitype eval`（打鍵単位と `--step bunsetsu`）のコマンド、出典 Tatoeba・CC BY 2.0 FR・本文を同梱しないこと、docs/public-corpus.md へのリンク。スクリプトは sha256 不一致で rc=1・テキストを書かず、上書き時は `bz2_sha256`・`text_sha256`・`lines 2`・`text …/tatoeba-jpn-2.txt` の 4 行を出し 2 行のテキストを書く。リポジトリ内の `--out out/x` は「is inside the repository working tree」で rc=1・何も作らない。キャッシュの bz2 sha256 `2aa65d2d…8af373` はスクリプトの固定値・docs と一致、テキスト sha256 `9dc1d2ae…5affb`（5000 行）も docs と一致。docs の要約の表は sha256、採用 5144・除外 496（disallowed_char 496、他 0）、正解文節 26149、早期確定 1730、早期確定率 6.62%、誤確定率 7.98%、Wilson 6.79%–9.35%、確定遅れ打鍵数 平均 21.94・中央値 19・p95 61、実行時間 main 4135.0 秒・全体 4665.1 秒、文節単位との比較（2989 件・2.84%・2.31%–3.50%）を載せ、キャッシュの metrics.csv・run.json・summary の値と一致（再計算した Wilson は 6.79/9.35%、2.31/3.50%）。結論はどちらも「0.5% 未満とは言えない」（上限 ≥0.5%）。N2：docs/public-corpus.md:6-11 に「他人の書いた代わりのコーパスでの値で、ユーザー本人の文章での結果ではない。方式の最終結論としては扱わない」「学習効果は測っていない」「本人の文章での測定は未了」、結論の節 :102 にも同旨、README:275-277 にも同じ 3 点が明記されている。N2 の Detail を満たす。本文は引用されていない（追跡ファイル 115 件に 8 文字以上の Tatoeba の行を含むものは 0、自作 fixture 10 行は実データに 0 件）
- **Reference**: README.md:249-278、docs/public-corpus.md:1-172、scripts/fetch-tatoeba.sh、tests/public_corpus_doc.rs（`wilson_interval_and_conclusion_follow_the_rules ... ok`、ledger 089c32e）、.project/tasks/T005-public-corpus-measurement.md の Log、/home/yuta/Documents/tacitype/tacitype-gsd-path/.project/review/final-gap-3.md
- **Finding**: none
- **Fix direction**: none

### SC5 — 公開例文の規模で実行が完走する：主設定の `eval` を早期確定 600 文節以上が得られる文数で走らせ、進捗が標準エラーに出て、所要時間が `run.json` と `docs/public-corpus.md` に記録される。比較用の掃引（保留数・読点・右文脈・閾値）は、文数の上限を指定する CLI オプションで部分集合に絞って走らせられ、絞った場合は使った文数が出力に載る。

- **Verdict**: met
- **Surface**: 評価出力（CSV・グラフ・run.json）
- **Check**: Walkthrough 1–6 を実施：samples で `target/release/tacitype eval --out out/eval`、`target/release/tacitype eval --sweep-limit 10 --out out/eval10`、run.json を読んだ。Walkthrough 5：out/eval の metrics.csv・run.json の sha256 を控え、`set -m` で job control を有効にして同じ出力先で eval を起動し、標準エラーに `eval: tradeoff 3/17` が出た時点で `kill -INT`、その後 `sha256sum -c` と `ls -la out/eval | grep -i tmp`。held-out E11 は PLAN.md `## Held-out checks` の tests/eval_atomic.rs の記録済み出力（ledger 089c32e）。公開例文の規模はキャッシュの eval-keystroke の run.json・keystroke.stderr・keystroke.stdout と docs/public-corpus.md で確認
- **Observed**: samples：標準エラーに `eval: main 90/90 文`。run.json に `elapsed_s 167.19`・`main_elapsed_s 32.54`・`sweep {limit 500, sentences 90}`、標準出力に「掃引: 先頭 90 文（上限 500）」。`--sweep-limit 10` では run.json `sweep {limit 10, sentences 10}`、標準出力「掃引: 先頭 10 文（上限 10）」、hold.csv は 3 行のデータ。E11：最初の試行は非対話 bash の背景ジョブが SIGINT を無視したため止まらず（製品の不具合ではない）、`set -m` での再試行で rc=130（SIGINT）、控えた metrics.csv・run.json は「完了」（バイト一致）、一時名のファイルは残らない。ledger に `a_run_that_fails_in_the_sweep_leaves_no_metrics_or_run_json ... ok`、`a_failed_run_keeps_the_previous_files_and_a_rerun_replaces_them ... ok`、`metrics_and_run_json_are_written_after_the_sweep_outputs ... ok`。公開例文：主設定は採用 5144 文で早期確定 1730（≥600）、keystroke.stderr に `eval: main 5100/5144 文`・`eval: main 5144/5144 文` の進捗、run.json に `elapsed_s 4665.13`・`main_elapsed_s 4135.04`・`sweep {limit 500, sentences 500}`・`steps 222949`、docs/public-corpus.md の表と「速度と実行時間」に同じ所要時間。N8：docs/public-corpus.md:135-159「掃引は先頭 500 文（`--sweep-limit 500`…）で走らせた打鍵単位の値で、上の主設定（全 5144 文）の数字とは別物」「部分集合の値は全文の値の代わりにならない」、表の `sweep_sentences 500`、標準出力「掃引: 先頭 500 文（上限 500）」と「…この 90 文で数えた値で、主設定の指標とは別です」の注記があり、掃引の文数が出力と docs に載って主設定と区別されている。N8 の Detail を満たす。参考：主設定の reeval_p95_ms 119.41 は INTENT § Constraints の目安 50 ms を超えるが、docs に原因（preedit 長）とともに記録され、停止規則（bench 比 2 倍以上）は比 0.91 で発動していない（T005 Log の Orchestrator answer）。SC5 の文言の対象外
- **Reference**: src/eval/mod.rs（run_eval・原子的な書き込み）、src/output.rs、src/cli.rs:89-91（`--sweep-limit`）、tests/eval_atomic.rs（E11）、docs/public-corpus.md:115-159、.project/build/verify-ledger.jsonl（089c32e）、.project/review/wave-2.cycle1.md（T004/AC3–AC5）
- **Finding**: none
- **Fix direction**: none

### SC6 — 文書が裁定どおりに直っている：`docs/sweet-ime-gaps.md` のパスが `crates/engine/src/converter/lattice.rs`、行番号が `converter.rs` L200–203（`set_english_words`）・L214–217（`configure`）になる（#7・#8）。README の zenz v3.1 のライセンス記述に、固定した HF commit のモデルカードを出典として書く（#5）。README の「打鍵を再現する」は SC1 の動作と一致する説明になり、文節単位の選択肢（SC3）も書かれる。`scripts/check-docs.sh` が ok を返す。

- **Verdict**: met
- **Surface**: README と docs/
- **Check**: Walkthrough 1・4・5（check-docs まで）を実施：README.md:14-25・:320-326 と docs/sweet-ime-gaps.md:15-20・:48-51 を読み、`nix develop -c scripts/check-docs.sh`
- **Observed**: docs/sweet-ime-gaps.md:19 が `crates/engine/src/converter/lattice.rs` L982–1047、:50 が `crates/engine/src/converter.rs` L200–203（`set_english_words`）・L214–217（`configure`）。README:324-325 の zenz v3.1 xsmall・small の行が CC BY-SA 4.0 の出典として固定 HF commit `a728931c…`・`344612e3…` のモデルカード URL（`…/blob/<commit>/README.md`）を挙げる。README:18-24 は「1 打鍵ずつ入力し、打鍵ごとに preedit の読みを伸ばす。打ちかけのローマ字は未変換のまま残しエンジンに渡さない。読みが変わった打鍵の後にだけ判定し…`judged` が `false`…文節の途中での決定・流しも起きて数えられる」と SC1 の観測した動作に一致し、`step = "bunsetsu"`／`--step bunsetsu` の選択肢も書く。`check-docs: ok`、rc=0
- **Reference**: README.md:14-25、README.md:320-326、docs/sweet-ime-gaps.md:15-20・48-51、scripts/check-docs.sh
- **Finding**: none
- **Fix direction**: none

### SC7 — `scripts/check-privacy.sh` の検査が広がる（#3・#4・#9）：(a) `src/`・`examples/` に `Session`・`simeji` の参照があれば非 0 で落ちる、(b) 依存の木（`Cargo.lock` に載るクレートのソース）にある外部コマンド起動・ソケット通信の箇所を探し、リポジトリに置いた許可リスト（クレート・ファイル・箇所数と、tacitype から届かない理由）と照合し、リストにない箇所があれば非 0 で落ちる。わざと `Session` 参照を足した場合と、許可リストから `simeji.rs` を消した場合に落ちることを、テストまたはスクリプトの自己検査で確かめる。README と `docs/sweet-ime-gaps.md` の検査の説明は、この実際の検査範囲と一致する。

- **Verdict**: met
- **Surface**: scripts/check-privacy.sh
- **Check**: Walkthrough 1–5 を実施：`nix develop -c scripts/check-privacy.sh`；scratchpad に `src/`・`examples/` をコピーして `src/lib.rs` に `use sweet_engine::Session;` を足し `CHECK_PRIVACY_ROOT=<写し> CHECK_PRIVACY_ONLY=code scripts/check-privacy.sh`；`simeji.rs` の行を除いた許可リストの写しで `CHECK_PRIVACY_ALLOWLIST=<写し> CHECK_PRIVACY_ONLY=deps scripts/check-privacy.sh`；`cargo test --locked --release --test check_privacy -- --include-ignored --test-threads=1`；scripts/privacy-allowlist.tsv、README.md:106-129・:281-291、docs/sweet-ime-gaps.md:63-71 を読んだ
- **Observed**: 通常実行は検査 1〜5 が ok（「依存のソースの外部コマンド・通信・動的ロードの箇所は許可リストと一致（11 件）」）で「check-privacy: すべて ok」、rc=0。`Session` を足した写しは「NG src/・examples/ に Session・simeji … の参照があります: src/lib.rs:13:use sweet_engine::Session;」で rc=1。`simeji.rs` を消した許可リストは「NG … 許可リストと一致しません」と `+lib sweet-engine 0.8.6 src/simeji.rs exec_cmd 3` の差分を表示して rc=1。自己検査テスト 6 件（`added_session_reference_fails_the_code_check`・`allowlist_without_simeji_fails_the_deps_check`・`changed_count_fails_the_deps_check`・`commented_session_reference_is_not_counted`・`malformed_allowlist_rows_fail_with_line_numbers`・`unchanged_tree_passes_code_and_deps`）がすべて ok。N3：許可リストは 11 行で、各行が具体的なクレート・版・ファイル（`build.rs`・`src/safe.rs`・`src/plugin/loader.rs`・`src/simeji.rs`）・パターン・箇所数（1〜5）と空でない理由（build.rs はビルド時だけ、libloading/sudachi は設定ファイルを渡さないので DSO を開く分岐に届かない、simeji は Session からだけ呼ばれ検査 3 が Session 参照を禁じる）を持ち、ワイルドカード・ディレクトリ単位の行はない。ワイルドカードの行は `malformed_allowlist_rows_fail_with_line_numbers` が拒否を確かめる。照合は 6 列の完全一致で箇所数の増減でも落ちる（`changed_count_fails_the_deps_check`）。N3 の Detail を満たす。README の検査 1〜5 の説明と「通信について」、docs/sweet-ime-gaps.md:63-71 の説明は、実際の検査（Session・simeji の不使用、依存のソースの外部コマンド・通信・動的ロードの箇所と許可リストの照合、静的照合の限界）と一致する
- **Reference**: scripts/check-privacy.sh:154-167・242-286、scripts/privacy-allowlist.tsv、tests/check_privacy.rs、README.md:106-129・281-291、docs/sweet-ime-gaps.md:63-71、.project/review/wave-1.cycle1.md（T002/AC1）
- **Finding**: none
- **Fix direction**: none

### SC8 — 既存の検査がすべて通る：`cargo test --release -- --include-ignored --test-threads=1`、`scripts/sample-run.sh`、`scripts/check-docs.sh`、`scripts/check-privacy.sh`。公開例文で SC4 を実行した後も、作業ツリー全体を探索範囲として `git status --porcelain` の出力が空で、`git ls-files` に例文のテキスト・その派生物・`out/` のファイルが含まれない。

- **Verdict**: met
- **Surface**: README と docs/
- **Check**: Walkthrough 5 の project verify 部分は再実行せず、orchestrator の記録（`nix develop -c bash -euo pipefail -c 'scripts/fetch-assets.sh && cargo build --locked --release && cargo test --locked --release -- --include-ignored --test-threads=1 && scripts/sample-run.sh && scripts/check-docs.sh && scripts/check-privacy.sh'`、.project/build/verify-ledger.jsonl の 089c32e）を引用。サイドカーで全 Walkthrough の後に `git status --porcelain | wc -l`、`git ls-files | grep -E '^(out|assets)/'`、`git ls-files | grep -Ei 'tatoeba|jpn|\.jsonl$|^out/|corpus'`、追跡ファイル全体に Tatoeba の行（キャッシュの 5000 行のうち 8 文字以上）が含まれるかの照合（`python3 -I`、本文は表示しない）。`scripts/check-docs.sh`・`scripts/check-privacy.sh` はサイドカーでも実行
- **Observed**: ledger の project Verify は exit_code 0。全テストが ok（失敗 0）、「sample-run: ok — sim・eval・learn の出力 22 件がそろいました」、「check-docs: ok」、「check-privacy: ok git status --porcelain は空」…「check-privacy: すべて ok」（final-gap-1 pass）。サイドカーでは prep・sim・eval・learn 相当の実行と中断の後も `git status --porcelain` は 0 行、`out/`・`assets/` の追跡ファイル 0。名前で拾った追跡ファイルはスクリプト・テスト・src/corpus のソース・パイプラインの台帳・自作 fixture だけで、例文のテキストや派生物はない。追跡ファイル 115 件に Tatoeba の行を含むものは 0、tests/fixtures/tatoeba-mini.tsv の 10 行は実データに 0 件（自作）。公開例文の実データと派生物はリポジトリ外の `~/.cache/tacitype/corpus/tatoeba` にある。サイドカーの check-docs は ok、check-privacy は「すべて ok」
- **Reference**: .project/build/verify-ledger.jsonl（089c32eb1183221faf4c056127d40a749b69c2d7）、/home/yuta/Documents/tacitype/tacitype-gsd-path/.project/review/final-gap-1.md、.gitignore:1-3、scripts/check-privacy.sh:97-102
- **Finding**: none
- **Fix direction**: none
