# Final Review — tacitype

Reviewed HEAD: 7d5bf27c9ca8ddd2a7ff2ca70327704b7f6f1d2f
Overall verdict: pass

<!-- All commands below ran in the verify sidecar (clean checkout of the reviewed HEAD),
     inside `nix develop`, with assets linked from ~/.cache/tacitype by scripts/fetch-assets.sh.
     PLAN.md's project Verify was not re-run: its recorded output is the ledger entry
     .project/build/verify-ledger.jsonl for commit 7d5bf27c9ca8ddd2a7ff2ca70327704b7f6f1d2f
     (exit 0, gap view .project/review/final-gap-1.md: pass). That output contains every
     held-out test listed in PLAN.md § Held-out checks, run at the reviewed HEAD.
     Real-corpus evidence is .project/review/final-gap-2.md (pass); no corpus text is copied here.
     After every sidecar run, `git status --porcelain` in the sidecar was empty. -->

## Success criteria

### SC1 — README の手順どおりに、flake.nix の devShell 内で、sweet-ime を commit `aff073b` に固定した Git 依存（`sweet-engine`・`sweet-zenz`）として `cargo build` が通り、取得手順で `sweet-dictc` による `system.dict`（Mozc OSS辞書＝sweet-ime README 指定リビジョン＋SudachiDict）と zenz v3.1 の xsmall・small のモデルを用意できる。

- **Verdict**: met
- **Check**: `nix develop -c bash -c 'rustc --version; scripts/fetch-assets.sh; scripts/fetch-assets.sh; cargo build --locked --release'`, then `ls -la assets assets/zenz-v3.1-xsmall assets/zenz-v3.1-small`; read Cargo.toml:19-20 and README "必要なもの"/"辞書とモデルの取得"
- **Observed**: rustc 1.95.0 inside the devShell. fetch-assets rc=0 both times; the second run printed 17 `ok (cached)` lines and 0 `fetching` lines. `assets/system.dict` links to the cache entry `system-dict/mozc-1527a4cd…_sudachidict-20261015_sweet-aff073b69154…/system.dict` (built by sweet-dictc from Mozc rev 1527a4cd… + SudachiDict 20261015); `assets/zenz-v3.1-xsmall/` (HF a728931c…) and `assets/zenz-v3.1-small/` (HF 344612e3…) each hold config.json, merges.txt, model.safetensors, vocab.json. `cargo build --locked --release` rc=0. Cargo.toml pins `sweet-engine` and `sweet-zenz` to git sweet-ime rev `aff073b69154d25b11965e54181141508e1abb9c`; the project-Verify ledger output shows `Compiling sweet-engine v0.8.6 (…?rev=aff073b…#aff073b6)` and `sweet-zenz v0.8.6`. The first-fetch path (empty cache) was not re-run here; the cache was produced by this script (pin-named entries), and wave-1 review checked the download/sha256/sweet-dictc logic.
- **Reference**: Cargo.toml:19-20; scripts/fetch-assets.sh; README.md "辞書とモデルの取得"; .project/review/wave-1.cycle1.md T001/AC1–AC2
- **Finding**: none
- **Fix direction**: none

### SC2 — 速度計測コマンドが、xsmall と small それぞれについて `Zenz::score` 採点1回の時間（平均・p95）を表示・記録し、README 記載値（xsmall 約3.4ms、small 約12.4ms）との比を出す。比が 2 倍以上のモデルは警告として目立つ形で表示する。

