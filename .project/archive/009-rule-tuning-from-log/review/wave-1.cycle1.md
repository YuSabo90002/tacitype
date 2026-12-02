# Review — wave 1, cycle 1

Wave verdict: pass
Cycle: 1
Depth: full
Tasks reviewed: 3

Inspection mode: reconstructed product. Coordinator patches inspected with `git diff <landing>^ <landing>` in the review sidecar at d590d6262713f5bb6c60697c2e23c28aa0120393; member patch inspected with `git -C /home/yuta/Documents/sekkai diff 9bc5040^ 9bc5040`. Task Verify evidence = orchestrator isolated Verify in each task Log (not re-run). Project Verify not run. Author log, `~/.cache/tacitype/log`, `~/.cache/tacitype/corpus`, `~/.local/state/sekkai` not read.

## T001 — eval に閾値と hold の CLI の指定を足し、誤確定率と早期確定率の Wilson 95% 区間を run.json と metrics.csv に出す: pass

- ✅ T001/AC1 — `src/cli.rs` adds `--threshold-nats` (F64, allow_negative_numbers) and `--hold` (i64); `src/sim/mod.rs` `load_with_overrides` applies them after TOML load, rejects non-finite/negative threshold and hold outside `check_hold` 1..=4 as `UsageError` (exit 2) before assets/output (eval `run_cli` calls it first). `tests/eval_intervals.rs` `out_of_range_threshold_or_hold_exits_2_and_writes_nothing` covers `--hold 5`/`0`/`-1`, `--threshold-nats -1`/`nan`/`inf`/`=-0.5` (exit 2, out dir absent, tempdir empty); assets test `eval_on_samples_takes_the_overrides_and_writes_the_intervals` asserts `config.decision.hold == 4`, `threshold_nats == 4.0`, `counting == "eng"`, `punct == "attach"`. Orchestrator Verify exit 0 with `--include-ignored`.
- ✅ T001/AC2 — held-out E2: `tests/eval_intervals.rs:100-111` fixes 4/243 → 0.64–4.16 % and 243/4247 → 5.06–6.46 %; `:125-161` CSV 4 columns equal unrounded `wilson_95`, blank when denominators 0; `:166-191,308-370` `run.json` `metrics.*_wilson95` arrays/null via mock-judge `run_eval`. Recorded orchestrator Verify ran `--test eval_intervals ... --include-ignored`, exit 0 (T001 Log).
- ✅ T001/AC3 — `src/eval/metrics.rs` `metrics_json` emits exactly the 12 contract keys (NaN/None → null); `src/eval/mod.rs:189` only inserts `metrics` after existing `elapsed_s`/`main_elapsed_s`/`sweep`; test `run_json_metrics_carry_the_intervals_of_the_main_run` checks the 8 existing keys present and the 12-key set exactly.
- ✅ T001/AC4 — headers only append 4 columns at the end (`METRICS_HEADER`, `METRICS_HEADER_KEYSTROKE`); `metrics_csv_row` appends values after existing ones. `git diff 099b55d d590d62 -- tests/fixtures samples` is empty. Compat tests now project output onto the fixture header by name and still compare full fixture bytes; `m003_samples_values`, `sim_keystroke_compat`, `sim_bunsetsu_compat` ran with `--include-ignored` in the recorded Verify (exit 0).
- ✅ T001/AC5 — README eval section documents `--threshold-nats`/`--hold` (range, exit 2), the 4 columns (incl. `compare.csv`), and `run.json` `metrics`; `scripts/check-docs.sh` adds 5 `need` lines; recorded Verify shows `check-docs: ok`.
- ✅ T001/IF1, T001/IF2, T001/IF3, T001/IF4 — CLI flags, `run.json` `metrics` shape (`[lo, hi]` or null; median/p95 integer or null via `Option<u64>`), and post-override `config.decision`/`counting`/`punct` match the Interface contract (src/eval/metrics.rs `metrics_json`; src/sim/mod.rs overrides; assets test asserts the config values).

Warnings (non-blocking):
- Landing 01b4a2e's parent is 74703ee, not the recorded base 099b55d; `git diff 099b55d 74703ee` touches only `.project/tasks/T004-sekkai-walkthrough-fix.md`, so the product patch at base is identical.
- Recorded Verify tail lists `Running tests/...` lines but not the `test result:` lines; the pass rests on exit 0 of the `&&` chain.

Contract violations (blocking):
- none (changed paths: src/cli.rs, src/eval/metrics.rs, src/eval/mod.rs, src/sim/mod.rs, README.md, scripts/check-docs.sh, tests/eval_intervals.rs, tests/eval_keystroke_metrics.rs, tests/eval_metrics.rs, tests/sim_bunsetsu_compat.rs, tests/sim_keystroke_compat.rs — all in `files`; task file changes only status/agent/base and appended Log)

## T002 — 作者が流す測定の手順 measure-log.sh と、run.json から表と判断を出す log-table.sh をテストつきで作る: pass

