# Review — wave 2, cycle 1

Wave verdict: pass
Cycle: 1
Depth: full
Tasks reviewed: 3

Inspection mode: immutable patch. The supplied sidecar is a clean checkout of review base 5ea13394b1a648c2a682115ea462f8d6c6c6d2a6 (contains all three landings). Identities: 3868e92^ = a96990f (= T004 base); 9951b46^ = c116511 (= T006 base); 5ea1339^ = 777c201 ≠ T005 base c116511, but `git diff c116511 777c201 -- docs/public-corpus.md tests/public_corpus_doc.rs` is empty, so the T005 patch on its base yields the landing blobs. Later commits do not touch judged files: `git diff 3868e92 HEAD -- src tests` shows only the T005 file tests/public_corpus_doc.rs; `git diff 9951b46 HEAD -- README.md docs/sweet-ime-gaps.md scripts/check-docs.sh` is empty. Verify evidence: task Log orchestrator entries and /home/yuta/Documents/tacitype/tacitype/.git/gsd-path/dispatch/gsd-path-M002/T00N/attempt-1/verify.json (exit_code 0 for T004 at base a96990f incl. T001 regression, T005 and T006 at base c116511). No Verify was re-run.

## T004 — eval に打鍵ベースの指標・原子的な出力・掃引の文数上限・進捗と所要時間を入れる: pass

