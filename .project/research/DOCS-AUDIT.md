# Docs Audit

<!-- Written by the docs auditor (/gsd-path-docs-audit or /gsd-path-inspect).
     Every verdict carries evidence; a verdict without evidence is a defect. -->

Repo root: /home/yuta/Documents/tacitype/tacitype-gsd-path
Audited: 2026-12-02
Audited HEAD: 3c8381131c5c7abc085390cebd88b0e264a6831d
Alignment mode: no

Execution environment for command evidence: the assigned verify sidecar at the audited
HEAD (`git status --porcelain` empty after all runs). Commands ran with the nix-store
toolchain `rust-default-1.95.0` plus `gcc-wrapper-15.3.0`, every run inside `unshare -rn`
(no network namespace), `CARGO_NET_OFFLINE=true`. Assets were linked by
`scripts/fetch-assets.sh` from the existing cache (every step `ok (cached)`). Under
`~/.cache/tacitype/corpus` only sha256 values were computed; `~/.cache/tacitype/log` and
`~/.local/state/sekkai` were not read. `tacitype import-log` was exercised only on the
README's own neutral example log copied into the session scratchpad. No sample, corpus or
log sentence text is quoted in this file. Upstream sources were read from the local cargo
git checkouts (sekkai `e724309`, sweet-ime `aff073b`).

Commands run and results:
- `scripts/check-docs.sh` → `check-docs: ok`, exit 0
- `cargo build --offline --locked --release` → finished, exit 0
- `cargo test --offline --locked --release` → 35 suites `ok`, 0 failed
- `cargo test --offline --locked --release -- --ignored` → all ignored suites ok
  (check_privacy 6, engine_model 14, eval_cli 2, eval_outputs 1, import_log_cli 1,
  learn_cli 2, m003_samples_values 3, prep_cli 4, sim_bunsetsu_compat 1, sim_cli 1,
  sim_counting 2, sim_flush_samples 1, sim_keystroke_compat 1; 0 failed)
- `scripts/sample-run.sh` → `sample-run: ok — sim・eval・learn の出力 23 件がそろいました`, exit 0,
  wall 2:05.19; eval `所要時間: 全体 69.0 秒 / 主設定 22.3 秒`; 1-min load 9.04 at start, 7.84 at end
- `tacitype eval --step bunsetsu --out out/eval-bun` → `全体 19.8 秒 / 主設定 6.2 秒`, exit 0
- `scripts/check-privacy.sh` → 7 `check-privacy: ok` lines, `check-privacy: すべて ok`, exit 0 (deps 10 件)
- `cargo run --release --example calibrate -- samples --out out/calibration` → exit 0
- `tacitype import-log --log-dir <scratch>/logs --out <scratch>/out` on the README example → exit 0
  (`--out` inside the sidecar repo → exit 2, nothing created; missing or empty log dir → exit 1)

## Summary

| Verdict | Count |
|---------|-------|
| verified | 108 |
| stale | 3 |
| aspirational | 0 |
| unverifiable | 5 |
| descriptive docs (no testable claims) | 0 |

Worst drift: docs/sweet-ime-gaps.md still says tacitype uses sekkai rev `dfb66bd871aa…` (lines 11 and 75), but M008 moved Cargo.toml to rev `e7243092453f…` and added a fourth crate `sekkai-log`, so the dependency description there contradicts both Cargo.toml and README.md:458.

## Doc: README.md