- **Verdict**: met
- **Check**: `nix develop -c cargo run --locked --release -- bench` and `cat out/bench/bench.csv`; `nix develop -c taskset -c 0 target/release/tacitype bench --model small --out <scratchpad>/bench-slow.csv --fail-on-slow`; E2 held-out test tests/bench_ratio.rs in the project-Verify ledger output
- **Observed**: bench rc=0: xsmall `Zenz::score 1回: 平均 2.907 ms / p95 5.125 ms`, `README 値: 3.4 ms 比: 0.855`; small `平均 11.166 ms / p95 18.422 ms`, `README 値: 12.4 ms 比: 0.901`; `記録: out/bench/bench.csv` with columns score_mean_ms, score_p95_ms, readme_mean_ms, ratio, slow per model. Single-CPU run: small ratio 5.712 printed a separate `警告: small の Zenz::score の平均 70.827 ms は README 値 12.4 ms の 5.712 倍で、2 倍以上です。…（E2）` line (stdout and stderr) and `--fail-on-slow` exited 3. E2 (ratio exactly 2.0 warns, below does not): ledger 7d5bf27 project-Verify output `tests/bench_ratio.rs` — `exactly_two_warns ... ok`, `below_two_does_not_warn ... ok`, `above_two_warns ... ok`, `ratio_is_measured_mean_over_readme_mean ... ok` (7 passed); code `is_slow(ratio) = ratio >= 2.0` (src/bench.rs:79-80).
- **Reference**: src/bench.rs:26,79-80,229; tests/bench_ratio.rs; .project/build/verify-ledger.jsonl (7d5bf27…, also 9e509610 T001 receipt)
- **Finding**: none
- **Fix direction**: none

### SC3 — 前処理コマンドが、引数で指定したテキスト（リポジトリ外のパス可、複数ファイル・ディレクトリ可）を読み、1行1文の JSONL を出す。各文は入力順の位置、段落番号（改行ごとに段落が変わる）、正解文節の列（各文節の表記・かなの読み・ローマ字の打鍵列）を持つ。打鍵列はローマ字表の設定ファイルから作り、既定表は一般的IMEの打ち方（「ん」は子音の前で `n`、母音・や行・な行の前と末尾で `nn`／「っ」は次の子音を重ね、続かなければ `xtu`／「ー」は `-`）。除外した文の件数と理由別内訳を表示する。

- **Verdict**: met
- **Check**: `CORPUS=<scratchpad>/extcorpus scripts/sample-run.sh` (a copy of samples/ outside the repo: a directory with two files and a subdirectory), then read `out/prep/corpus.jsonl` and `out/prep/corpus.summary.json`; held-out tests E4/E5/E6 in the project-Verify ledger output
- **Observed**: prep printed `入力ファイル: 3`, `採用した文: 90 （正解文節 480）`, `除外した文: 5` with the breakdown `disallowed_char: 5 / no_reading: 0 / romaji_mismatch: 0 / surface_mismatch: 0 / unmapped_kana: 0`. Each JSONL line has `file`, `index`, `paragraph`, `context_break`, `text`, `bunsetsu[{surface, reading, keys}]` (39 distinct paragraph numbers over 90 sentences); the summary lists the 3 external files in name order including `sub/03-kisetsu.txt`. Romaji table is `config/romaji.tsv` (`--romaji` option). E4 (default romaji examples): ledger 7d5bf27 `tests/prep_romaji.rs` — `e4_examples_with_default_table ... ok`, `n_before_na_row_and_vowel_uses_nn ... ok`, `sokuon_doubles_next_consonant_or_falls_back ... ok`, `punctuation_and_long_vowel_round_trip ... ok`, `replaced_table_changes_the_keys ... ok` (7 passed). E5 (disallowed characters drop the whole sentence, counted by reason): `tests/prep_filter.rs` — `each_disallowed_category_is_rejected ... ok`, `excluded_sentence_is_dropped_whole_not_trimmed ... ok`, `excluded_sentences_are_counted_and_allowed_ones_kept ... ok`, `allowed_characters_pass ... ok` (4 passed). E6 (blank lines are paragraph breaks only; empty and all-excluded files continue): `tests/prep_cli.rs` — `outside_repo_inputs_blank_lines_empty_and_excluded_files_and_order ... ok` (10 passed). Real corpus outside the repo (final-gap-2.md): prep rc=0, 50 kept / 264 excluded, all disallowed_char.
- **Reference**: src/corpus/; config/romaji.tsv; tests/prep_romaji.rs; tests/prep_filter.rs; tests/prep_cli.rs; .project/build/verify-ledger.jsonl (7d5bf27…); .project/tasks/T002-corpus-prep.md (log-only receipt)
- **Finding**: none
- **Fix direction**: none

### SC4 — 変換呼び出し層が、確定済みの左文脈と preedit 全体の読みを受け取り、`Converter::convert` で上位候補を出し `Zenz::score` で採点して、文節ごとの第一候補と確信度（上位候補どうしの対数確率の差と、下書き第一候補との一致）を返す。`ZenzReranker` を使わない：探索範囲はリポジトリで追跡されている全 `*.rs` と `Cargo.toml`、確認は `git grep -n ZenzReranker -- '*.rs' 'Cargo.toml'`、出力が空なら不使用。

