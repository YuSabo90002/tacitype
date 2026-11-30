# Docs Audit

<!-- Written by the docs auditor (/gsd-path-docs-audit or /gsd-path-inspect).
     Every verdict carries evidence; a verdict without evidence is a defect. -->

Repo root: /home/yuta/Documents/tacitype/tacitype-gsd-path
Audited: 2026-11-30
Audited HEAD: 1c7e1be64ebfa96032a7e9a418962dc203d346b5
Alignment mode: no

Execution environment for command evidence: verify sidecar at the audited HEAD
(`git status --porcelain` empty after all runs). `nix develop --offline` could not
build the devShell (store path not cached, no network allowed), so commands ran with
the nix-store toolchain `rust-default-1.95.0` (the flake pins rustc 1.95, flake.nix:3-4)
plus `gcc-wrapper-15.3.0`, every run inside `unshare -rn` (no network namespace),
`CARGO_NET_OFFLINE=true`. Assets were linked by `scripts/fetch-assets.sh` from the
existing cache (all `ok (cached)`). Corpus contents under `~/.cache/tacitype/corpus`
were not read; only their sha256 values were computed. No sample or corpus sentence
text is quoted in this file.

Commands run and results:
- `scripts/check-docs.sh` → `check-docs: ok`, exit 0
- `cargo build --offline --locked --release` → finished, exit 0
- `cargo test --offline --locked --release` → all suites ok (non-ignored)
- `cargo test --offline --locked --release -- --ignored` → all ignored suites ok
  (check_privacy 6, engine_model 14, eval_cli 2, eval_outputs 1, learn_cli 2,
  m003_samples_values 3, prep_cli 4, sim_bunsetsu_compat 1, sim_cli 1, sim_counting 2,
  sim_flush_samples 1, sim_keystroke_compat 1; 0 failed)
- `scripts/sample-run.sh` → `sample-run: ok — … 22 件`, exit 0, wall 1:56.65; eval
  `所要時間: 全体 64.6 秒 / 主設定 20.7 秒`; load avg at end 8.42
- `tacitype eval --step bunsetsu --out out/eval-bun` → `全体 18.7 秒 / 主設定 5.8 秒`
- `scripts/check-privacy.sh` → `check-privacy: すべて ok`, exit 0 (7 ok lines, deps 10 件)
- `cargo run --release --example calibrate -- samples --out out/calibration` → exit 0, 1m54.7s

## Summary

| Verdict | Count |
|---------|-------|
| verified | 92 |
| stale | 2 |
| aspirational | 0 |
| unverifiable | 5 |
| descriptive docs (no testable claims) | 0 |

Worst drift: README.md says `scripts/check-privacy.sh` check 2 (`index`) rejects only dictionary/model/corpus-derived extensions plus `assets/`・`out/`, but the script also rejects any tracked `*.log` and any tracked `*.tsv` not named in `scripts/privacy-tsv-allowlist.tsv`, so a user reading the README cannot predict that failure.

## Doc: README.md