| Claim | Type | Verdict | Evidence |
|-------|------|---------|----------|
| "仕組みは「流す時点で決める」規則（M003、既定）" | config | verified | config/default.toml:3 `rule = "m003"`; `tacitype sim --help` lists m003 as default |
| "その文節より右に読みが入りきった正解文節が `hold` 個（既定 3）以上あること" | feature | verified | config/default.toml `hold = 3`; tests/sim_flush_rule.rs 12 passed; sample run out/sim/steps.jsonl: all 85 `flushes[]` with `forced=false` have `right_done >= 3` (jq) |
| "sweet-zenz の内部で直近 40 文字に切り詰められる" | integration | verified | sekkai e724309 crates/zenz/src/lib.rs:25 `MAX_CONTEXT_CHARS: usize = 40`, :83-89 `prompt` keeps the last 40 chars |
| "設定ファイルの `rule = "m002"` か CLI の `--rule m002` で選べる" | command | verified | `tacitype sim --help` `--rule` m003/m002; tests/sim_rules.rs 22 passed |
| "読みが変わらない打鍵も 1 ステップとして記録するが、判定はしない（`steps.jsonl` の `judged` が `false`）" | feature | verified | out/sim/steps.jsonl keys include `judged`; tests/sim_keystroke.rs 8 passed |
| "`step = "bunsetsu"` か CLI の `--step bunsetsu` で選べる" | command | verified | config/default.toml:2; `eval --step bunsetsu` ran, exit 0 |
| "`sekkai-rule` にある（`tacitype::engine` はその再公開）" / sekkai 固定 rev | structure | verified | src/lib.rs:7 `pub use sekkai_rule as engine;`; Cargo.toml:19-22 four sekkai crates at rev `e7243092453f…` |
| "推論はすべてローカルで行い" | integration | verified | sample-run, eval, calibrate all exit 0 inside `unshare -rn`; check-privacy code/crates/deps ok |
| "devShell にある（rustc 1.88 以上・cargo・clippy・rustfmt・curl・git・unzip）" | config | verified | flake.nix:17-23 package list; flake.nix:30-32 shellHook rejects rustc < 1.88.0 |
| "空きディスク: 辞書とモデルのキャッシュに 2 GB 余り" | config | verified | `du -shL --exclude=corpus --exclude=log ~/.cache/tacitype` → 2.1G |
| "sha256 を照合し、`assets/` の下にリンクを張る" (system.dict・zenz xsmall/small・sudachi/system_core.dic) | command | verified | `scripts/fetch-assets.sh` → all `ok (cached)`, `assets ready in …/assets` |
| "2 回目以降は取得しない（`fetch-assets: ok (cached) …`）" | command | verified | same run under `unshare -rn`, every step `ok (cached)` |
| "sha256 が合わなければ非 0 で終わり、途中のファイルを残さない" | feature | verified | scripts/fetch-assets.sh download into `mktemp` dir, `die` on mismatch, `trap cleanup EXIT` |
| "下のブロックは `scripts/sample-run.sh` がそのまま取り出して実行する" | command | verified | scripts/sample-run.sh:18-29 extracts the `sample-run:begin/end` block; run exit 0 |
| "`out/sim/`・`out/eval/`・`out/learn/` の出力一式（下の「各コマンド」の出力すべて）が空でないことを確かめる" | feature | verified | scripts/sample-run.sh:32-40 expected list of 23 files now includes `out/eval/run.json`; `ls out/sim out/eval out/learn` → exactly these 23 |
| "サンプルでは、`eval` が xsmall の打鍵単位で 1〜2 分 … 文節単位の `--step bunsetsu` なら 15〜40 秒" | status | verified | sample run `全体 69.0 秒`; `--step bunsetsu` `全体 19.8 秒` (load ≈ 8-9) |
| "`out/` は .gitignore の対象なのでコミットされない" | config | verified | .gitignore:3 `/out`; `git status --porcelain` empty after runs |
| "`scripts/check-privacy.sh` … 次の 5 つを確かめ、どれかに当たれば非 0 で終わる" | command | verified | run → 7 ok lines + `check-privacy: すべて ok`, exit 0; tests/check_privacy.rs 3 + 6 ignored passed |
| "`index` — `git ls-files` に辞書・モデル・コーパスの派生物（`*.dict`・`*.dic`・`*.safetensors`・`*.swz`・`*.gguf`・`*.jsonl`）・ログ（`*.log`。許可リストでも許可できない）・`assets/`・`out/` のファイルがない" | feature | stale | scripts/check-privacy.sh:20-21, :171 `case "$path" in .project/*) continue` skips all of `.project/`; `git ls-files '*.jsonl'` lists 8 tracked `.project/archive/*/build/verify-ledger.jsonl`, so "git ls-files に … *.jsonl … がない" is not what the check enforces; README.md:130-134 omits the exemption |
| "追跡してよい `*.tsv` は、`scripts/privacy-tsv-allowlist.tsv` に … 名指ししたもの … だけ … 名指ししたのに追跡していない行も落ちる" | feature | verified | scripts/check-privacy.sh:15-19, :145, :177, :189; run `追跡している *.tsv は名指しした同梱データと許可リストだけ` |
| "`code` — 実行コード（`src/`・`examples/`）に `std::net`・…・`Command::new` がなく、`Session`・`simeji` の参照もない" | feature | verified | scripts/check-privacy.sh check 3; run ok lines for both |
| "`crates` — `cargo tree --locked -e normal` にネットワーク系のクレート … がない" | feature | verified | run `依存の木に reqwest・ureq・hyper・curl・isahc はない` |
| "`deps` — … 許可リスト `scripts/privacy-allowlist.tsv` … と照合する。完全一致でなければ落ち" | feature | verified | run `許可リストと一致（10 件）` |
| "`CHECK_PRIVACY_ONLY=code,deps` のように一部の検査だけを走らせられる" | config | verified | scripts/check-privacy.sh `want` filter on CHECK_PRIVACY_ONLY (header :56-58, `if want index`) |
| "`tacitype bench [--model xsmall\|small]... [--laps 3] [--out out/bench/bench.csv] [--fail-on-slow]`" | command | verified | `tacitype bench --help` → same options and defaults |
| "固定の計測用読み（`data/bench-readings.txt`、自作 24 件）ごとに `convert(読み, &[], 5)`" | feature | verified | data/bench-readings.txt 24 non-comment lines; src/bench.rs:30 `CANDIDATES = 5` |
| "比が 2.0 以上 … `--fail-on-slow` 付きなら終了コード 3" | feature | verified | src/bench.rs:26 `SLOW_RATIO = 2.0`, :80; `bench --help` text; tests/bench_ratio.rs 7 passed |
| "推論プールは同じ値を 1〜8 に切り詰めた本数（… kernels.rs の `pool()`、`.clamp(1, 8)`）" | integration | verified | sweet-ime aff073b crates/zenz/src/kernels.rs:12 `.clamp(1, 8)` (same at sekkai e724309) |
| "`tacitype prep <INPUT>... [--out out/prep/corpus.jsonl] [--romaji config/romaji.tsv]`" / "入力がなければ使い方を出して非 0" | command | verified | `tacitype prep` with no input → exit 2; tests/prep_cli.rs 6 + 4 ignored passed |
| "出力は `out/prep/corpus.jsonl` と … `out/prep/corpus.summary.json`" | feature | verified | sample run produced both; tests/prep_cli.rs passed |
| "`tacitype sim [--corpus …] … [--counting gold\|eng\|stable:K] [--punct attach\|count] … [--out out/sim]`" | command | verified | `tacitype sim --help` lists every option; tests/sim_cli.rs ignored 1 passed |
| "`gold` 以外 … `--step bunsetsu` か `--rule m002` と組み合わせると、… 終了コード 2 で止まり、出力先に何も書かない" | feature | verified | `sim --counting eng --step bunsetsu` / `--counting eng --rule m002` / `stable:0` / `stable:x` → exit 2, 0 files each |
| "`run.json` の `config.counting`・`config.punct` に、使った数え方 … が出る" | feature | verified | out/eval/run.json `.config` → `{"counting":"gold","punct":"attach"}` |
| "`steps.jsonl` … `step`・`sentence`・`key`・`kana`・`pending`・`judged`・`preedit_chars`・`preedit_keys`・`elapsed_us`・`memo`" | structure | verified | jq keys of out/sim/steps.jsonl line 1 → exactly these 10 |
| "`gold.jsonl` の各行には … `complete_step` と … `chars_flushed_step`" / "`flushes` … `start`・`end`・`right_done`・`margin`・`forced`" | structure | verified | tests/sim_keystroke.rs, tests/sim_flush_rule.rs, tests/sim_flush_samples.rs passed; flushes jq over out/sim/steps.jsonl |
| "`tacitype eval … [--sweep-limit 500] [--out out/eval]`" | command | verified | `tacitype eval --help` lists `--sweep-limit`; src/cli.rs default 500 |
| "標準出力の要約には … 誤確定率の 95% 区間（Wilson）… 所要時間、`掃引: 先頭 {文数} 文（上限 {N}）`" | feature | verified | sample-run stdout `誤確定率の 95% 区間（Wilson）: 0.61% – 7.74%`, `所要時間: …`, `掃引: 先頭 90 文（上限 500）` |
| eval `--out` file table (metrics.csv … right-context.svg) | structure | verified | `ls out/eval` → all 17 listed files present |
| "`run.json`: sim と同じキー … `elapsed_s`・`main_elapsed_s` … `sweep`" | structure | verified | jq keys out/eval/run.json → config,cpu,elapsed_s,main_elapsed_s,model,sentences,steps,sweep |
| "`metrics.csv` … 打鍵単位では M001 の列の後に `step`・`lag_keys_mean`・…・`mean_preedit_keys`" | structure | verified | out/eval/metrics.csv header ends with exactly these 7 columns |
| "新規則では … `detected_in_grace` は 0" | feature | verified | out/eval/hold.csv rows hold 1/2/3 → `detected_in_grace` 0 |
| "主設定の `metrics.csv` と `run.json` は最後に一時名から改名して書く" | feature | verified | tests/eval_atomic.rs 4 passed |
| "前処理の要約（`corpus.summary.json`）がなければ非 0 で止まる" | feature | verified | tests/eval_cli.rs, tests/learn_cli.rs passed (incl. ignored) |
| "`tacitype learn …` … `compare.csv`（`learn_off`・`learn_on` の 2 行 …）と `sets.json`" | command | verified | sample run out/learn/compare.csv, sets.json present; tests/learn_split.rs 6 passed |
| "`tacitype import-log [--log-dir DIR] [--out DIR]`" | command | verified | `tacitype import-log --help` → exactly `--log-dir`, `--out`; src/cli.rs ImportLogArgs |
| "`log.txt` と要約 `import-summary.json` を書く" / 記録の型は `sekkai-log` クレート | feature | verified | README example run wrote both files; src/import_log.rs:33 `use sekkai_log::{Event, Record}`; Cargo.toml:22 `sekkai-log` at the sekkai rev |
| "既定の読み先: … `$XDG_STATE_HOME/sekkai/log`（`XDG_STATE_HOME` が絶対パスのとき）、そうでなければ `$HOME/.local/state/sekkai/log`" | config | verified | sekkai e724309 crates/log/src/paths.rs:9-14 (`filter(is_absolute)`); src/import_log.rs `sekkai_log::log_dir()`; tests/import_log_cli.rs `default_log_dir_and_default_out_follow_the_cache_rule` passed |
| "既定の書き先: … `${TACITYPE_CACHE:-${XDG_CACHE_HOME:-$HOME/.cache}/tacitype}/log`（空の値はないものとみなす" | config | verified | src/import_log.rs `default_out()` filters empty vars; same test passed |
| "リポジトリの中の `--out` は拒む … 何も作らずに終了コード 2" | feature | verified | `import-log --out <sidecar>/out/il` → exit 2, directory not created; sekkai paths.rs:21-33 `inside_git_repo`; test `out_inside_a_git_repository_is_refused` passed |
| "何も書かないとき: ログ置き場がない、`*.jsonl` がない、または文字を作る流し … が 1 つもない … 終了コード 1" | feature | verified | missing dir → exit 1, no out dir; empty dir → exit 1 `*.jsonl がありません`; src/import_log.rs `text_flushes == 0` bail; test `empty_logs_write_nothing_and_fail_with_a_reason` passed |
| "読めない行 … 飛ばして、`飛ばした行` に数える" | feature | verified | src/import_log.rs `skipped += 1` and `飛ばした行` print; test `concurrent_writers_never_tear_lines_and_a_torn_tail_is_skipped` passed |
| "段落の作り方" (ctx ごと、boundary・英語の flush・改行で閉じる、backspace は末尾 1 文字) | feature | verified | src/import_log.rs `Builder::record`; tests/import_log.rs `paragraphs_per_context_boundary_and_english_length` passed |
| "代理指標 … 「消された」… 「一部消された」… 分母は流した文節すべて" | feature | verified | src/import_log.rs `settle`, `rate(b.erased, b.flushes)`; example run `flushes 4, partly_erased 1, partly_erased_rate 0.25`; test `proxy_metric_counts_backspaces_right_after_a_flush` passed |
| "E5 の件数 … `latin_digit`・`ascii_space`・`ideographic_space`・`symbol` … 0 件の理由も 0 と出す" | feature | verified | src/import_log.rs `E5_REASONS`, `e5_reason`; example summary lists all 4 at 0; test `e5_count_by_every_reason` passed |
| "偏りの注意 … 標準出力と `import-summary.json` の `bias_note` にも出る" | feature | verified | example run stdout `偏りの注意: …` and summary `bias_note` equal to README text |
| "`import-summary.json` のキーは `files`・…・`bias_note`" | structure | verified | example output keys = exactly the 14 listed |
| "標準出力には件数だけを出し、ログの中身（文字列）は出さない" | feature | verified | src/import_log.rs `run_cli` prints only counts and paths; example run stdout had no surfaces |
| "手順（`prep`・`eval` にもリポジトリの外の `--out` を渡す）" | command | verified | tests/import_log_cli.rs `readme_procedure_passes_outside_out_to_prep_and_eval` passed; ignored `import_log_then_prep_then_eval` passed |
| "この例からは `今日は`・`晴れです`（`backspace` が `。` を消す）・`明日も` の 3 行ができる" | feature | verified | example run → log.txt 3 lines exactly as stated; test `readme_log_example_reads_back` passed |
| `config/default.toml` keys (`step`・`rule`・`right_reading`・`threshold_nats`・`strong_nats`・`hold`・`right_context`・`comma`・conditions・candidates・learn・model・`counting`・`punct`) | config | verified | config/default.toml; tests/default_config.rs 9 passed |
| "`hold` … 値は 1..=4" | config | verified | src/sim/config.rs range check `1..=4`; tests/default_config.rs passed |
| "`counting` … `"gold"`（既定）" / "`punct` … `"attach"`（既定）" / "`stable:1` は `eng` と同じ数" | config | verified | config/default.toml:5-6; out/eval/run.json config; tests/sim_counting.rs 5 + 2 ignored passed |
| "再現は `cargo run --release --example calibrate -- samples --out out/calibration`" | command | verified | ran → exit 0, wrote margins.csv・filtering.csv・timing.csv・summary.json |
| "主設定のモデルは xsmall" / "既定値（閾値 3.0・strong 1.39・保留数 3 など）" | config | verified | config/default.toml model/threshold/strong/hold |
| "`scripts/fetch-tatoeba.sh --out <DIR> [--lines N] [--input <FILE.tsv.bz2>]` … sha256 `2aa65d2d…` … 既定 5000" | command | verified | scripts/fetch-tatoeba.sh pinned URL and sha256; tests/fetch_tatoeba.rs 8 passed; cached bz2 sha256 = `2aa65d2d…af373` |
| "`<DIR>` がリポジトリの作業ツリーの内側なら何も書かずに非 0 で終わる" | feature | verified | tests/fetch_tatoeba.rs `out_inside_repository_fails_and_writes_nothing` passed |
| "所要時間とメモリの目安（M003 の実測 … 1873 秒 … 807 MB …）" | status | unverifiable | outputs live under ~/.cache/tacitype/corpus (reading forbidden) and a rerun needs ~35 min of full Tatoeba eval; README.md:405-409 |
| "通信するのは `scripts/fetch-assets.sh`・`scripts/fetch-tatoeba.sh`（と cargo …）だけ … `import-log` の実行コードは HTTP クライアント、ソケット、外部コマンドの呼び出しを使わない" | integration | verified | prep/sim/eval/learn/import-log/calibrate succeeded under `unshare -rn`; check-privacy code (src/import_log.rs included) ok |
| "依存の sweet-engine（sekkai `e724309`）には `simeji.rs` も `Session` もない" | integration | verified | sekkai e724309 crates/engine/src: no simeji*, no session; `grep 'struct Session\|simeji'` → none |
| よくある失敗 table error strings | feature | verified | flake.nix:32 `is older than 1.88.0`; scripts/check-privacy.sh, scripts/fetch-tatoeba.sh, scripts/fetch-assets.sh messages; tests/check_privacy.rs, tests/fetch_tatoeba.rs passed |
| "tacitype 自体のコードは MIT（`Cargo.toml`）" | config | verified | Cargo.toml:6 `license = "MIT"` |
| license table pins (sekkai rev `e7243092…` with `sekkai-log`, sweet-ime commit, Mozc rev, SudachiDict 20261015, sudachi.rs rev, zenz HF commits, plotters 0.3.7) | config | verified | Cargo.toml:19-23; scripts/fetch-assets.sh:17-56; Cargo.lock plotters 0.3.7; check-docs `sekkai の rev（sekkai M008）` need + old-rev reject ok |
| "zenz v3.1 … CC BY-SA 4.0" / "Tatoeba … CC BY 2.0 FR" / "SudachiDict … Apache-2.0" (upstream licences) | integration | unverifiable | model cards and upstream licence pages are remote; network use forbidden; README.md:461-465 |