- **Verdict**: met
- **Check**: `git grep -n ZenzReranker -- '*.rs' 'Cargo.toml'`; `git grep -nE "\.convert\(|Zenz::|\.score\(|configure\(" -- src/engine`; read `out/sim/log.jsonl` from the sample run; held-out E9 test in the project-Verify ledger output
- **Observed**: the git grep printed nothing (rc=1) — no ZenzReranker. src/engine/mod.rs calls `converter.convert(reading, boundaries, n)` (mod.rs:210, 232), `Zenz::prompt(reading, left_context)` (mod.rs:238) and `self.zenz.score(prompt, cands)` (mod.rs:186, 193, 242), with `configure(false, false)` (mod.rs:142). Log records carry per-segment `surface`, `candidates` and `hold_reasons` (threshold/disagreement derived from the margin and draft agreement). E9 (paragraph start with empty left context, and a one-bunsetsu preedit, still return a top candidate and confidence): ledger 7d5bf27 `tests/engine_model.rs` — `paragraph_start_and_single_segment ... ok` (11 passed, includes `fixed_boundaries_hold`, `decided_surface_is_kept_even_when_nbest_0_differs`); `tests/engine_logic.rs` 12 passed (`margin_never_nan`, `decided_mask_and_agree`).
- **Reference**: src/engine/mod.rs:142-242; src/engine/logic.rs; tests/engine_model.rs; .project/build/verify-ledger.jsonl (7d5bf27…, 9ed42101 T003)
- **Finding**: none
- **Fix direction**: none

### SC5 — シミュレーターが「決定と切り離しの規則」を実装し、設定で次を切り替えられる：確信の閾値、同音語保留の「有力」線引き、保留数（1・2・3文節）、読点の扱い（特別扱いなし／句点と同じ）、既定の保留条件4種（有力な同音語が複数、過去に選び直した読み、下書きとzenzの食い違い、未知語らしい読み）の個別 ON/OFF、決定に使う右の文脈（0・1・2・3文節）、モデル（xsmall／small）。動作として、決定済みの表記は自動では変わらず境界固定の再変換で保たれる／未決定の文節は文字数や文節数を理由に流れない／決定済みの文節は、いまの表記になってから後ろに保留数ぶんの文節が入力された時点で流れる／未決定の文節より右の文節は一緒に待つ／句点類で保留をすべて決定し、流すのは次の文節入力時／改行で全部流して左文脈を無効にする。文節ごとのログ（決定した時点、流れた時点、表記の変遷、候補、正誤、強制の理由）を出す。

- **Verdict**: met
- **Check**: read config/default.toml keys; `target/release/tacitype sim` via the README sample block; read the first record of `out/sim/log.jsonl`; held-out tests E10/E12 and the rule tests in the project-Verify ledger output; eval `hold.csv`, `comma.csv`, `right-context.csv` show the knobs take effect
- **Observed**: sim printed `sim: model xsmall / 文 90 / ステップ 480 / エンジン文節 599 / 正解文節 480 → out/sim`. Log records carry `history[{step,surface,state}]`, `decided_step`, `flushed_step`, `candidates`, `correct`, `forced`, `force_reason`, `hold_reasons`. Varying knobs changes results: hold 1/2/3 → early 170/133/87; comma plain/period → early 87/15; right context 0–3 → final accuracy 0.925/0.93125/0.9396/0.9396. Ledger 7d5bf27 `tests/sim_rules.rs` 22 passed, including `config_loads_the_default_file_and_every_knob`, `config_rejects_out_of_range_values`, `threshold_holds_and_can_be_lowered`, `homophones_wait_for_right_context_and_can_be_turned_off`, `reselected_readings_hold_from_the_next_sentence_and_can_be_turned_off`, `disagreement_holds_and_can_be_turned_off`, `unknown_word_holds_and_can_be_turned_off`, `right_context_is_passed_to_the_judge`, `decided_surfaces_never_change_in_history`, `decided_surfaces_and_boundaries_are_pinned_in_requests`, `a_pending_segment_never_flushes_by_length`, `paragraph_change_flushes_everything_and_clears_the_left_context`, `segment_and_gold_records_carry_the_log_fields`. E10 (flush at the Nth input after the current surface, not N−1; recount on surface change): `hold_n_flushes_on_the_nth_input_after_the_current_surface ... ok`. E12 (period class 。．？！?! decides all, flushes at next input; paragraph end without next input flushes at once): `every_period_decides_everything_and_flushes_at_the_next_input ... ok`, `a_period_at_the_paragraph_end_flushes_at_once ... ok`. `tests/sim_cli.rs` `prep_then_sim_writes_the_four_outputs_with_stable_decided_surfaces ... ok` on the real model.
- **Reference**: src/sim/mod.rs; src/sim/config.rs; config/default.toml; tests/sim_rules.rs; .project/build/verify-ledger.jsonl (7d5bf27…, a1b987c6 T005); .project/review/wave-2.cycle1.md T005
- **Finding**: none
- **Fix direction**: none