- ✅ T002/AC1 — `scripts/measure-log.sh` runs import-log (`--out <out>/import`, `--log-dir` only when given) → prep → 7 evals with the exact contract flags (`FLAGS` table: base eng/attach/3.0/3; threshold 4.0/5.0/6.0; hold-4; stable:2/stable:3) plus `--step keystroke --rule m003 --sweep-limit 1`; stdout = `table.md` bytes (`cat` of the file written via tmp+mv) with the version/log/proxy/文 lines then log-table output. Tests (h) `measure_log_passes_the_contract_arguments`, (i) `measure_log_stdout_is_the_table`; recorded Verify `measure_log` exit 0 (Log: 15 passed).
- ✅ T002/AC2 — (j) `measure_log_is_repeatable`; output depends only on run.json/summary values and revs, no timestamps in table.
- ✅ T002/AC3 — `scripts/log-table.sh` jq gate `base.early_flushed >= 2000` and setting `>= 1500`; candidate only when `hi < base lo` (strict, raw numbers); selection `sort_by([mean//inf, median//inf, p95//inf, i])`; three 判断 strings per contract. Tests `base_below_the_gate_cannot_decide` (1999), `setting_below_1500_is_not_enough` (1499), `touching_intervals_are_no_difference`, `choice_order_mean_median_p95_table`, `zero_early_flushes_show_dashes`.
- ✅ T002/AC4 — no early exit on small counts; rows print counts and intervals (`-` for null); `判断: 判断できない（量が足りない）` when no setting passes; estimate `ceil(2000 × sentences ÷ early_flushed)` or `-` (`estimate_line` test). Assets test with real tacitype on a neutral 9-line log prints 7 rows and 判断できない, exit 0.
- ✅ T002/AC5 — `has_git_above` on literal and resolved `--out` before any `mkdir`, exit 2 (`measure_log_refuses_out_inside_a_repository`, incl. relative path); every subcommand's stdout/stderr redirected to `<out>/run-logs/<step>.txt` (`measure_log_keeps_subcommand_output_off_the_terminal` checks stub marker absent from stdout); eval failure exits non-zero naming the run-logs path (`measure_log_stops_when_eval_fails`).
- ✅ T002/AC6 — `#[ignore = "needs assets"] measure_log_with_the_real_tacitype` runs with temp `--log-dir`/`--out`/`XDG_STATE_HOME`; recorded orchestrator Verify ran `--include-ignored`, exit 0.
- ✅ T002/IF1, T002/IF2, T002/IF3, T002/IF4 — consumes T001's flags and `run.json` `metrics`/`config` exactly as contracted (log-table jq shape check validates the fields).
- ✅ T002/IF5, T002/IF6, T002/IF7, T002/IF8, T002/IF9, T002/IF10, T002/IF11 — stdout line order, table header/17 columns, value formats (`%.2f%%`, `lo% – hi%` en dash, `%.1f` threshold, integers, null `-`), verdict values, gate/E5/selection rule, 判断 strings and estimate integer match the contract (`table_shape_and_row_format` fixes header and row order).

Warnings (non-blocking):
- Empty log dir: the script prints `import-log が失敗しました（終了コード N）。出力: <run-logs path>` rather than echoing import-log's own reason line (Surface contract "empty" state); the final-scope surface walkthrough step 6 should confirm this reads as a reason.
- Without `TACITYPE_BIN` the script runs `cargo build --release --locked` without `CARGO_NET_OFFLINE`; build-time only, not product code.
- Recorded orchestrator Verify tail omits the `test result:` line; Log of build_T002 records 15 passed and exit 0 of the `&&` chain.

Contract violations (blocking):
- none (changed paths: scripts/log-table.sh, scripts/measure-log.sh, tests/measure_log.rs, task file status/agent/base + appended Log)

## T004 — sekkai の手順書の Firefox のパスワード欄の起動の行を手元の file:// のページに直し、選び直しを「Ctrl+J を 2 回」と書く: pass

- ✅ T004/AC1 — member landing 9bc5040 (parent = member_base 180aef3) `docs/walkthrough.md:583-586`: both Firefox lines now open `"file://$d/password.html"` after `d="$(mktemp -d)"; printf ... > "$d/password.html"`; no `data:text/html,<input type=password` remains (Verify grep negation, exit 0).
- ✅ T004/AC2 — table row 選び直し: "`Ctrl+J` を 2 回押してから `Ctrl+K`" and step 3 adds "`Ctrl+J` を 2 回"; Verify `grep -qF '`Ctrl+J` を 2 回'` passed.
- ✅ T004/AC3 — `git -C /home/yuta/Documents/sekkai diff --stat 180aef3 9bc5040 -- crates Cargo.toml Cargo.lock` is empty; commit stat shows only `docs/walkthrough.md`.
- ✅ T004/AC4 — orchestrator isolated Verify: `check-privacy: すべて ok` (CHECK_PRIVACY_SCOPE=generated), exit 0.
- ✅ T004/AC5 — Log records the page-making line run in a temp dir: one-line file containing `<input type="password"`, URL form `file:///<mktemp>/password.html`, temp dir removed; Firefox launch deferred to the author.