## Doc: docs/calibration.md

| Claim | Type | Verdict | Evidence |
|-------|------|---------|----------|
| "再現: `cargo run --release --example calibrate -- samples --out out/calibration`（出力 `margins.csv`・`filtering.csv`・`timing.csv`・`summary.json`）" | command | verified | ran at sekkai e724309 → exit 0; `ls out/calibration` → the 4 files |
| "コーパス … `samples/`（3 ファイル）" / "採用した文 / 除外した文 90 / 5" / "正解文節 480" | status | verified | summary.json `files` 3, `sentences` 90, `excluded_sentences` 5, `gold_bunsetsu` 480 |
| "候補 n-best 10、`segment_candidates` k = 5" / CPU line | config | verified | summary `engine_options` nbest 10, segment_k 5; cpu "AMD Ryzen 7 9800X3D 8-Core Processor", avx2/fma true, threads 16 |
| "判定した（固定なし、7064 行）" | status | verified | out/calibration/margins.csv 7065 lines incl. header; `margins.unknown.all_rows.segments` 7064 |
| margin table r=3 row (正解率 0.947, 正解 n 221, p50 5.83, 誤り n 8, p50 2.00, max 9.91) | status | verified | `margins.per_right_context[3].first_eligible` accuracy 0.94694, margin_correct_agree n 221 p50 5.825, margin_wrong_agree n 8 p50 1.995, margin_wrong max 9.909 |
| threshold sweep r=3 (0.0: 229/8, 1.0: 221/7, 2.0: 208/4, 3.0: 185/3, 8.0: 54/1) | status | verified | `sweep_first_eligible_agree` decided/wrong identical at those thresholds |
| 表記の絞り込みと置き換え table (480 / 135, min 3 p10 4 p25 7 p50 8 p75 10 max 10, 0 / 135, 0.955 (601), 227 / 7) | status | verified | summary `filtering`: judgments 480, judgments_with_decided 135, surviving min 3 p10 4 p25 7 p50 8 p75 10 max 10, fallbacks 0, undecided_without_fallback 601 acc 0.9551, decisions 227 wrong 7, violations 0 |
| 未知語 (48 / 7064 = 0.0068, 0.917 / 0.927, 較正集合 245 のうち 1) | status | verified | `margins.unknown.all_rows` unknown 48, rate 0.006795, acc 0.9167/0.9269; calibration_set 245 / 1 |
| 同音語 (別表記 227, gap 中央値 正解 2.72 誤り 1.45, s-table 0.50: 0.078/0.308 …) | status | verified | `margins.homophone` gap_correct p50 2.719, gap_wrong p50 1.445; sweep strong 0.5 flagged rates 0.0776/0.3077 |
| 区切りの一致率 (206/480, 301/390, 446/480) | status | verified | `margins.alignment` one_to_one 206, internal boundaries 301/390, correct 446 |
| 再評価時間 table (xsmall p95 20.19 ms, small p95 70.33 ms …) | status | unverifiable | load-dependent timing; rerun (1-min load ≈ 8) gave xsmall p95 22.29 ms, small p95 81.41 ms — same xsmall < 50 ms ≤ small conclusion; exact values need an idle machine (docs/calibration.md:129-141) |
| 既定値 table (`threshold_nats` 3.0, `strong_nats` 1.39, `model` xsmall, `hold` 3, `right_context` 3, `comma` plain) | config | verified | config/default.toml; tests/default_config.rs 9 passed |