### SC6 — 評価コマンドが、正解側の文節を単位とし表記は NFC 後の完全一致で正誤を判定して、指標表（早期確定率、誤確定率、文末の正解率、平均 preedit 長、再評価時間 p95）と追加比較（保留数 1・2・3 別の流れた誤り率と平均 preedit 長、猶予中に検出できた誤りと猶予後に流れた誤りの別、読点の扱い2通りの比較、区切りの正解率を下書きのみとzenz検証ありで、候補一覧に正解が含まれる率、延長された保留の割合と語一覧）を CSV で、閾値を振ったトレードオフ曲線と右の文脈 0〜3 の正解率比較をグラフで、誤確定した文節の一覧をファイルで出す。

- **Verdict**: met
- **Surface**: 評価出力（CSV・グラフ・誤確定文節一覧）
- **Check**: Walkthrough 1–5 on the files written by `target/release/tacitype eval` (README sample block): opened metrics.csv, exclusions.csv, hold.csv, comma.csv, boundary.csv, candidates.csv, extended.csv, extended-words.csv, tradeoff.csv, right-context.csv, misdecisions.csv; rendered tradeoff.svg and right-context.svg in headless Chromium and viewed the PNGs; checked misdecisions.csv order with a sort comparison; error state with `tacitype eval --corpus <scratchpad>/nonexist.jsonl --out <scratchpad>/evx`
- **Observed**: (1) metrics.csv row `main,…,gold_bunsetsu 480, early_flushed 87, early_wrong 2, forced_flushed 393, early_commit_rate 0.18125, misdecision_rate 0.022988505747126436, misdecision_rate_all 0.004166666666666667, rule_of_three_upper 0.034482758620689655, final_accuracy 0.9395833333333333, mean_preedit_chars 13.23125, reeval_p95_ms 23.355, excluded_sentences 5` — unrounded; stdout showed the rounded table. (2) exclusions.csv: five reasons plus `total,5`. (3) tradeoff.svg: misdecision rate vs early-commit rate over 17 threshold points 0–8 nats, with rule-of-three line and 0.5% guide in the legend; right-context.svg: four bars 0–3 at 92.50/93.12/93.96/93.96%. (4) hold.csv rows 1/2/3 with misdecision_rate, mean_preedit_chars, detected_in_grace (1/1/1), undetected_after_grace (2/1/1); comma.csv plain/period; boundary.csv draft 0.6375 / zenz 0.7917; candidates.csv 0.51875; extended.csv 52/480; extended-words.csv `reading,surface,count` 52 rows. (5) misdecisions.csv header `file,sentence,index,reading,gold,output,forced,flushed_step`, 29 rows, sorted by (file, sentence, index) = True. Loading: stderr `eval: tradeoff 1/17 … 17/17`. Error: missing summary → `エラー: 前処理の要約 … がありません。除外件数を載せられないので評価しません`, rc=1, no output directory created. Held-out tags, ledger 7d5bf27 project-Verify output: E3 (NFC then exact code-point match, no case/width folding) — `tests/eval_metrics.rs` `surfaces_match_after_nfc_so_nfd_output_equals_nfc_gold ... ok`, `case_and_width_are_not_folded ... ok`; E13 (denominator = gold bunsetsu, unrounded CSV) — `rates_use_gold_bunsetsu_and_csv_is_unrounded ... ok`, `tests/eval_outputs.rs` `comparison_csvs_count_over_gold_bunsetsu_unrounded ... ok`; E14 (input order file→sentence→bunsetsu, same every run) — `tests/eval_cli.rs` `eval_writes_the_core_outputs_in_input_order_and_repeats_identically ... ok`; E15 (two runs identical except time columns) — same test, plus `tests/eval_outputs.rs` `eval_writes_every_comparison_csv_and_graph ... ok` which runs eval twice. Also the in-repo and external-copy sample runs produced identical metrics values (except reeval time).
- **Reference**: src/eval/mod.rs; src/eval/metrics.rs; src/eval/compare.rs; src/eval/plot.rs; tests/eval_metrics.rs; tests/eval_cli.rs; tests/eval_outputs.rs; .project/build/verify-ledger.jsonl (7d5bf27…, ae108b3d T006, a8127ee9 T007)
- **Finding**: none
- **Fix direction**: none