Warnings (non-blocking):
- The Firefox launch line itself is unexecuted (needs the author's desktop); author to run before final review per Log.

Contract violations (blocking):
- none (member commit touches only `docs/walkthrough.md`; coordinator record 74703ee touches only the T004 task file: status/agent/base/member_base + appended Log)

## Intent coverage

### SC1 — 本人の入力ログから tacitype の import-log・prep・eval コマンドで本人のコーパスの誤確定率・早期確定・確定遅れ・代理指標が出て、待つ側に振った設定ごとの数字と、近似であることの注記とともに記録されている。: pass
- ✅ Wave-1 share (T001 AC1–AC3, T002 AC1/AC2/AC4/AC6): the single procedure import-log → prep → 7 evals yields misdecision/early-commit rates with intervals, `lag_keys_*`, `forced_flush_share` and proxies per setting. The written record and approximation note are T003 (wave 2) scope, not judged here.
- ✅ E1: small counts still print counts/intervals, `判断できない（量が足りない）` and the estimate line (T002 AC4 tests).
- ✅ E2 (held-out): `tests/eval_intervals.rs` in T001's recorded orchestrator Verify (`--include-ignored`, exit 0) fixes both intervals in `run.json` and `metrics.csv`.
- ✅ E3: base `--counting eng --punct attach --threshold-nats 3.0 --hold 3`; threshold 4.0/5.0/6.0, hold 4, stable:2/stable:3 one at a time (`scripts/measure-log.sh` FLAGS; test (h)); eval CLI flags exist (T001).
- ✅ E4: table carries `lag_keys_mean/median/p95`, `forced_flush_share`; proxies `erased_rate`/`partly_erased_rate` printed on 代理指標 and not used by the decision (log-table reads only run.json).
- ✅ E7: one script; repeatability test (j); author runs it, agents do not (tests always pass temp `--log-dir`/`--out`/`XDG_STATE_HOME`).
- ✅ N3 (judgment): stdout/table.md contain only revs, counts, rates, intervals, verdicts; subcommand output confined to `run-logs/` (test (m)); task Logs contain no log/committed text (T001/T002/T004 Logs checked: only code notes, Verify tails, neutral test descriptions).
- ✅ N5 (judgment): no agent ran the script against the author's log — T002 Log and tests show temp dirs only; the author-run stage is after this review (PLAN 作者の測定の段階).

### SC2 — 記録に、既定値を変えたか変えなかったかの判断とその根拠の数字があり、変えた場合は sekkai の設定ファイル config.txt の既定値がその値になり、書かないときに手順を書いた確認でその値で流れる。どの設定でも確定キーは増えていない。: pass
- ✅ Wave-1 share (T002 AC3, T004 AC3): the decision rule is mechanised and test-fixed; the record itself is T003 (wave 2). sekkai `crates`/`Cargo.toml`/`Cargo.lock` unchanged from 180aef3 (no default change, no confirm key added).
- ✅ E5: gate 2000/1500 (SYNTHESIS 量の門) then strict `hi < base lo`, then lag ordering — `scripts/log-table.sh` jq; boundary tests 1999/2000, 1499/1500, touching intervals.
- ✅ E9: no sekkai default or README change in this wave (member diff only `docs/walkthrough.md` M008 carry-over).
- ✅ N1: `crates/` unchanged in member 9bc5040 vs 180aef3.
- ✅ N4 (judgment): equal endpoints → `差は言えない`; below-gate settings never become candidates; the 3-step rule is fixed by tests (c), (b), (a).

### SC3 — 左の文脈の 40 文字の制限を変えた場合は sekkai に差分と理由が記録され、tacitype でも測られている。変えなかった場合はそのことが記録されている。: pass
- ✅ Wave-1 share (T004 AC3): `crates/zenz` unchanged (empty `git diff 180aef3 9bc5040 -- crates`). The "not changed" record is T003 AC6 (wave 2).
- ✅ E8: limit not changed in this wave.
- ✅ N6: no change to `MAX_CONTEXT_CHARS` (crates untouched).

### SC4 — sekkai と tacitype の秘匿検査が両方通り、本人のログもその派生物も追跡されていない。: pass
- ✅ tacitype `CHECK_PRIVACY_SCOPE=generated scripts/check-privacy.sh` all ok in T001 and T002 orchestrator Verify (incl. "src/・examples/ に std::net・ソケット・HTTP クライアント・Command::new はない" — no network in product code); sekkai check-privacy all ok in T004 orchestrator Verify.
- ✅ E6: script output defaults to `${TACITYPE_CACHE:-${XDG_CACHE_HOME:-$HOME/.cache}/tacitype}/log/measure` (outside repo); no new tracked `*.jsonl`/`*.log`/`log.txt` (wave diff adds only .rs/.sh/.md).
- ✅ E10: `--out` inside a git repository → exit 2, nothing created (T002 test (k)).
- ✅ N2: wave diff 099b55d..d590d62 and member 9bc5040 contain no log, committed text or per-sentence derivative; fixtures/samples unchanged.

## Summary for orchestrator

- blocked findings: none
- repeat offenders: none
- warnings worth a human eye: empty-log reason line of measure-log.sh (surface "empty" state) and the unexecuted Firefox launch line should be confirmed in final-scope walkthrough / by the author.
