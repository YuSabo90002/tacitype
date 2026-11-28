# Review — wave 1, cycle 1

Wave verdict: pass
Cycle: 1
Depth: full
Tasks reviewed: 3

Inspection mode: immutable patch. The supplied sidecar is a clean checkout of review base 04f3ccb2727f44c737e6bdd867b455c924cb03a5 (contains all three landings). Identities: c492ce7^ = c4c9129 (= T002 base); 06c5f3b^ = 1d73614 (= T003 base); 04f3ccb^ = 38a7230 ≠ T001 base c4c9129, but `git diff c4c9129 38a7230 -- <T001 files>` is empty, so the T001 patch applied to its base yields the landing blobs for every declared file. Every file judged below is read at 04f3ccb, which is the T001 landing commit itself; T002/T003 files are not touched by later commits (`git diff --stat` of c492ce7..1d73614 and 06c5f3b..38a7230 shows only `.project/build/verify-ledger.jsonl`). Verify evidence: task Log orchestrator entries and /home/yuta/Documents/tacitype/tacitype/.git/gsd-path/dispatch/gsd-path-M002/T00N/attempt-1/verify.json (exit_code 0 for all three; T001/T002 run at base c4c9129, T003 at base 1d73614).

## T001 — シミュレーターを打鍵単位で駆動し、文節単位を選択肢として M001 と一致させる: pass

- ✅ T001/AC1 — `Step` enum with `#[default] Keystroke` (src/sim/config.rs:21-30), `SimConfig.step` with `#[serde(default)]` (src/sim/config.rs:67-69), `config/default.toml:2` `step = "keystroke"`; `sim::run` dispatches on `cfg.step` (src/sim/mod.rs:502, 539); the keystroke driver feeds `KeyFeed::keys()` (concatenated gold `keys`, src/sim/keystroke.rs:51-53) one at a time and calls `judge_and_apply` only when `added` (kana grown at this keystroke) is non-empty (src/sim/mod.rs:561-580); sim/eval/learn `run_cli` call `install_romaji` first and apply `--step` (src/sim/mod.rs:765,771; src/eval/mod.rs:101,118; src/learn/mod.rs:143,159). Recorded: default_config `step_is_keystroke`, `step_defaults_to_keystroke_and_accepts_bunsetsu` ok; learn_cli (unchanged file, default keystroke config) 2 passed.
- ✅ T001/AC2 — tests/sim_cli.rs (diff) asserts `run.config.step == "keystroke"`, `steps.len() > gold_total`, `steps.len() == key_total` (sum of `keys` chars), each steps.jsonl line has `step`,`key`,`kana`,`pending`,`judged`, typed keys equal corpus keys; verify.json: `prep_then_sim_writes_the_four_outputs_with_stable_decided_surfaces ... ok` (25.15s, include-ignored).
- ✅ T001/AC3 — held-out E1: tests/sim_keystroke.rs:157-197 asserts `k`/`ky` rows `judged=false` with kana unchanged, `kan` n waits (`pending "n"`, no judge) and resolves with the next `k`, n+vowel gives な, `nn` gives ん, final `nn`; `check_log` (lines 133-153) asserts judge calls == judged rows and no ASCII in any `Request.reading`. verify.json: `partial_romaji_is_not_judged_and_never_reaches_the_engine ... ok`.
- ✅ T001/AC4 — held-out E2: tests/sim_keystroke.rs:201-215 with `ak`+`kara`: row 1 `("k","あ","k",false)`, row 2 `("k","あっ","k",true)`, `gold[0].complete_step == Some(2)`. verify.json: `doubled_consonant_across_a_bunsetsu_boundary_belongs_to_the_previous_bunsetsu ... ok`.
- ✅ T001/AC5 — tests/sim_bunsetsu_compat.rs:72-105 runs `eval --step bunsetsu` and a config with `step = "bunsetsu"`, compares blanked `metrics.csv` with tests/fixtures/m001-samples-metrics.csv, asserts no new step/gold fields, and both outputs equal. Fixture holds numbers only (gold 480, early 87, wrong 2 — matches INTENT Current state 18.12% / 2/87); `git diff 28f6ad0 c4c9129 -- src config samples Cargo.toml Cargo.lock` is empty, so the fixture was made from M001 code. verify.json: `bunsetsu_eval_matches_m001_except_the_time_column ... ok` (65.13s).
- ✅ T001/AC6 — tests/sim_keystroke.rs: `the_hold_clock_counts_completed_gold_bunsetsu_not_keystrokes` (first か decided at 1 flushes at 11 = completion of 3rd gold bunsetsu, not before), `a_pending_segment_extends_by_the_clock`, `a_period_keystroke_decides_everything_and_flushes_at_the_next_keystroke`, `the_last_keystroke_of_a_sentence_followed_in_the_paragraph_is_a_period`, `keys_that_do_not_spell_the_reading_stop_the_run` (error contains `文 7`); all ok in verify.json.
- ✅ T001/AC7 — verify.json: sim_rules 22 passed, eval_metrics 9, eval_outputs 4 (+1 ignored in plain run), learn_split 6, default_config 6, eval_cli 1 passed (272.71s, include-ignored), learn_cli 2 passed; diff sets `step: Step::Bunsetsu` in the four literal-config tests.
- ✅ T001/IF1 — 【step の設定と CLI】 heading; items below.
- ✅ T001/IF2 — `Step` derive set and `#[serde(rename_all = "lowercase")]` match the contract (src/sim/config.rs:21-30), re-exported as `tacitype::sim::Step` (used by tests/sim_keystroke.rs:12-15).
- ✅ T001/IF3 — `#[serde(default)] pub step: Step` (src/sim/config.rs:67-69); default.toml top-level `step = "keystroke"`.
- ✅ T001/IF4 — `step: Option<crate::sim::Step>` with `#[arg(long, value_enum)]` and `romaji: PathBuf` default `config/romaji.tsv` on SimArgs/EvalArgs/LearnArgs (src/cli.rs:64-69, 83-88, 102-107).
- ✅ T001/IF5 — command shape follows from IF4; existing args unchanged in the diff (additions only).
- ✅ T001/IF6 — 【打鍵単位の記録と駆動】 heading; items below.
- ✅ T001/IF7 — `pub fn install_romaji(path: &Path) -> anyhow::Result<()>` uses `parse_rules`/`set_rules`, errors on unreadable file or zero rules (src/sim/mod.rs:274-283).
- ✅ T001/IF8 — `run` signature unchanged (src/sim/mod.rs:460-465), selects driver by `cfg.step`.
- ✅ T001/IF9 — keystroke driver records `step: t` from a run-global counter (src/sim/mod.rs:548-549); hold-clock test asserts `decided_step`/`flushed_step` in keystroke numbers; bunsetsu path keeps `t = step` per bunsetsu (src/sim/mod.rs:505-507).
- ✅ T001/IF10 — `StepRecord` gains `key`,`kana`,`pending`,`judged`,`preedit_keys` as `Option` with `#[serde(default, skip_serializing_if = "Option::is_none")]` (src/sim/mod.rs:165-182); unjudged rows have `elapsed_us` 0 (src/sim/mod.rs:582) and `preedit_chars` = kana chars (asserted in `check_log`, tests/sim_keystroke.rs:139-143); bunsetsu rows set all to None (src/sim/mod.rs:530-535; `bunsetsu_mode_writes_no_keystroke_fields ... ok`).
- ✅ T001/IF11 — `GoldRecord.complete_step` / `chars_flushed_step` with the same attributes (src/sim/mod.rs:148-156); E2 test asserts `complete_step` at the next bunsetsu's first keystroke; hold-clock test asserts `chars_flushed_step`.