### SC7 — 履歴学習コマンドが、時系列の前半（引数の順、ディレクトリはファイル名順、ファイル内は上から）で危険語／即決定語の集合を作り、後半だけで学習あり／なしの指標を比較して出す。

- **Verdict**: met
- **Check**: `target/release/tacitype learn` via the README sample block; read `out/learn/compare.csv` and `out/learn/sets.json`; held-out E7/E8 tests in the project-Verify ledger output
- **Observed**: stdout `境界: index 44 の文の直後`, `前半: 文 45 / 正解文節 242`, `後半: 文 45 / 正解文節 238`, `危険語 16 / 即決定語 7`, then learn_off and learn_on lines. compare.csv has two rows `learn_off` and `learn_on`, each with gold_bunsetsu 238 (second half only; total is 480), early 48 vs 40. sets.json: split_after_index 44, first_half_sentences 45, second_half_sentences 45, risky 16, instant 7. On the real corpus (final-gap-2.md): split after index 25, second half 157 gold of 322. E7 (time order: argument order, directory by file name, file top to bottom): ledger 7d5bf27 `tests/learn_cli.rs` — `time_order_decides_the_split_and_only_the_second_half_is_measured ... ok`, `learn_on_the_sample_compares_the_second_half ... ok`. E8 (split right after the sentence where the cumulative gold count reaches half, never inside a sentence): `tests/learn_split.rs` — `split_is_after_the_sentence_where_the_cumulative_count_reaches_half ... ok`, `split_handles_empty_and_single_sentence_corpora ... ok` (6 passed).
- **Reference**: src/learn/mod.rs; tests/learn_cli.rs; tests/learn_split.rs; .project/build/verify-ledger.jsonl (7d5bf27…, bed6e09d T008)
- **Finding**: none
- **Fix direction**: none

### SC8 — README に実行方法（devShell、取得、各コマンド）と、sweet-ime（MIT）・Mozc OSS辞書・SudachiDict（Apache-2.0）・zenz モデル（CC BY-SA 4.0）の出典とライセンスが書かれ、sweet-ime のクレートで足りなかった機能と手を入れた箇所（フォークした場合は差分と理由）の一覧が文書として出ている。

- **Verdict**: met
- **Surface**: README
- **Check**: Walkthrough 1–4: read README.md top to bottom; read the 出典とライセンス table; opened docs/sweet-ime-gaps.md; ran `nix develop -c scripts/check-docs.sh`; followed the README commands (fetch, build, bench, sample block, `CORPUS=… scripts/sample-run.sh`, check-privacy) and compared outputs with the README's output list
- **Observed**: (1) README sections 必要なもの (devShell `nix develop`), 辞書とモデルの取得 (`scripts/fetch-assets.sh`, first-run time and progress lines), サンプルで一通り動かす, 実コーパスで動かす, 各コマンド (bench, prep, sim, eval, learn with usage lines and output files), 設定と既定値, 通信について, よくある失敗 (missing assets, old rustc, sha256 mismatch, cargo missing, check-privacy non-empty, missing summary). (2) License table: sweet-ime MIT commit aff073b…; Mozc OSS 辞書 rev 1527a4cd… with IPAdic and 沖縄辞書 conditions; SudachiDict Apache-2.0 20261015; sudachi.rs Apache-2.0; zenz v3.1 xsmall/small CC BY-SA 4.0 not bundled with HF commits; plotters MIT. (3) docs/sweet-ime-gaps.md: 手を入れた箇所 = なし（フォークしていない）; 足りなかった機能 1–3 (表記を固定する口、文節ごとの採点、補助候補と英語機能を feature で切れない) each with what is missing and how tacitype compensates. (4) `check-docs: ok`, rc=0. Following the README produced every file in its eval output table and the learn outputs (sample-run `出力 22 件がそろいました`).
- **Reference**: README.md; docs/sweet-ime-gaps.md; docs/calibration.md; scripts/check-docs.sh
- **Finding**: none
- **Fix direction**: none