## Doc: docs/public-corpus.md

| Claim | Type | Verdict | Evidence |
|-------|------|---------|----------|
| bz2 sha256 `2aa65d2d…af373` | integration | verified | `sha256sum ~/.cache/tacitype/corpus/tatoeba/jpn_sentences.tsv.bz2` matches; scripts/fetch-tatoeba.sh pinned value |
| text sha256 `9dc1d2ae…5affb` | integration | verified | sha256 of tatoeba-jpn-5000.txt matches |
| corpus.jsonl sha256 `175023fb…6b7a7` | integration | verified | sha256 of prep/corpus.jsonl matches |
| head500.jsonl sha256 `9a42c84d…6181c` | integration | verified | sha256 of prep/head500.jsonl matches |
| 取得 URL (Wayback `20261105045833id_`) | config | verified | scripts/fetch-tatoeba.sh pinned URL; tests/public_corpus_doc.rs 6 passed |
| "元サーバーの Last-Modified: `Sat, 31 Oct 2026 06:41:22 GMT`" | integration | unverifiable | remote header; network use forbidden (docs/public-corpus.md:41) |
| 再現の手順 commands (`--sweep-limit 500`, `--rule m002`, `--step bunsetsu`, `--punct attach\|count`, `--counting gold\|eng\|stable:3`, `--right-reading`) | command | verified | `tacitype eval --help`/`sim --help` list every flag and value |
| Tatoeba measured aggregates (要約の表, 速度と実行時間, 新規則の掃引, 右の読みの 2 案 Tatoeba table, 数え方の比較 table, 所見 counts) | status | unverifiable | source outputs under ~/.cache/tacitype/corpus (reading forbidden); full rerun ≈ 30 min per eval; tests/public_corpus_doc.rs 6 and tests/counting_doc.rs 5 passed check internal consistency only (docs/public-corpus.md:69-366) |
| "測定日 2026-11-29、tacitype base `155208e`、sekkai rev `dfb66bd`" (M005 counting comparison provenance) | status | verified | `git show 155208e:Cargo.toml` → sekkai rev `dfb66bd871aa…`; dated record, not a current-state claim |
| "`--rule m002` が M002 と同じ数字 … tests/sim_keystroke_compat.rs・tests/sim_bunsetsu_compat.rs が `tests/fixtures/` の … 出力と比べる" | feature | verified | `cargo test -- --ignored`: sim_keystroke_compat 1 passed, sim_bunsetsu_compat 1 passed (at sekkai e724309) |
| samples `--punct count`: preedit 77 / 1, completed 72 / 1, final_accuracy 92.71 | status | verified | tests/m003_samples_values.rs 3 ignored passed (asserts these values) |
| samples `attach`: early_flushed / early_wrong `preedit` 90 / 2 | status | verified | sample-run out/eval/hold.csv hold 3 row → early_flushed 90, early_wrong 2 |
| "既定: preedit"（`config/default.toml` の `right_reading`） | config | verified | config/default.toml:4; tests/right_reading_doc.rs 4 passed |
| "sekkai の既定: `stable_k = 1`・`hold = 3`" | integration | verified | sekkai e724309 crates/fcitx5/src/config.rs:36 `DEFAULT_STABLE_K = NonZeroU32::MIN`, :38 `DEFAULT_HOLD = 3` |
| "samples では上限 45.0%、1 文あたり 5.33 文節" | status | verified | calibrate summary 480 gold / 90 sentences = 5.33 |
| "eval の出力はリポジトリの外 … に置き、コミットしない" | config | verified | check-privacy index ok; `git ls-files` has no out/ or non-.project *.jsonl |