Warnings (non-blocking):
- `StepRecord.kana`/`preedit_chars` are measured at judge time, before the same keystroke's hold flush (Log; tests/sim_keystroke.rs:247). IF10 says "この打鍵の後の preedit の読み"; the choice keeps M001's `preedit_chars` meaning and is documented, so not treated as a violation. T004 should read it with that meaning.
- `added = &feed.kana()[ev.prev_len..]` (src/sim/mod.rs:561) assumes the Composer's kana never shrinks on push; the prefix check would not catch a shrink before the slice. Not exercised by any criterion.

Contract violations (blocking):
- none — changed paths (git show --stat 04f3ccb) are all in `files` plus the task file; task-file changes are `status`,`agent`,`base` and appended Log entries only.

## T002 — check-privacy.sh に Session・simeji の不使用と依存の外部コマンド・通信箇所の許可リスト照合を足す: pass

- ✅ T002/AC1 — scripts/check-privacy.sh:154-167 (check 3: network words and `\b(Session|simeji)\b` on non-comment lines of src/・examples/), :242-286 (check 5: `cargo metadata --locked --offline --filter-platform`, normal-edge reachability via jq, lib/proc-macro dirs and build scripts scanned, comment lines skipped, 6-column `diff -u` against the allowlist so extra, missing, and changed-count rows all fail). verify.json: final run prints `ok 依存のソースの…許可リストと一致（11 件）` and `すべて ok`, exit 0.
- ✅ T002/AC2 — tests/check_privacy.rs (all `#[ignore = "needs assets"]`, tempdir only): `added_session_reference_fails_the_code_check`, `allowlist_without_simeji_fails_the_deps_check`, `changed_count_fails_the_deps_check`, `unchanged_tree_passes_code_and_deps`, plus `commented_session_reference_is_not_counted`; verify.json 6 passed.
- ✅ T002/AC3 — scripts/privacy-allowlist.tsv has 11 rows, each with role/crate/version/one `.rs` path/pattern/count/non-empty reason; no wildcard or directory rows; `read_allowlist` (scripts/check-privacy.sh:190-208) rejects NF≠7, wildcard/directory paths, empty reason with `file:line`; verify.json `malformed_allowlist_rows_fail_with_line_numbers ... ok`.
- ✅ T002/AC4 — flake.nix diff adds only `jq` and `bzip2`; `git diff --stat c4c9129 c492ce7 -- flake.lock` empty; verify.json stdout shows `/nix/store/…-jq-1.8.2-bin/bin/jq` and `…bzip2-1.0.8-bin/bin/bzcat`. Checks 1, 2, 4 bodies compare equal in logic to c4c9129 (the `.project/*` skip in check 2 and the SCOPE handling pre-exist); output lines `check-privacy: ok|NG …` and final lines kept.
- ✅ T002/IF1 — 【秘匿検査の入口と許可リスト】 heading; items below.
- ✅ T002/IF2 — entry point, per-check stderr `ok`/`NG`, final `すべて ok` exit 0 / `失敗` exit 1 (scripts/check-privacy.sh:81-82, 288-292).
- ✅ T002/IF3 — checks tree/index/code/crates/deps as specified (scripts/check-privacy.sh:95-286).
- ✅ T002/IF4 — `CHECK_PRIVACY_ONLY` (validated list, :66-75), `CHECK_PRIVACY_ROOT` (:77), `CHECK_PRIVACY_ALLOWLIST` (:78).
- ✅ T002/IF5 — allowlist format (tab, `#` comments, 7 columns, comparison on 6 columns excluding reason) implemented by `read_allowlist` and the diff at :279.