### SC9 — リポジトリ同梱のサンプルコーパス（自作の短文、個人の文章を含まない）で、前処理→シミュレーション→評価→履歴学習が README のコマンドどおりに一続きで走り、SC6・SC7 の全出力が出る。リポジトリ外の実コーパスでも同じコマンドで指標が出る。完了は「指標が出せたこと」で、早期確定率 50%・誤確定率 0.5% の目安は合否条件ではない。

- **Verdict**: met
- **Surface**: CLI（tacitype のコマンド群：取得・速度計測・前処理・シミュレーション・評価）
- **Check**: Walkthrough 1–5 in the sidecar: `scripts/fetch-assets.sh` twice; `cargo run --locked --release -- bench`; `scripts/sample-run.sh` (README block on samples/); `CORPUS=<scratchpad>/extcorpus scripts/sample-run.sh` (samples/ copied outside the repo); `target/release/tacitype prep` with no arguments; `TACITYPE_ASSETS=<empty dir> target/release/tacitype sim`; real corpus outside the repo from .project/review/final-gap-2.md; N2 judged from `git grep -nE "std::net|TcpStream|UdpSocket|reqwest|ureq|hyper|isahc|curl|process::Command|Command::new|tokio" -- src examples`, `cargo tree --locked -e normal` filtered for http/net/socket/curl/tls/ssl/tokio/mio, `nix develop -c scripts/check-privacy.sh`, and the sweet-engine source at aff073b
- **Observed**: (1) second fetch: 17 `ok (cached)`, 0 fetches; `assets/system.dict` and both model dirs present. (2) bench: xsmall/small mean, p95 and README ratio 0.855/0.901 printed; `out/bench/bench.csv` written. (3) sample-run rc=0, `sample-run: ok — sim・eval・learn の出力 22 件がそろいました`; out/prep (2 files), out/sim (4), out/eval (16 = every SC6 file), out/learn (compare.csv, sets.json), all non-empty; eval stdout shows the metric table (early 18.12%, misdecision 2.30% (2/87), final 93.96%). (4) external copy rc=0, same 22 outputs, `入力ファイル: 3`, same metrics. (5) `prep` without arguments: clap usage `Usage: tacitype prep <INPUTS>...`, rc=2; `sim` with empty TACITYPE_ASSETS: `エラー: TACITYPE_ASSETS が指す … に system.dict がありません。devShell の中で scripts/fetch-assets.sh を実行してください`, rc=1. Loading: progress lines on stderr (`eval: tradeoff n/17`, fetch-assets progress). Real corpus outside the repo (final-gap-2.md, verdict pass): prep → sim → eval → learn rc=0 with the same commands, metrics.csv (early 69 / 322, misdecision 1/69) and compare.csv produced; the 50%/0.5% targets are not used as pass conditions. N2 (judgment: corpus text is never sent to an external service; only dependency/dictionary/model fetching communicates): the git grep over src/ and examples/ printed nothing (rc=1); the filtered dependency tree has no http, socket, TLS, curl or async-runtime crate; check-privacy rc=0 (`src/・examples/ に std::net・ソケット・HTTP クライアント・Command::new はない`, `依存の木に reqwest・ureq・hyper・curl・isahc はない`). The only network path in a dependency is sweet-engine `simeji.rs` (spawns curl), referenced only from `session.rs`/`session/*.rs`; tacitype calls only `Dictionary`, `Converter` and `Zenz` (src/engine/mod.rs:142-242) and never `Session` (git grep for Session/simeji in src and examples: no code hit). Network use is confined to scripts/fetch-assets.sh and cargo. N2 holds.
- **Reference**: README.md sample-run block; scripts/sample-run.sh; scripts/check-privacy.sh; src/engine/mod.rs; ~/.cargo/git/checkouts/sweet-ime-*/aff073b/crates/engine/src/simeji.rs, session/conversion.rs:57; .project/review/final-gap-2.md; .project/build/verify-ledger.jsonl (fdfcd12c T009, 7d5bf27… project Verify)
- **Finding**: none
- **Fix direction**: none