## Doc: docs/sweet-ime-gaps.md

| Claim | Type | Verdict | Evidence |
|-------|------|---------|----------|
| "tacitype は `Cargo.toml` で sekkai の固定した rev（`dfb66bd871aa767620ce422e3573b4bc5e11c463`）の `sweet-engine`・`sweet-zenz` と … `sekkai-rule` を、同じ git URL と同じ rev で使う" | config | stale | Cargo.toml:19-22 now pin rev `e7243092453fb2824968caac47c256c3d3b61d1e` (changed in c214639, M008 T005) and add a fourth crate `sekkai-log`; README.md:458 already says `e7243092…`; docs/sweet-ime-gaps.md:9-12 |
| "`sweet-dictc` だけは今までどおり sweet-ime `aff073b` から作る" | config | verified | scripts/fetch-assets.sh:18 `SWEET_REV="aff073b…"`, :162-164 sweet-dictc install |
| "`boundaries` … 区切りの位置だけを固定 … （`crates/engine/src/converter/lattice.rs` L982–1047）" | integration | verified | sweet-ime aff073b lattice.rs:982-983 `convert` doc comment on `boundaries` |
| "`sekkai-rule` の `logic::constrain`・`logic::replace_decided`" | structure | verified | sekkai e724309 crates/rule/src/logic.rs:107 `replace_decided`, :153 `constrain` |
| 頻度 "決定済みの区間がある判定 135 件で置き換えの経路は 0 / 135 … 最少 3・中央値 8 … 0 件" | status | verified | calibrate summary `filtering` judgments_with_decided 135, fallbacks 0, min 3, p50 8, violations 0 |
| "`score_candidates(…, relative)` は非公開（… `crates/zenz/src/lib.rs` L176–294）" | integration | verified | sweet-ime aff073b crates/zenz/src/lib.rs:176 `fn score_candidates` (no `pub`) |
| "同じプロンプトで `score` を 2 回呼ぶ" | feature | verified | sekkai e724309 crates/rule/src/engine.rs:286 and :301 two `self.score(&prompt, …)` calls |
| "3 つのクレートには `[features]` がなく" / configure L214–217, set_english_words L200–203, extras L539・L610・L769 | integration | verified | `grep -c '\[features\]'` sekkai e724309 engine/zenz Cargo.toml → 0; sweet-ime aff073b converter.rs:200 `set_english_words`, :214 `configure`; extras.rs:539, :610, :769 `english_words_enabled()` |
| "初期化で `configure(false, false)` と `set_english_words(false, false)` を呼ぶ（… `Engine::load`、… `src/bench.rs`）" | feature | verified | sekkai e724309 crates/rule/src/engine.rs:158-159 inside `pub fn load`; src/bench.rs:305-306 |
| "`MAX_CONTEXT_CHARS = 40` … （定義は crates/zenz/src/lib.rs:25、使用は … L82–96）" / "ROADMAP M009" | integration | verified | sweet-ime aff073b and sekkai e724309 crates/zenz/src/lib.rs:25, :83-89; .project/ROADMAP.md:156 |
| "`simeji.rs` は外部の `curl` … 呼び出し元は `Session`（`session/conversion.rs` L48–63）" | integration | verified | sweet-ime aff073b crates/engine/src/simeji.rs exists; session/conversion.rs:48-63 references `simeji` |
| "tacitype が使う sekkai（rev `dfb66bd`）の `sweet-engine` には `simeji.rs` も `Session` もなく" | integration | stale | the absence still holds at the rev actually used (sekkai e724309 crates/engine/src has no simeji*/session), but Cargo.toml:19-22 pins `e724309`, not `dfb66bd`; docs/sweet-ime-gaps.md:75 |
| check-privacy scope summary (検査 3・4・5) | feature | verified | scripts/check-privacy.sh checks 3-5; run all ok |
| "`ZenzReranker`・`convert_best`・`with_reranker`・`Session`・`learn`・`with_history` は呼ばない" | feature | verified | grep over src/, examples/, sekkai e724309 crates/rule/src → no non-comment hits |
| "`Table::to_hiragana` で往復を確かめている（`src/corpus/romaji.rs`）" | structure | verified | src/corpus/romaji.rs:4, :156; tests/prep_romaji.rs 7 passed |