| Claim | Type | Verdict | Evidence |
|-------|------|---------|----------|
| "仕組みは「流す時点で決める」規則（M003、既定）" | config | verified | config/default.toml:3 `rule = "m003"`; `tacitype sim --help` → `m003: Flush-time decision (default)` |
| "その文節より右に読みが入りきった正解文節が `hold` 個（既定 3）以上あること" | feature | verified | config/default.toml:13 `hold = 3`; tests/sim_flush_rule.rs 12 passed; sample run out/sim/steps.jsonl: every `flushes[]` with `forced=false` has `right_done >= 3` (jq → `[true]`) |
| "sweet-zenz の内部で直近 40 文字に切り詰められる" | integration | verified | sekkai dfb66bd crates/zenz/src/lib.rs:25 `MAX_CONTEXT_CHARS: usize = 40`, :82-96 `prompt` keeps the last 40 chars |
| "設定ファイルの `rule = "m002"` か CLI の `--rule m002` で選べる" | command | verified | `tacitype sim --help` lists `--rule <RULE>` m003/m002; src/sim/config.rs parses `rule` |
| "読みが変わらない打鍵も 1 ステップとして記録するが、判定はしない（`steps.jsonl` の `judged` が `false`）" | feature | verified | sample run out/sim/steps.jsonl keys include `judged`; tests/sim_keystroke.rs 8 passed |
| "`step = "bunsetsu"` か CLI の `--step bunsetsu` で選べる" | command | verified | config/default.toml:2; `tacitype sim --help` `--step` keystroke/bunsetsu |
| "`tacitype::engine` はその再公開" / sekkai 固定 rev | structure | verified | src/lib.rs:7 `pub use sekkai_rule as engine;`; Cargo.toml:18-20 three crates at rev `dfb66bd871aa…` |
| "推論はすべてローカルで行い" | integration | verified | scripts/sample-run.sh completed exit 0 inside `unshare -rn` (no network); check-privacy code/crates/deps ok |
| "devShell にある（rustc 1.88 以上・cargo・clippy・rustfmt・curl・git・unzip）" | config | verified | flake.nix:17-28 packages list; flake.nix:30-35 shellHook rejects rustc < 1.88.0 |
| "空きディスク: 辞書とモデルのキャッシュに 2 GB 余り" | config | verified | `du -shL --exclude=corpus ~/.cache/tacitype` → 2.1G |
| "sha256 を照合し、`assets/` の下にリンクを張る" (system.dict・zenz xsmall/small・sudachi/system_core.dic) | command | verified | `scripts/fetch-assets.sh` run → 17 `ok (cached)` lines + `assets ready`; `ls -la assets` shows the 4 links |
| "2 回目以降は取得しない（`fetch-assets: ok (cached) …`）" | command | verified | same run, every step `ok (cached)`, 0.33 s, no network namespace |
| "sha256 が合わなければ非 0 で終わり、途中のファイルを残さない" | feature | verified | scripts/fetch-assets.sh:84-99 download to `mktemp` dir, `die` on mismatch, `trap cleanup EXIT` (:67-74) |
| "下のブロックは `scripts/sample-run.sh` がそのまま取り出して実行する" | command | verified | scripts/sample-run.sh:18-29 extracts the block; run exit 0 |
| "`out/sim/`・`out/eval/`・`out/learn/` の出力一式（下の「各コマンド」の出力すべて）が空でないことを確かめる" | feature | stale | scripts/sample-run.sh:31-40 expected list (22 files) omits `out/eval/run.json`, which README.md:236 lists as an eval output (file is produced: `ls out/eval`) |
| "サンプルでは、`eval` が xsmall の打鍵単位で 1〜2 分 … 文節単位の `--step bunsetsu` なら 15〜40 秒" | status | verified | sample run `全体 64.6 秒`; `--step bunsetsu` `全体 18.7 秒` (load avg ≈ 8) |
| "`out/` は .gitignore の対象なのでコミットされない" | config | verified | .gitignore:3 `/out`; `git status --porcelain` empty after runs |
| "`scripts/check-privacy.sh` … 次の 5 つを確かめ、どれかに当たれば非 0 で終わる" | command | verified | run → 7 `check-privacy: ok …` lines, `check-privacy: すべて ok`, exit 0; tests/check_privacy.rs 3 + 6 ignored passed |
| "`index` — `git ls-files` に辞書・モデル・コーパスの派生物（`*.dict`・`*.dic`・`*.safetensors`・`*.swz`・`*.gguf`・`*.jsonl`）・`assets/`・`out/` のファイルがない" | feature | stale | scripts/check-privacy.sh:14-21 check 2 also fails on any tracked `*.log` and on tracked `*.tsv` not named in scripts/privacy-tsv-allowlist.tsv (added in 48ce648); README.md:130-131 omits both |
| "`code` — 実行コード（`src/`・`examples/`）に `std::net`・…・`Command::new` がなく、`Session`・`simeji` の参照もない" | feature | verified | scripts/check-privacy.sh:22-26; run ok lines for both |
| "`deps` — … 許可リスト `scripts/privacy-allowlist.tsv` … と照合する。完全一致でなければ落ち" | feature | verified | scripts/check-privacy.sh:31-44, :356; run `許可リストと一致（10 件）` |
| "`CHECK_PRIVACY_ONLY=code,deps` のように一部の検査だけを走らせられる" | config | verified | scripts/check-privacy.sh:79-86 |
| "`tacitype bench [--model xsmall\|small]... [--laps 3] [--out out/bench/bench.csv] [--fail-on-slow]`" | command | verified | `tacitype bench --help` → same options and defaults |
| "固定の計測用読み（`data/bench-readings.txt`、自作 24 件）ごとに `convert(読み, &[], 5)`" | feature | verified | data/bench-readings.txt 24 non-comment lines; src/bench.rs:30 `CANDIDATES = 5`, :190 |
| "比が 2.0 以上 … `--fail-on-slow` 付きなら終了コード 3" | feature | verified | src/bench.rs:26 `SLOW_RATIO = 2.0`; src/main.rs:15-22 TooSlow → exit code; tests/bench_ratio.rs 7 passed |
| "推論プールは同じ値を 1〜8 に切り詰めた本数（… kernels.rs の `pool()`、`.clamp(1, 8)`）" | integration | verified | sweet-ime aff073b crates/zenz/src/kernels.rs:12 `.clamp(1, 8)` |
| "`tacitype prep <INPUT>... [--out out/prep/corpus.jsonl] [--romaji config/romaji.tsv]`" | command | verified | `tacitype prep --help` |
| "出力は `out/prep/corpus.jsonl` と … `out/prep/corpus.summary.json`" | feature | verified | sample run `ls out/prep`; src/corpus/mod.rs:273-275 |
| "入力がなければ使い方を出して非 0" | command | verified | `tacitype prep` → usage error, exit 2 |
| "`tacitype sim [--corpus …] … [--counting gold\|eng\|stable:K] [--punct attach\|count] … [--out out/sim]`" | command | verified | `tacitype sim --help` lists every option and default |
| "`gold` 以外 … `--step bunsetsu` か `--rule m002` と組み合わせると、… 終了コード 2 で止まり、出力先に何も書かない" | feature | verified | `sim --counting eng --step bunsetsu` / `--counting eng --rule m002` / `stable:0` / `stable:x` → exit 2, 0 files |
| "`run.json` の `config.counting`・`config.punct` に、使った数え方 … が出る" | feature | verified | out/eval/run.json `.config` → `{"counting":"gold","punct":"attach"}` |
| "`steps.jsonl` … `step`・`sentence`・`key`・`kana`・`pending`・`judged`・`preedit_chars`・`preedit_keys`・`elapsed_us`・`memo`" | structure | verified | jq keys of out/sim/steps.jsonl line 1 → exactly these 10 |
| "`gold.jsonl` の各行には … `complete_step` と … `chars_flushed_step` が加わる" | structure | verified | jq keys of out/sim/gold.jsonl include both |
| "`flushes` … 各要素は `start`・`end`・`right_done`・`margin`・`forced`" | structure | verified | jq keys of first `flushes[0]` → `end,forced,margin,right_done,start` |
| "`tacitype eval … [--sweep-limit 500] [--out out/eval]`" | command | verified | `tacitype eval --help`; src/cli.rs:114 `default_value_t = 500`, range 1.. |
| "標準出力の要約には … 誤確定率の 95% 区間（Wilson）… 所要時間、`掃引: 先頭 {文数} 文（上限 {N}）`" | feature | verified | sample-run stdout lines `誤確定率の 95% 区間（Wilson）`, `所要時間: …`, `掃引: 先頭 90 文（上限 500）` |
| eval `--out` file table (metrics.csv … right-context.svg) | structure | verified | `ls out/eval` → all 17 listed files present |
| "`metrics.csv` … 打鍵単位では M001 の列の後に `step`・`lag_keys_mean`・…・`mean_preedit_keys`" | structure | verified | out/eval/metrics.csv header ends `step,lag_keys_mean,lag_keys_median,lag_keys_p95,forced_flush_share,mean_preedit_kana,mean_preedit_keys` |
| "新規則では … `detected_in_grace` は 0" | feature | verified | out/eval/hold.csv rows hold 1/2/3 → `detected_in_grace` 0 |
| "主設定の `metrics.csv` と `run.json` は最後に一時名から改名して書く" | feature | verified | tests/eval_atomic.rs 4 passed |
| "前処理の要約（`corpus.summary.json`）がなければ非 0 で止まる" | feature | verified | src/eval/mod.rs:212, src/learn/mod.rs:144 error text |
| "`tacitype learn …` … `compare.csv`（`learn_off`・`learn_on` の 2 行 …）と `sets.json`" | command | verified | `tacitype learn --help`; out/learn/compare.csv rows `learn_off`,`learn_on`; sets.json keys include split/risky/instant |
| `config/default.toml` keys (`step`・`rule`・`right_reading`・`threshold_nats`・`strong_nats`・`hold`・`right_context`・`comma`・conditions・candidates・learn・model・`counting`・`punct`) | config | verified | config/default.toml:2-35; tests/default_config.rs 9 passed |
| "`hold` … 値は 1..=4" | config | verified | src/sim/config.rs:148, :226 range check `1..=4` |
| "`counting` … `"gold"`（既定）" / "`punct` … `"attach"`（既定）" | config | verified | config/default.toml:5-6; out/eval/run.json config |
| "再現は `cargo run --release --example calibrate -- samples --out out/calibration`" | command | verified | ran → exit 0, wrote margins.csv・filtering.csv・timing.csv・summary.json |
| "主設定のモデルは xsmall" / "既定値（閾値 3.0・strong 1.39・保留数 3 など）" | config | verified | config/default.toml:7, :10-13 |
| "`scripts/fetch-tatoeba.sh --out <DIR> [--lines N] [--input <FILE.tsv.bz2>]` … sha256 `2aa65d2d…` … 既定 5000" | command | verified | scripts/fetch-tatoeba.sh:6-20, :37; tests/fetch_tatoeba.rs 8 passed; cached bz2 sha256 = `2aa65d2d…af373` |
| "`<DIR>` がリポジトリの作業ツリーの内側なら何も書かずに非 0 で終わる" | feature | verified | scripts/fetch-tatoeba.sh:76; tests/fetch_tatoeba.rs:169 `out_inside_repository_fails_and_writes_nothing` passed |
| "所要時間とメモリの目安（M003 の実測 … 1873 秒 … 807 MB …）" | status | unverifiable | outputs live under ~/.cache/tacitype/corpus (reading forbidden by user constraint) and a rerun needs ~35 min of full Tatoeba eval; would need the recorded `.time`/`run.json` or a rerun |
| "通信するのは `scripts/fetch-assets.sh`・`scripts/fetch-tatoeba.sh`（と cargo …）だけ" | integration | verified | sample-run (prep/sim/eval/learn) succeeded under `unshare -rn`; check-privacy code/crates/deps ok |
| "依存の sweet-engine（sekkai `dfb66bd`）には `simeji.rs` も `Session` もない" | integration | verified | `find` in sekkai dfb66bd checkout → no simeji*, no session path; `grep 'struct Session\|simeji'` crates/engine → none |
| よくある失敗 table error strings | feature | verified | src/assets.rs:60; flake.nix:32; scripts/fetch-assets.sh:98; scripts/check-privacy.sh:237, :356; scripts/fetch-tatoeba.sh:76, :98, :108 |
| "tacitype 自体のコードは MIT（`Cargo.toml`）" | config | verified | Cargo.toml:6 `license = "MIT"` |
| license table pins (sekkai rev, sweet-ime commit, Mozc rev, SudachiDict 20261015, sudachi.rs rev, zenz HF commits, plotters 0.3.7) | config | verified | Cargo.toml:18-21, :22; scripts/fetch-assets.sh:17-56; Cargo.lock plotters 0.3.7; sekkai/sweet-ime checkouts LICENSE = MIT |
| "zenz v3.1 … CC BY-SA 4.0" / "Tatoeba … CC BY 2.0 FR" / "SudachiDict … Apache-2.0" (upstream licences) | integration | unverifiable | model cards and upstream licence pages are remote; network use forbidden; cache holds no model card |