### SC10 — 辞書・モデル・コーパス・その派生物（前処理 JSONL、文節ログ、誤確定一覧、評価出力の既定出力先）が .gitignore の対象で、実コーパスで SC9 を実行した後に、作業ツリー全体を探索範囲として `git status --porcelain` の出力が空、かつ `git ls-files` に辞書・モデル・コーパス・出力ディレクトリのファイルが含まれない。

- **Verdict**: met
- **Check**: read .gitignore; after all sidecar runs: `git status --porcelain | wc -l`, `git ls-files | grep -E "^(out|assets)/|\.jsonl$|\.dict$|\.safetensors$|\.dic$"`, `scripts/check-privacy.sh`; real-corpus run evidence from .project/review/final-gap-2.md
- **Observed**: .gitignore is `/target`, `/assets`, `/out`; all dictionaries, models, prep JSONL, sim logs, misdecision lists and eval/learn outputs land under `assets/` or `out/` by default. Sidecar after the sample, external-copy, bench and error runs: `git status --porcelain` printed 0 lines; check-privacy rc=0 (`git status --porcelain は空`, `git ls-files に辞書・モデル・派生物・出力のファイルはない`). The ls-files grep matched only `.project/build/verify-ledger.jsonl`, the pipeline's verify ledger (not a dictionary, model, corpus, or output-directory file). After the real-corpus SC9 run (final-gap-2.md): strict check-privacy rc=0, `git status --porcelain` empty, ignored entries only assets/, out/, target/, 0 of 176 corpus lines (≥20 chars) found in tracked files. N1 is a criterion disposition covered by this check.
- **Reference**: .gitignore; scripts/check-privacy.sh; .project/review/final-gap-2.md
- **Finding**: none
- **Fix direction**: none

### SC11 — 指標が実際より良く見えない：句点類・改行・段落末で強制的に流れた文節は早期確定に数えない、除外した文の件数と理由を評価出力に必ず載せる、履歴学習の効果は後半だけで測る、の3点をテストで確かめる。

- **Verdict**: met
- **Check**: test results in the project-Verify ledger output (tests/eval_metrics.rs, tests/learn_split.rs, tests/learn_cli.rs, tests/sim_rules.rs); observed sample outputs metrics.csv, exclusions.csv, compare.csv
- **Observed**: (a) forced flushes not early: ledger 7d5bf27 `forced_flushes_are_never_early ... ok`, `a_forced_wrong_bunsetsu_is_not_an_early_misdecision_but_is_listed ... ok`; sim_rules `every_period_decides_everything_and_flushes_at_the_next_input ... ok`, `a_period_at_the_paragraph_end_flushes_at_once ... ok`, `paragraph_change_flushes_everything_and_clears_the_left_context ... ok` (E19: paragraph-end flush without a period is forced); observed metrics.csv early 87 + forced 393 = 480. (b) exclusions always in eval output: `exclusions_always_appear_in_metrics_and_exclusions_csv ... ok`, `eval_stops_without_the_summary_and_writes_nothing ... ok`; observed `excluded_sentences 5` in metrics.csv and compare.csv, exclusions.csv total 5, and eval refusing to run without the summary. (c) learning effect on the second half only: `the_effect_is_measured_on_the_second_half_only ... ok`, `time_order_decides_the_split_and_only_the_second_half_is_measured ... ok`; observed compare.csv gold 238 of 480. Zero-early points leave rates blank instead of 0% (`zero_denominators_are_nan_and_blank_in_csv ... ok`, `a_point_without_early_flushes_has_empty_misdecision_rates_and_no_graph_point ... ok`; final-gap-2.md forced-zero run).
- **Reference**: tests/eval_metrics.rs; tests/eval_outputs.rs; tests/learn_split.rs; tests/learn_cli.rs; tests/sim_rules.rs; .project/build/verify-ledger.jsonl (7d5bf27…)
- **Finding**: none
- **Fix direction**: none