Warnings (non-blocking):
- Static-scan limits (alias imports, macros, block comments) are documented in the script header (:41-46), as the task required; README wording is T006's.

Contract violations (blocking):
- none — changed paths are the four `files` plus the task file; task-file changes are `status`,`agent`,`base` and appended Log entries.

## T003 — Tatoeba 日本語文の固定スナップショットを取得・検証し 1 行 1 文に変換するスクリプトを作る: pass

- ✅ T003/AC1 — scripts/fetch-tatoeba.sh (mode 100755) holds the pinned URL (:35) and sha256 `2aa65d2d…af373` (:37); args `--out` required, `--lines` ≥1 default 5000, `--input` (:58-72); in-repo `--out` rejected before any write (:74-77); temp-then-rename for both download and text (:104-109, :117-127); 3-column/`jpn` check with row number on every row (:119-123); 4 stdout lines in order (:129-132); no tacitype binary invoked (no `tacitype`/`cargo` call in the script).
- ✅ T003/AC2 — verify.json: `writes_third_column_in_file_order`, `lines_limits_to_the_first_rows` ok (8 passed); fixture tests/fixtures/tatoeba-mini.tsv is 10 self-written rows.
- ✅ T003/AC3 — verify.json: `sha256_mismatch_fails`, `four_column_row_fails_with_its_row_number`, `non_jpn_row_fails_with_its_row_number`, `out_inside_repository_fails_and_writes_nothing`, `lines_zero_fails`, `missing_out_fails` ok; Log states each failure case keeps an earlier text byte-for-byte.
- ✅ T003/AC4 — task Log spike entry: real Wayback fetch to `~/.cache/tacitype/corpus/tatoeba` (outside repo), bz2 3,418,173 bytes, sha256 equals the pin, 248,947 rows passed checks, 5000 lines `text_sha256 9dc1d2ae…affb`; not committed (git show --stat 06c5f3b lists no corpus file).
- ✅ T003/IF1 — 【公開例文の取得・変換スクリプト】 heading; items below.
- ✅ T003/IF2 — command line matches (script :6, :61-68).
- ✅ T003/IF3 — pinned URL and sha256, `TACITYPE_TATOEBA_SHA256` override with stderr warning (:79-83).
- ✅ T003/IF4 — outputs `<DIR>/jpn_sentences.tsv.bz2` (download only) and `<DIR>/tatoeba-jpn-<N>.txt`; in-repo `<DIR>` exits non-zero before `mkdir` (:74-77, :90).
- ✅ T003/IF5 — stdout `bz2_sha256`, `text_sha256`, `lines`, `text` in that order (:129-132).
- ✅ T003/IF6 — failure cases exit via `die` before `mv` of the text, leaving an earlier text untouched (:98, :108, :119-127).

Warnings (non-blocking):
- none