## Doc: docs/calibration.md

| Claim | Type | Verdict | Evidence |
|-------|------|---------|----------|
| "再現: `cargo run --release --example calibrate -- samples --out out/calibration`（出力 `margins.csv`・`filtering.csv`・`timing.csv`・`summary.json`）" | command | verified | ran → exit 0; `ls out/calibration` → the 4 files |
| "コーパス … `samples/`（3 ファイル）" / "採用した文 / 除外した文 90 / 5" / "正解文節 480" | status | verified | summary.json `files` 3, `sentences` 90, `excluded_sentences` 5, `gold_bunsetsu` 480 |
| "候補 n-best 10、`segment_candidates` k = 5" / CPU line | config | verified | summary.json `engine_options` nbest 10, segment_k 5; cpu "AMD Ryzen 7 9800X3D 8-Core Processor", avx2/fma true, threads 16 |
| "判定した（固定なし、7064 行）" | status | verified | out/calibration/margins.csv 7065 lines incl. header; summary `unknown.all_rows.segments` 7064 |
| margin table r=3 row (正解率 0.947, 正解 n 221, p50 5.83, 誤り n 8, p50 2.00, max 9.91) | status | verified | summary `per_right_context[3].first_eligible.accuracy` 0.94694, `margin_correct_agree.n` 221 p50 5.825, `margin_wrong_agree.n` 8 p50 1.995, `margin_wrong.max` 9.909 |
| threshold sweep r=3 (0.0: 229/8, 1.0: 221/7, 2.0: 208/4, 3.0: 185/3, 8.0: 54/1) | status | verified | summary `sweep_first_eligible_agree` same decided/wrong at those thresholds |
| 表記の絞り込みと置き換え table (480 / 135, min 3 p10 4 p25 7 p50 8 p75 10 max 10, histogram, 0 / 135, 0, 0.955 (601), 227 / 7) | status | verified | summary `filtering.*` matches every value |
| 未知語 (48 / 7064 = 0.0068, 0.917 / 0.927, 較正集合 245 のうち 1) | status | verified | summary `margins.unknown.*` |
| 同音語 (別表記 227, gap 中央値 正解 2.72 誤り 1.45, s-table 0.078/0.308 … 1.39: 0.259/0.462) | status | verified | summary `margins.homophone.*` with_alternative 227, p50 2.719/1.445, sweep rates match |
| 区切りの一致率 (206/480, 301/390, 446/480) | status | verified | summary `margins.alignment.*` |
| 再評価時間 table (xsmall p95 20.19 ms, small p95 70.33 ms …) | status | unverifiable | load-dependent timing; rerun (load avg ≈ 8) gave xsmall p95 24.11 ms, small p95 105.64 ms — same xsmall < 50 ms ≤ small conclusion; exact values need an idle machine |
| 既定値 table (`threshold_nats` 3.0, `strong_nats` 1.39, `model` xsmall, `hold` 3, `right_context` 3, `comma` plain) | config | verified | config/default.toml:7, :10-14 |