## Descriptive docs

None — every inventoried doc has at least one testable claim.

## Alignment (alignment mode only)

Not run (alignment mode false).

## User rulings

<!-- Appended after the ruling walk (standalone runs). Verbatim, append-only.
     accept-drift rulings suppress the item in future audits.
     `planned: no` rows are the alignment queue: /gsd-path and /gsd-path-plan offer
     to absorb them until drained. When a ruling becomes a task, set
     planned to the task id — never delete the row. -->

| Queue # | Ruling | User's words | Planned |
|---------|--------|--------------|---------|
| 1 | fix-doc | 3 件とも fix-doc (recommended) | T003 |
| 2 | fix-doc | 3 件とも fix-doc (recommended) | T003 |
| 3 | fix-doc | 3 件とも fix-doc (recommended) | T003 |
| 4 | accept-drift | 以前の監査（archive 008 #3）の accept-drift と同じ記述 | n/a (accept-drift) |
| 5 | accept-drift | 以前の監査（archive 008 #4）の accept-drift と同じ記述 | n/a (accept-drift) |
| 6 | accept-drift | 以前の監査（archive 008 #5）の accept-drift と同じ記述 | n/a (accept-drift) |
| 7 | accept-drift | 以前の監査（archive 008 #6）の accept-drift と同じ記述 | n/a (accept-drift) |
| 8 | accept-drift | 以前の監査（archive 008 #7）の accept-drift と同じ記述 | n/a (accept-drift) |