- ✅ T004/AC1 — `METRICS_HEADER_KEYSTROKE` = M001 20 columns + `step,lag_keys_mean,lag_keys_median,lag_keys_p95,forced_flush_share,mean_preedit_kana,mean_preedit_keys` (src/eval/metrics.rs, diff); early/wrong still counted over `log.gold` (unchanged loop); `mean_preedit_chars`/`reeval_p95_ms` filter `judged != Some(false)`. verify.json: `keystroke_header_keeps_the_m001_columns_first_and_adds_seven ... ok`, `every_column_matches_a_hand_count_and_old_columns_use_judged_steps_only ... ok` (asserts mean_preedit_chars 5.0 and reeval_p95 4.0 over judged rows only, tests/eval_keystroke_metrics.rs:158-233).
- ✅ T004/AC2 — held-out E4: `a_partly_flushed_bunsetsu_counts_when_its_rest_flushes ... ok` (lags [2, 2, 0], partial flush counted at the rest's flush step, last-keystroke flush = 0; tests/eval_keystroke_metrics.rs:258-290) and `period_and_paragraph_end_flushes_are_in_the_distribution_and_the_share ... ok` (forced lags [4, 1, 0] in the distribution, `forced_flush_share` 1.0; :294-307).
- ✅ T004/AC3 — held-out E11: tests/eval_atomic.rs `a_run_that_fails_in_the_sweep_leaves_no_metrics_or_run_json ... ok` (no metrics.csv/run.json/.tmp after a sweep failure), `a_failed_run_keeps_the_previous_files_and_a_rerun_replaces_them ... ok` (previous bytes equal, rerun writes new hold=2 content), `metrics_and_run_json_are_written_after_the_sweep_outputs ... ok`. Implementation: src/output.rs `write_atomic_with` (tmp `.name.tmp`, flush, fsync, rename, tmp removed on error); `run_eval` writes metrics.csv then run.json after `write_comparisons` (src/eval/mod.rs, diff).
- ✅ T004/AC4 — verify.json (include-ignored run): eval_cli `eval_writes_the_core_outputs_in_input_order_and_repeats_identically ... ok`, `sweep_limit_cuts_the_comparisons_to_the_first_sentences ... ok`, `sweep_limit_zero_is_refused ... ok` (3 passed, 305.37s). T006's recorded sample-run stdout also shows `eval: main 90/90 文` on stderr and `掃引: 先頭 90 文（上限 500）`.
- ✅ T004/AC5 — `the_sweep_limit_counts_adopted_sentences_from_the_start ... ok` (first(1)=[0], first(500)/u64::MAX = all 7; draft calls and hold.csv counts over first 3; main run covers all 7; limit 8 gives sentences 7; tests/eval_atomic.rs:232-270).
- ✅ T004/AC6 — bunsetsu row/header stay `METRICS_HEADER` (`metrics_header(Step::Bunsetsu)`, row extension only when `cfg.step == Keystroke`); `bunsetsu_runs_have_no_keystroke_columns ... ok`; regression `bunsetsu_eval_matches_m001_except_the_time_column ... ok` (T004 run and T001 regression run); `wilson_95_matches_known_intervals ... ok` (independent recompute: 0/600 → 0.00–0.64 %, 2/87 → 0.63–8.00 %). All sim/eval/learn writes go through `crate::output` (`git grep 'fs::write|File::create' 3868e92 -- src` leaves only src/bench.rs, src/corpus/mod.rs and output.rs itself).
- ✅ T004/IF1 — 【step の設定と CLI】 heading (consumed from T001, unchanged).
- ✅ T004/IF2 — `Step` used via `crate::sim::Step` in metrics.rs (`use crate::sim::{…, Step, StepRecord}`).
- ✅ T004/IF3 — `cfg.step` read by `metrics_header`/`metrics_csv_row`; eval_atomic asserts `run["config"]["step"] == "keystroke"`.
- ✅ T004/IF4 — `--step`/`--romaji` on EvalArgs untouched; cli.rs diff adds only `sweep_limit`.
- ✅ T004/IF5 — command shape unchanged apart from the added `--sweep-limit` (IF13).
- ✅ T004/IF6 — 【打鍵単位の記録と駆動】 heading.
- ✅ T004/IF7 — `install_romaji` still called first in `run_cli` (src/eval/mod.rs, context line).
- ✅ T004/IF8 — `run` keeps its M001 signature and delegates to `run_with_progress(…, &mut |_, _| {})` (src/sim/mod.rs diff).
- ✅ T004/IF9 — step numbering untouched; lag uses keystroke `complete_step`/`chars_flushed_step` (driver-backed E4 tests).
- ✅ T004/IF10 — `judged`, `preedit_keys` read as contracted (`keystroke_metrics` filters `judged.is_some()`; `preedit_keys.unwrap_or(0)`).
- ✅ T004/IF11 — `GoldRecord.complete_step`/`chars_flushed_step` read via `filter_map(Some(g.chars_flushed_step?.saturating_sub(g.complete_step?)))`.
- ✅ T004/IF12 — 【eval の出力と掃引上限】 heading.
- ✅ T004/IF13 — `#[arg(long, default_value_t = 500, value_parser = clap::value_parser!(u64).range(1..))] pub sweep_limit: u64` (src/cli.rs:89-91) exactly as contracted.
- ✅ T004/IF14 — `METRICS_HEADER_KEYSTROKE` string matches the contract; eval metrics.csv and learn compare.csv both use `metrics::metrics_csv(cfg, …)` (src/learn/mod.rs diff); learn_cli 2 passed.
- ✅ T004/IF15 — column definitions as contracted (mean f64, `nearest_rank` 50/95, `ratio(forced_flushed, gold_bunsetsu)`, kana/keys over all keystroke steps, blank via `f()`); `empty_denominators_are_blank_in_the_keystroke_columns ... ok` (no `NaN`).
- ✅ T004/IF16 — `pub fn wilson_95(k: u64, n: u64) -> Option<(f64, f64)>`, z 1.959963984540054, `None` for n == 0, clamp 0..=1 (src/eval/metrics.rs diff).
- ✅ T004/IF17 — `run_json` keys plus `elapsed_s`, `main_elapsed_s`, `sweep {limit, sentences}`, written last via `output::write_atomic` (src/eval/mod.rs `run_eval`); eval_atomic asserts all keys.
- ✅ T004/IF18 — stdout `掃引: 先頭 {n} 文（上限 {N}）` and `誤確定率の 95% 区間（Wilson）: 5.40% – 20.90%` observed in T006's recorded sample-run output; `the_table_shows_the_wilson_interval_or_a_dash ... ok`; stderr `eval: main i/n 文` at every 100 and at the end (`(i > 0 && i % 100 == 0) || i == n`).

Warnings (non-blocking):
- A Ctrl-C (SIGINT kill) between create and rename can leave a `.metrics.csv.tmp`/`.run.json.tmp` file behind; final names are never replaced early, so E11 holds, but stale tmp files are not cleaned on the next run until overwritten.

Contract violations (blocking):
- none — changed paths (`git diff --stat 3868e92^ 3868e92`) are all in `files` plus the task file; task-file hunks are lines 6-8 (`status`, `agent`, `base`) and appended Log only.

## T005 — 公開例文（Tatoeba）で主設定と文節単位を測り docs/public-corpus.md に集計値を記録する: pass

- ✅ T005/AC1 — docs/public-corpus.md `## 要約の表` carries bz2_sha256 (= pin) and text_sha256, adopted 5144 / excluded 496 with per-reason rows, gold_bunsetsu 26149, early 1730, rate 6.62 %, misdecision 7.98 % with Wilson 6.79–9.35 % (independent recompute 138/1730 → 6.79, 9.35; 85/2989 → 2.31, 3.50), lag mean/median/p95 21.94/19/61, main_elapsed_s/elapsed_s, and a bunsetsu column; `## 再現の手順` gives fetch → prep → eval → `--step bunsetsu`. Conclusion 「0.5% 未満とは言えない」 for both (early ≥ 600, upper ≥ 0.5 %), consistent with E8/E9; no bare 「0.5% 未満」 claim.
- ✅ T005/AC2 — verify.json: `source_matches_the_pinned_snapshot ... ok`, `counts_are_consistent ... ok`, `wilson_interval_and_conclusion_follow_the_rules ... ok` (recomputes via `tacitype::eval::metrics::wilson_95`), `required_statements_are_present ... ok` (CC BY 2.0 FR, 不明（ありうる）, N2 statements, commands, `掃引は先頭 N 文`); 4 passed.
- ✅ T005/AC3 — early 1730 ≥ 600 reached at default 5000 lines (stated: 「行数は増やしていない」); main_elapsed_s 4135.0, elapsed_s 4665.1, lines 5000 / adopted 5144, sweep_limit 500 / sweep_sentences 500 recorded in the table and `## 速度と実行時間`.
- ✅ T005/AC4 — verify.json `CHECK_PRIVACY_SCOPE=generated scripts/check-privacy.sh` all ok; landing adds only the doc and the test; `git ls-files` at HEAD has no Tatoeba text, `*.jsonl` corpus, or `out/` file (only scripts/fetch-tatoeba.sh, tests/fetch_tatoeba.rs, the wave-1 self-written fixture tests/fixtures/tatoeba-mini.tsv); the doc's only 「」 quotes are its own labels (「っ」, 「この数字の位置づけ」), no corpus sentence.
- ✅ T005/AC5 — `## 所見`: hold counted in gold bunsetsu (samples 8.6/8.7/10.2 %), E2 0 cases (`xtu` 12, consonant 0), zenz overlap 不明（ありうる）, Tatoeba style bias; keystroke degradation in `## M001 方式（文節単位）との比較`; subset sweep table; out size 72/29 MB.
- ✅ T005/IF1 — 【eval の出力と掃引上限】 heading.
- ✅ T005/IF2 — measurement uses `--sweep-limit 500` (reproduction commands; sweep_limit row).
- ✅ T005/IF3 — keystroke columns lag_keys_*/forced_flush_share read from metrics.csv (table rows; bunsetsu column `-`, matching the M001 header).
- ✅ T005/IF4 — doc notes judged-only `mean_preedit_chars`/`reeval_p95_ms` per the column definitions.
- ✅ T005/IF5 — tests/public_corpus_doc.rs imports `tacitype::eval::metrics::wilson_95`.
- ✅ T005/IF6 — `steps`, `main_elapsed_s`, `elapsed_s`, `sweep_*` taken from run.json (「項目の出どころ」).
- ✅ T005/IF7 — Wilson values given as percentages with two decimals, as the stdout summary prints.
- ✅ T005/IF8 — 【公開例文の取得・変換スクリプト】 heading.
- ✅ T005/IF9 — `scripts/fetch-tatoeba.sh --out "$D"` with default 5000 lines (reproduction block).
- ✅ T005/IF10 — source_url row equals the pinned Wayback URL; bz2_sha256 equals the script's pin (test reads it from the script).
- ✅ T005/IF11 — text `$D/tatoeba-jpn-5000.txt` outside the repo is what prep consumed.
- ✅ T005/IF12 — bz2_sha256/text_sha256/lines rows from the script's 4-line stdout.
- ✅ T005/IF13 — failure modes not exercised by this task; Log shows the pinned bz2 verified (no mismatch).

Warnings (non-blocking):
- NEEDS-ORCHESTRATOR on the task Approach's p95 ≥ 50 ms stop clause: the answer (a) is consistent with INTENT, which outranks the task file. INTENT § Constraints makes 50 ms a 「目安」 and sets the stop rule only at 「速度実測が README 値の 2 倍以上遅ければ」; the recorded bench is 3.089 ms vs README 3.4 ms (ratio 0.91), so the INTENT rule did not fire. SYNTHESIS R1 says to report degradation as findings without changing defaults. The task's own clause was followed literally: the coder stopped before writing the doc and reported through NEEDS-ORCHESTRATOR. The doc states the exceedance in bold (119.41 ms, bunsetsu 66.09 ms), gives the by-preedit-length breakdown, and notes the CPU contention, so the over-target value is not hidden. A human may still want to see the 119 ms p95 because the INTENT target was missed.
- Elapsed times were measured under heavy CPU contention (~640 %). The doc says to read them as upper bounds.

Contract violations (blocking):
- none — landing changes docs/public-corpus.md and tests/public_corpus_doc.rs (both in `files`) plus the task file; task-file hunks are lines 6-8 and appended Log only.

## T006 — README と docs/sweet-ime-gaps.md を裁定と M002 の動作どおりに直し、check-docs.sh で固定する: pass

- ✅ T006/AC1 — docs/sweet-ime-gaps.md now reads `crates/engine/src/converter/lattice.rs` (#7) and `converter.rs` L200–203 (`set_english_words`)・L214–217 (`configure`) (#8); checked against ~/.cargo/git/checkouts/sweet-ime-28bac95d49e086aa/aff073b/crates/engine/src/converter.rs: lines 200-203 are `set_english_words`, 214-217 are `configure`, and converter/lattice.rs exists. README zenz rows cite the pinned model-card URLs with `license: cc-by-sa-4.0` (#5). README 背景 now describes one keystroke at a time, partial romaji not passed, judging only after a keystroke that changed the reading (`judged: false` otherwise), plus `step = "bunsetsu"` / `--step bunsetsu`. verify.json: `check-docs: ok`.
- ✅ T006/AC2 — scripts/check-docs.sh adds `need` rows for every Approach item and a `reject()` (fixed-string grep on the named file only) for `crates/engine/src/lattice.rs`, `L19–43` and 「依存の木にネットワークの手段」; Log records scratch-copy trials (old path → NG exit 1, L19–43 → NG exit 1, missing --sweep-limit → NG exit 1).
- ✅ T006/AC3 — README `## 公開例文で測る`: `scripts/fetch-tatoeba.sh --out "$DIR"` → `tacitype prep` → `tacitype eval` (+ `--step bunsetsu`), Wayback URL and sha256, CC BY 2.0 FR, 「例文の本文はリポジトリに同梱しない」, link to docs/public-corpus.md, and the N2 paragraph (other people's substitute corpus, `learn` not measured, own-text measurement pending).
- ✅ T006/AC4 — README checks 1-5 and the gaps-doc paragraph match scripts/check-privacy.sh's recorded check lines (code: std::net, sockets, HTTP clients, Command::new, Session/simeji, comment lines skipped; crates: reqwest/ureq/hyper/curl/isahc; deps: exec/socket/dlopen vs scripts/privacy-allowlist.tsv, increase or decrease fails), and state the static-match limits. 「依存の木にネットワークの手段」 is gone from both files (grep) and is now rejected by check-docs.
- ✅ T006/AC5 — verify.json (base c116511): full `cargo test --locked --release -- --include-ignored --test-threads=1` all `test result: ok`, `sample-run: ok — sim・eval・learn の出力 22 件がそろいました`, `check-docs: ok`, `CHECK_PRIVACY_SCOPE=generated scripts/check-privacy.sh` → `すべて ok` (tree check reports no generated/asset paths; index check reports no dictionary/model/derived/output files). The unscoped `git status --porcelain` check belongs to the ship project Verify (LESSONS 001 rule).
- ✅ T006/IF1 — 【step の設定と CLI】 heading.
- ✅ T006/IF2 — README documents `--step keystroke|bunsetsu` as the enum values.
- ✅ T006/IF3 — README 設定 section documents the `step` key, default `"keystroke"`.
- ✅ T006/IF4 — sim/eval/learn usage lines carry `[--step keystroke|bunsetsu] [--romaji config/romaji.tsv]`.
- ✅ T006/IF5 — existing args kept in the usage lines (additions only in the diff).
- ✅ T006/IF6 — 【eval の出力と掃引上限】 heading.
- ✅ T006/IF7 — eval usage line has `[--sweep-limit 500]`; text says 既定 500, 1 以上.
- ✅ T006/IF8 — metrics.csv row lists the seven keystroke columns after the M001 ones; bunsetsu keeps M001 columns.
- ✅ T006/IF9 — README restates the lag/forced-share/judged-only definitions and blank denominators.
- ✅ T006/IF10 — Wilson interval line documented in the stdout summary paragraph.
- ✅ T006/IF11 — run.json row documents `elapsed_s`, `main_elapsed_s`, `sweep` (`limit`, `sentences`) and the rename-last behaviour.
- ✅ T006/IF12 — stdout `掃引: 先頭 {文数} 文（上限 {N}）` and stderr `eval: main 100/5000 文` documented.
- ✅ T006/IF13 — 【公開例文の取得・変換スクリプト】 heading.
- ✅ T006/IF14 — `scripts/fetch-tatoeba.sh --out … [--lines N] [--input …]` documented with default 5000.
- ✅ T006/IF15 — pinned Wayback URL and sha256 `2aa65d2d…af373` in README.
- ✅ T006/IF16 — outputs `jpn_sentences.tsv.bz2` / `tatoeba-jpn-N.txt` and the inside-repo refusal documented.
- ✅ T006/IF17 — the four stdout lines `bz2_sha256`・`text_sha256`・`lines`・`text` documented.
- ✅ T006/IF18 — failure rows (sha256 mismatch, `--out` inside the repo) added to よくある失敗.
- ✅ T006/IF19 — 【秘匿検査の入口と許可リスト】 heading.
- ✅ T006/IF20 — README documents `check-privacy: ok …`/`NG …` per check and `すべて ok`/`失敗` at the end.
- ✅ T006/IF21 — checks 1 tree … 5 deps listed with the contracted scopes.
- ✅ T006/IF22 — `CHECK_PRIVACY_ONLY=code,deps` documented; ROOT/ALLOWLIST are test hooks not required in the user docs by any AC.
- ✅ T006/IF23 — allowlist described as crate・version・file・pattern・count・reason; updates are committed with a reason.

Warnings (non-blocking):
- README estimates the public-corpus main run at 「主設定 5000 行で 20 分前後」 (labelled 見込み, as the task Approach dictated), but docs/public-corpus.md records main_elapsed_s 4135 s (~69 min, under contention) and max RSS 892 MB. This is not an AC, but the README estimate is now contradicted by the measurement and could be updated in a later doc touch.

Contract violations (blocking):
- none — changed paths are README.md, docs/sweet-ime-gaps.md, scripts/check-docs.sh (all in `files`) plus the task file; task-file hunks are lines 6-8 and appended Log only.

## Intent coverage

### SC2 — `eval` の指標表（`metrics.csv`）に打鍵ベースの指標を加える：正解文節の最後の打鍵から、その文節の全文字が流れるまでに打った打鍵数（確定遅れ打鍵数）の平均・中央値・p95、句点類・改行・段落末で強制的に流れた文節の割合、平均 preedit 長（かな文字数と打鍵数）。M001 の既存の列（早期確定率、誤確定率、文末の正解率、再評価時間 p95 など）は名前と定義を変えずに残り、早期確定・誤確定の数え方は正解側の文節単位のまま。: pass
- ✅ T004/AC1, AC6: keystroke header = M001 20 columns unchanged + 7 new; early/wrong counted over gold bunsetsu; bunsetsu M001 byte match (`bunsetsu_eval_matches_m001_except_the_time_column ... ok`).
- ✅ E4 (held-out) — tests/eval_keystroke_metrics.rs `a_partly_flushed_bunsetsu_counts_when_its_rest_flushes ... ok` and `period_and_paragraph_end_flushes_are_in_the_distribution_and_the_share ... ok` (T004 verify.json).
- ✅ E5 (criterion SC2) — `empty_denominators_are_blank_in_the_keystroke_columns ... ok`, no `NaN` in the row.
- ✅ N6 (criterion SC3) — M001 columns keep names/order; the judged-only filter changes nothing in bunsetsu (every step judged), proven by the M001 fixture match.

### SC4 — 公開例文の測定が README の手順どおりにできる：Tatoeba の日本語文（research が固定する取得元とスナップショット）をリポジトリ外に取得し、1 行 1 文のテキストに変換して `prep` に渡す手順がスクリプトまたは README のコマンドとして書かれている。主設定（打鍵単位）での `eval` の結果が `docs/public-corpus.md` に記録され、そこには入力ファイルの sha256、採用文数と除外文数（理由別）、正解文節数、早期確定数、早期確定率、誤確定率とその 95% 信頼区間（Wilson）、確定遅れ打鍵数、実行時間、M001 方式（文節単位）との比較が載る。早期確定が 600 文節に満たない場合や信頼区間の上限が 0.5% 以上の場合は、「0.5% 未満とは言えない」とそのまま書く。: pass
- ✅ README `## 公開例文で測る` commands (T006/AC3); docs/public-corpus.md has every listed item and the conclusion 「0.5% 未満とは言えない」 (upper 9.35 %) (T005/AC1); public_corpus_doc 4 passed (T005/AC2).
- ✅ E7 (criterion SC4) — exclusions use the M001 rules: excluded 496, all `disallowed_char`, per-reason rows recorded.
- ✅ E8 (criterion SC4) — Wilson 6.79–9.35 % (recomputed independently), upper ≥ 0.5 %, so no 「0.5% 未満」 claim; test checks the rule.
- ✅ E9 (criterion SC4) — early 1730 ≥ 600, so 「件数不足」 is not required; test enforces the branch.
- ✅ N1 (criterion SC8) — no corpus text in the doc or test; no Tatoeba text, prep JSONL or `out/` file in `git ls-files`; generated-scope privacy check ok.
- ✅ N2 (judgment) — observed docs/public-corpus.md `## この数字の位置づけ` (他人の書いた代わりのコーパス, 学習効果は測っていない, 本人の文章での測定は未了, not a final conclusion) and the README 「この数字の読み方」 bullet with the same three points; the conclusion section repeats 「本人の文章での結論ではない」.

### SC5 — 公開例文の規模で実行が完走する：主設定の `eval` を早期確定 600 文節以上が得られる文数で走らせ、進捗が標準エラーに出て、所要時間が `run.json` と `docs/public-corpus.md` に記録される。比較用の掃引（保留数・読点・右文脈・閾値）は、文数の上限を指定する CLI オプションで部分集合に絞って走らせられ、絞った場合は使った文数が出力に載る。: pass
- ✅ T004/AC4, AC5 (progress `eval: main i/n 文`, run.json `elapsed_s`/`main_elapsed_s`/`sweep`, `--sweep-limit`); T005/AC3 (5144 sentences, early 1730, main_elapsed_s 4135.0 / elapsed_s 4665.1 in the doc, sweep 500/500).
- ✅ E11 (held-out) — tests/eval_atomic.rs `a_run_that_fails_in_the_sweep_leaves_no_metrics_or_run_json ... ok`, `a_failed_run_keeps_the_previous_files_and_a_rerun_replaces_them ... ok`, `metrics_and_run_json_are_written_after_the_sweep_outputs ... ok` (T004 verify.json).
- ✅ E12 (criterion SC5) — `the_sweep_limit_counts_adopted_sentences_from_the_start ... ok` (adopted sentences from the start; limit above the count uses all and records the count).
- ✅ N8 (judgment) — observed: stdout prints the main table under 「主設定の指標（全 n 文）」 and the sweep on a separate 「掃引: 先頭 n 文（上限 N）」 line plus a line saying the sweep CSVs count only those sentences; run.json `sweep.sentences`; docs/public-corpus.md puts the sweep in its own section headed 「**掃引は先頭 500 文**…主設定（全 5144 文）の数字とは別物」 and notes the subset 3.66 % is not a stand-in for the full 7.98 %.

### SC6 — 文書が裁定どおりに直っている：`docs/sweet-ime-gaps.md` のパスが `crates/engine/src/converter/lattice.rs`、行番号が `converter.rs` L200–203（`set_english_words`）・L214–217（`configure`）になる（#7・#8）。README の zenz v3.1 のライセンス記述に、固定した HF commit のモデルカードを出典として書く（#5）。README の「打鍵を再現する」は SC1 の動作と一致する説明になり、文節単位の選択肢（SC3）も書かれる。`scripts/check-docs.sh` が ok を返す。: pass
- ✅ T006/AC1, AC2 — paths and line numbers fixed and verified against sweet-ime aff073b source; model-card URLs in README; keystroke description plus `--step bunsetsu`; `check-docs: ok` (T006 verify.json).

### SC7 — `scripts/check-privacy.sh` の検査が広がる（#3・#4・#9）：(a) `src/`・`examples/` に `Session`・`simeji` の参照があれば非 0 で落ちる、(b) 依存の木（`Cargo.lock` に載るクレートのソース）にある外部コマンド起動・ソケット通信の箇所を探し、リポジトリに置いた許可リスト（クレート・ファイル・箇所数と、tacitype から届かない理由）と照合し、リストにない箇所があれば非 0 で落ちる。わざと `Session` 参照を足した場合と、許可リストから `simeji.rs` を消した場合に落ちることを、テストまたはスクリプトの自己検査で確かめる。README と `docs/sweet-ime-gaps.md` の検査の説明は、この実際の検査範囲と一致する。: pass
- ✅ (a)/(b) and the self-checks passed in wave 1 (wave-1.cycle1.md SC7: pass, T002); unchanged in this wave. The doc subclaim, deferred to T006, now holds: T006/AC4 descriptions match the check lines and no wider phrasing remains (rejected by check-docs).
- ✅ N3 (judgment) — observed scripts/privacy-allowlist.tsv at HEAD: 11 rows, each with role, crate, version, single file, pattern, count and a reason; no wildcard rows (unchanged since wave 1).
- ✅ N4 (criterion SC7) — check 3 `code` ok in every recorded run; README lists only fetch-assets.sh/fetch-tatoeba.sh/cargo as networked.
- ✅ E14 (criterion SC7) — settled in wave 1 (`changed_count_fails_the_deps_check`); the README now states that both increases and decreases fail.

### SC8 — 既存の検査がすべて通る：`cargo test --release -- --include-ignored --test-threads=1`、`scripts/sample-run.sh`、`scripts/check-docs.sh`、`scripts/check-privacy.sh`。公開例文で SC4 を実行した後も、作業ツリー全体を探索範囲として `git status --porcelain` の出力が空で、`git ls-files` に例文のテキスト・その派生物・`out/` のファイルが含まれない。: pass
- ✅ T006/AC5 — recorded T006 Verify: full include-ignored test suite ok, sample-run ok, check-docs ok, check-privacy (generated scope) all ok. T005's later test public_corpus_doc ok in its own Verify. `git ls-files` at HEAD has no corpus text, derived files or `out/`. The whole-tree `git status --porcelain` check runs in the ship project Verify (PLAN.md Project verify; LESSONS 001). Wave scope verifies only generated paths.
- ✅ N1 (criterion SC8) — see SC4.

## Summary for orchestrator

- blocked findings: none
- repeat offenders: none
- warnings worth a human eye: T005's main-setting reeval p95 is 119.41 ms against the INTENT 50 ms 目安. The orchestrator answer (a) is consistent with INTENT (the stop rule is bench ≥ 2× README, measured 0.91) and with SYNTHESIS R1, and the doc states the exceedance with its cause. The README 「20 分前後」 public-corpus estimate disagrees with the measured ~69 min under contention. Leftover `.tmp` files are possible after a SIGINT.