## Doc: docs/public-corpus.md

| Claim | Type | Verdict | Evidence |
|-------|------|---------|----------|
| bz2 sha256 `2aa65d2d…af373` | integration | verified | `sha256sum ~/.cache/tacitype/corpus/tatoeba/jpn_sentences.tsv.bz2` matches; scripts/fetch-tatoeba.sh:37 |
| text sha256 `9dc1d2ae…5affb` | integration | verified | sha256 of tatoeba-jpn-5000.txt matches |
| corpus.jsonl sha256 `175023fb…6b7a7` | integration | verified | sha256 of prep/corpus.jsonl matches |
| head500.jsonl sha256 `9a42c84d…6181c` | integration | verified | sha256 of prep/head500.jsonl matches |
| 取得 URL (Wayback `20261105045833id_`) | config | verified | scripts/fetch-tatoeba.sh pinned URL; tests/public_corpus_doc.rs `source_matches_the_pinned_snapshot` passed |
| "元サーバーの Last-Modified: `Sat, 31 Oct 2026 06:41:22 GMT`" | integration | unverifiable | remote header; network use forbidden |
| 再現の手順 commands (`--sweep-limit 500`, `--rule m002`, `--step bunsetsu`, `--punct attach`, `--counting gold\|eng\|stable:3`, `--right-reading`) | command | verified | `tacitype eval --help` lists every flag/value |
| Tatoeba measured aggregates (要約の表, 速度と実行時間, 新規則の掃引, 右の読みの 2 案 Tatoeba table, 数え方の比較 table, 所見 counts) | status | unverifiable | source outputs under ~/.cache/tacitype/corpus (reading forbidden); full rerun ≈ 30 min per eval; tests/public_corpus_doc.rs 6 passed and tests/counting_doc.rs 5 passed check internal consistency only |
| "`--rule m002` が M002 と同じ数字 … tests/sim_keystroke_compat.rs・tests/sim_bunsetsu_compat.rs が `tests/fixtures/` の … 出力と比べる" | feature | verified | `cargo test -- --ignored`: sim_keystroke_compat 1 passed, sim_bunsetsu_compat 1 passed |
| samples `--punct count`: preedit 77 / 1, completed 72 / 1, final_accuracy 92.71 | status | verified | `eval --punct count` → 77/1, 0.92708; `eval --right-reading completed --punct count` → 72/1, 0.92708; tests/m003_samples_values.rs 3 passed |
| samples `attach`: early_flushed / early_wrong `preedit` 90 / 2・`completed` 84 / 2 | status | verified | sample-run eval → 90 early, 2 wrong; `eval --right-reading completed` → 84/2 |
| "既定: preedit"（`config/default.toml` の `right_reading`） | config | verified | config/default.toml:4; tests/right_reading_doc.rs 4 passed |
| "sekkai の既定: `stable_k = 1`・`hold = 3`" | integration | verified | sekkai origin/main bd24d27 crates/fcitx5/src/config.rs:29-30 `DEFAULT_STABLE_K = NonZeroU32::MIN` (= 1), :15-17 hold 3 |
| "samples では上限 45.0%、1 文あたり 5.33 文節" | status | verified | 480 gold / 90 sentences = 5.33 (calibrate summary) |
| "出力はリポジトリの外 … に置き、コミットしない" | config | verified | `git ls-files` has no *.jsonl/out/ (check-privacy index ok) |