Contract violations (blocking):
- none — changed paths are the three `files` plus the task file; task-file changes are `status`,`agent`,`base` and appended Log entries.

## Intent coverage

### SC1 — `tacitype sim`・`eval`・`learn` が既定で打鍵単位で進む：正解文節の打鍵列（`prep` の `keys`）を 1 打鍵ずつ入力として与え、打鍵ごとに preedit の読み（かなに変換済みの部分）を更新し、読みが変わった打鍵の後に判定と決定・流しの規則を適用する。`steps.jsonl` の各行に打鍵の通し番号・入力した打鍵・その時点の読み・未変換のローマ字が載り、サンプルで実行するとステップ数が正解文節数より多く、打鍵総数と一致する。: pass
- ✅ T001/AC1, T001/AC2 evidence above: default keystroke driver, judge only on kana change, steps.jsonl rows carry `step`/`key`/`kana`/`pending` (`judged` too), and sim_cli on samples asserts steps > gold bunsetsu and = total keystrokes (verify.json ok).
- ✅ E1 (held-out) — `partial_romaji_is_not_judged_and_never_reaches_the_engine ... ok` (tests/sim_keystroke.rs:157-197).
- ✅ E2 (held-out) — `doubled_consonant_across_a_bunsetsu_boundary_belongs_to_the_previous_bunsetsu ... ok` (tests/sim_keystroke.rs:201-215).
- ✅ E3 (criterion SC1) — `a_period_keystroke_decides_everything_and_flushes_at_the_next_keystroke ... ok`: period keystroke judged, all decided at 4, flushed at 5.
- ✅ N5 (judgment) — observed: `judge_and_apply` is called on every keystroke whose kana grew (src/sim/mod.rs:561-580), no completion-only gating; `check_log` asserts judge calls == judged rows; hold-clock test asserts a segment decided at keystroke 1 (mid-bunsetsu) and flushes mid-sentence at 11/15 (tests/sim_keystroke.rs:230-245). No thinning of judgements.

### SC3 — M001 の文節単位の進め方を設定（`step = "bunsetsu"`、CLI `--step bunsetsu`）で選べ、`samples/` で文節単位を選んだ `eval` の `metrics.csv` は、時間の列を除いて M001（base 28f6ad0）の出力と一致する。: pass
- ✅ T001/AC5: `bunsetsu_eval_matches_m001_except_the_time_column ... ok` — both `--step bunsetsu` and `step = "bunsetsu"` give blanked metrics.csv byte-equal to the fixture made from M001 code (28f6ad0 ≡ c4c9129 for src/config/samples).
- ✅ E6 (criterion SC3) — byte comparison except `reeval_p95_ms` is the assertion itself (tests/sim_bunsetsu_compat.rs:100).

### SC7 — `scripts/check-privacy.sh` の検査が広がる（#3・#4・#9）：(a) `src/`・`examples/` に `Session`・`simeji` の参照があれば非 0 で落ちる、(b) 依存の木（`Cargo.lock` に載るクレートのソース）にある外部コマンド起動・ソケット通信の箇所を探し、リポジトリに置いた許可リスト（クレート・ファイル・箇所数と、tacitype から届かない理由）と照合し、リストにない箇所があれば非 0 で落ちる。わざと `Session` 参照を足した場合と、許可リストから `simeji.rs` を消した場合に落ちることを、テストまたはスクリプトの自己検査で確かめる。README と `docs/sweet-ime-gaps.md` の検査の説明は、この実際の検査範囲と一致する。: pass
- ✅ (a) and (b) and the self-checks: T002/AC1, T002/AC2 evidence above (Session-added copy fails code; allowlist without simeji.rs fails deps with diff; count change fails; unchanged passes); full script run `すべて ok` (verify.json).
- ✅ E14 (criterion SC7) — `changed_count_fails_the_deps_check ... ok`; the `diff -u` makes both increases and decreases fail.
- ✅ N3 (judgment) — observed scripts/privacy-allowlist.tsv: 11 rows, each one crate+version+single `.rs` file+pattern+count with a stated unreachability reason; no wildcard, regex, or directory rows; format gate rejects them (scripts/check-privacy.sh:199).
- ✅ The subclaim "README と docs/sweet-ime-gaps.md の検査の説明は、この実際の検査範囲と一致する" is assigned to T006/AC4 in PLAN.md Intent coverage (wave 2) and is not part of this wave's product; it is not judged here and remains open for the wave-2 review and final review.

## Summary for orchestrator

- blocked findings: none
- repeat offenders: none
- warnings worth a human eye: T001 `kana`/`preedit_chars` measured before the same keystroke's hold flush (T004 must use that meaning); SC7 README/docs subclaim still pending on T006.