## Remediation queue

<!-- Every non-verified claim, classified. The user rules on this queue;
     the auditor never fixes anything.
     Numbers are unique and strictly increasing, not necessarily contiguous.
     A persisting row keeps its number; a new row takes a number above every
     prior queue number and every User rulings Queue #. Never reuse a retired
     number: a ruling stays bound to the item it was made for. -->

| # | Doc | Claim | Verdict | Class | Suggested action |
|---|-----|-------|---------|-------|------------------|
| 1 | docs/sweet-ime-gaps.md | "tacitype は `Cargo.toml` で sekkai の固定した rev（`dfb66bd871aa767620ce422e3573b4bc5e11c463`）の `sweet-engine`・`sweet-zenz` と … `sekkai-rule` を、同じ git URL と同じ rev で使う" | stale | fix-doc | docs/sweet-ime-gaps.md:9-12 の rev を `e7243092453fb2824968caac47c256c3d3b61d1e` に直し、4 つ目のクレート `sekkai-log` を足す（Cargo.toml:19-22、README.md:458 と揃える）。check-docs.sh に旧 rev の reject を足すと再発を防げる |
| 2 | docs/sweet-ime-gaps.md | "tacitype が使う sekkai（rev `dfb66bd`）の `sweet-engine` には `simeji.rs` も `Session` もなく" | stale | fix-doc | docs/sweet-ime-gaps.md:75 の `dfb66bd` を `e724309` に直す（e724309 でも simeji/Session はないことを確認済み） |
| 3 | README.md | "`index` — `git ls-files` に辞書・モデル・コーパスの派生物（`*.dict`・`*.dic`・`*.safetensors`・`*.swz`・`*.gguf`・`*.jsonl`）・ログ（`*.log`。許可リストでも許可できない）・`assets/`・`out/` のファイルがない" | stale | fix-doc | README.md:130-134 に「`.project/` の下（パイプラインの記録。verify ledger の `.jsonl` など）は数えない」を足す（scripts/check-privacy.sh:20-21, :171。追跡中の `.project/archive/*/build/verify-ledger.jsonl` 8 件）。archive 008 #1 の fix-doc（T005）で書き足した節だが、この除外は 48ce648 からあり当時の監査でも拾っていなかった |
| 4 | README.md | "所要時間とメモリの目安（M003 の実測 … 1873 秒 … 807 MB …）" | unverifiable | NEEDS-USER | 以前の監査で accept-drift と裁定済み（archive 008 #3）。記述が変わらない限り新しい裁定は要らない |
| 5 | README.md | "zenz v3.1 … CC BY-SA 4.0" / "Tatoeba … CC BY 2.0 FR" / "SudachiDict … Apache-2.0" (upstream licences) | unverifiable | NEEDS-USER | 以前の監査で accept-drift と裁定済み（archive 008 #4）。記述が変わらない限り新しい裁定は要らない |
| 6 | docs/calibration.md | 再評価時間 table (xsmall p95 20.19 ms, small p95 70.33 ms …) | unverifiable | NEEDS-USER | 以前の監査で accept-drift と裁定済み（archive 008 #5）。記述が変わらない限り新しい裁定は要らない（今回の再実行は負荷 ≈ 8 で 22.29 / 81.41 ms、結論は同じ） |
| 7 | docs/public-corpus.md | "元サーバーの Last-Modified: `Sat, 31 Oct 2026 06:41:22 GMT`" | unverifiable | NEEDS-USER | 以前の監査で accept-drift と裁定済み（archive 008 #6）。記述が変わらない限り新しい裁定は要らない |
| 8 | docs/public-corpus.md | Tatoeba measured aggregates (要約の表, 速度と実行時間, 新規則の掃引, 右の読みの 2 案 Tatoeba table, 数え方の比較 table, 所見 counts) | unverifiable | NEEDS-USER | 以前の監査で accept-drift と裁定済み（archive 008 #7）。記述が変わらない限り新しい裁定は要らない（入力の sha256 は今回も一致） |