## Doc: docs/sweet-ime-gaps.md

| Claim | Type | Verdict | Evidence |
|-------|------|---------|----------|
| "tacitype は `Cargo.toml` で sekkai の固定した rev（`dfb66bd…`）の `sweet-engine`・`sweet-zenz` と … `sekkai-rule` を、同じ git URL と同じ rev で使う" | config | verified | Cargo.toml:18-20 |
| "`sweet-dictc` だけは今までどおり sweet-ime `aff073b` から作る" | config | verified | scripts/fetch-assets.sh:17-18, :150-160 `cargo install --git … --rev aff073b… sweet-dictc` |
| "`boundaries` … 区切りの位置だけを固定 … （`crates/engine/src/converter/lattice.rs` L982–1047）" | integration | verified | sweet-ime aff073b lattice.rs:982-983 `convert` doc comment on `boundaries` |
| "`sekkai-rule` の `logic::constrain`・`logic::replace_decided`" | structure | verified | sekkai dfb66bd crates/rule/src/logic.rs:107 `replace_decided`, :153 `constrain` |
| 頻度 "決定済みの区間がある判定 135 件で置き換えの経路は 0 / 135 … 最少 3・中央値 8 … 0 件" | status | verified | calibrate summary `filtering.judgments_with_decided` 135, fallbacks 0, min 3, p50 8, violations 0 |
| "`score_candidates(…, relative)` は非公開（… `crates/zenz/src/lib.rs` L176–294）" | integration | verified | sweet-ime aff073b crates/zenz/src/lib.rs:176 `fn score_candidates` (no `pub`) |
| "同じプロンプトで `score` を 2 回呼ぶ" | feature | verified | sekkai dfb66bd crates/rule/src/engine.rs:248 and :263 two `self.score(&prompt, …)` calls |
| "3 つのクレートには `[features]` がなく" / configure L214–217, set_english_words L200–203, extras L539・L610・L769 | integration | verified | `grep -c '\[features\]'` engine/zenz/dictc Cargo.toml → 0; converter.rs:200-203, :214-217; extras.rs:539, :610, :769 `english_words_enabled()` |
| "初期化で `configure(false, false)` と `set_english_words(false, false)` を呼ぶ（… `Engine::load`、… `src/bench.rs`）" | feature | verified | sekkai dfb66bd crates/rule/src/engine.rs:149-150; src/bench.rs:305-306 |
| "`MAX_CONTEXT_CHARS = 40` … （定義は crates/zenz/src/lib.rs:25、使用は … L82–96）" / "ROADMAP M009" | integration | verified | sweet-ime aff073b and sekkai dfb66bd crates/zenz/src/lib.rs:25, :82-96; .project/ROADMAP.md:156 |
| "`simeji.rs` は外部の `curl` … 呼び出し元は `Session`（`session/conversion.rs` L48–63）" | integration | verified | sweet-ime aff073b crates/engine/src/simeji.rs exists; session/conversion.rs:48-63 calls `crate::simeji::submit` |
| "sekkai（rev `dfb66bd`）の `sweet-engine` には `simeji.rs` も `Session` もなく" | integration | verified | `find` in sekkai dfb66bd → none |
| check-privacy scope summary (検査 3・4・5) | feature | verified | scripts/check-privacy.sh:22-44; run all ok |
| "`ZenzReranker`・`convert_best`・`with_reranker`・`Session`・`learn`・`with_history` は呼ばない" | feature | verified | grep over src/, examples/, sekkai dfb66bd crates/rule/src → no non-comment hits |
| "`Table::to_hiragana` で往復を確かめている（`src/corpus/romaji.rs`）" | structure | verified | src/corpus/romaji.rs:157; tests/prep_romaji.rs 7 passed |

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
| 1 | fix-doc | (1) fix-doc、(2) fix-code (recommended) | T005 |
| 2 | fix-code | (1) fix-doc、(2) fix-code (recommended) | T005 |
| 3 | accept-drift | すべて accept-drift (recommended) | n/a (accept-drift) |
| 4 | accept-drift | すべて accept-drift (recommended) | n/a (accept-drift) |
| 5 | accept-drift | すべて accept-drift (recommended) | n/a (accept-drift) |
| 6 | accept-drift | すべて accept-drift (recommended) | n/a (accept-drift) |
| 7 | accept-drift | すべて accept-drift (recommended) | n/a (accept-drift) |

## Remediation queue

<!-- Every non-verified claim, classified. The user rules on this queue;
     the auditor never fixes anything. -->

| # | Doc | Claim | Verdict | Class | Suggested action |
|---|-----|-------|---------|-------|------------------|
| 1 | README.md | "`index` — `git ls-files` に辞書・モデル・コーパスの派生物（`*.dict`・`*.dic`・`*.safetensors`・`*.swz`・`*.gguf`・`*.jsonl`）・`assets/`・`out/` のファイルがない" | stale | fix-doc | Add the `*.log` rejection and the `scripts/privacy-tsv-allowlist.tsv` rule for tracked `*.tsv` to README.md:130-131 (evidence: scripts/check-privacy.sh:14-21) |
| 2 | README.md | "`out/sim/`・`out/eval/`・`out/learn/` の出力一式（下の「各コマンド」の出力すべて）が空でないことを確かめる" | stale | fix-code | Add `out/eval/run.json` to the expected list in scripts/sample-run.sh:31-40 (or narrow README.md:100-101) |
| 3 | README.md | "所要時間とメモリの目安（M003 の実測 … 1873 秒 … 807 MB …）" | unverifiable | NEEDS-USER | Historical measurement on data outside the repo; accept as recorded or rerun the Tatoeba eval (README.md:342-346) |
| 4 | README.md | "zenz v3.1 … CC BY-SA 4.0" / "Tatoeba … CC BY 2.0 FR" / "SudachiDict … Apache-2.0" (upstream licences) | unverifiable | NEEDS-USER | Confirm against upstream pages when network use is allowed (README.md:398-402) |
| 5 | docs/calibration.md | 再評価時間 table (xsmall p95 20.19 ms, small p95 70.33 ms …) | unverifiable | NEEDS-USER | Accept as a dated, load-dependent measurement (rerun under load gave 24.11 / 105.64 ms, same conclusion) or rerun on an idle machine (docs/calibration.md:129-141) |
| 6 | docs/public-corpus.md | "元サーバーの Last-Modified: `Sat, 31 Oct 2026 06:41:22 GMT`" | unverifiable | NEEDS-USER | Remote header; accept as recorded (docs/public-corpus.md:41) |
| 7 | docs/public-corpus.md | Tatoeba measured aggregates (要約の表, 速度と実行時間, 新規則の掃引, 右の読みの 2 案 Tatoeba table, 数え方の比較 table, 所見 counts) | unverifiable | NEEDS-USER | Outputs are outside the repo and must not be read; accept as recorded (input sha256 values verified) or rerun the evals (docs/public-corpus.md:69-366) |
